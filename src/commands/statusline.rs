use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::commands::install::binary_name;
use crate::config::AppConfig;
use crate::i18n::{I18n, Msg};
use crate::resolve;

// `claude-acc statusline` is meant to be wired into Claude Code's `statusLine`
// setting. Claude Code pipes session JSON on stdin (model, workspace, git repo,
// and the live `context_window` usage), and renders whatever we print, ANSI
// colors included. We add the one thing Claude Code can't know: which managed
// account this session is running under (from CLAUDE_CONFIG_DIR).
//
// `--install` writes the `statusLine` block into the active account's
// settings.json so the user doesn't have to hand-edit JSON.

const BAR_WIDTH: usize = 10;

pub fn run(config: &AppConfig, i18n: &I18n, install: bool) -> i32 {
    // The one place the environment is read. Everything below takes the
    // resolved values as arguments, so a reader that went its own way would
    // have to be written in rather than merely forgotten — the badge, the
    // settings files the meter consults and `--install` have to name the
    // same account, and they did not — and a test does not have to set a
    // variable in a process it shares with every other test.
    let ccd = config_dir_from_env();
    if install {
        return install_into_settings(config, i18n, ccd.as_deref());
    }
    render(config, ccd.as_deref(), window_from_env());
    0
}

/// `CLAUDE_CODE_AUTO_COMPACT_WINDOW`, parsed, or `None` when it is unset or
/// not a window Claude Code would accept.
fn window_from_env() -> Option<f64> {
    env_window(&std::env::var("CLAUDE_CODE_AUTO_COMPACT_WINDOW").ok()?)
}

fn render(config: &AppConfig, ccd: Option<&Path>, env_window: Option<f64>) {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let v: Value = serde_json::from_str(&input).unwrap_or(Value::Null);

    let segs = segments(&v, config, ccd, env_window);
    if segs.is_empty() {
        return;
    }
    let sep = format!(" {} ", paint("90", "│"));
    println!("{}", segs.join(&sep));
}

/// The segments of the line, left to right.
///
/// Split out of `render` so the config dir can be handed in: stdin and
/// `println!` are the only things left in the caller, and the two readers
/// that take `ccd` — the account badge and the context meter — are reachable
/// from a test.
fn segments(
    v: &Value,
    config: &AppConfig,
    ccd: Option<&Path>,
    env_window: Option<f64>,
) -> Vec<String> {
    let mut segs: Vec<String> = Vec::new();

    if let Some(acc) = account_label(config, ccd) {
        // Bold cyan badge — the account is the headline of this status line.
        segs.push(paint("1;36", &acc));
    }
    if let Some(branch) = git_branch(v) {
        segs.push(paint("32", &format!("⎇ {}", branch)));
    }
    if let Some(model) = v.pointer("/model/display_name").and_then(Value::as_str) {
        segs.push(model.to_string());
    }
    if let Some(project) = project_name(v) {
        segs.push(paint("33", &project));
    }
    if let Some(seg) = context_segment(v, ccd, env_window) {
        segs.push(seg);
    }
    for (label, pct) in rate_limit_windows(v) {
        segs.push(rate_limit_segment(label, pct));
    }
    segs
}

/// The subscription windows Claude Code reports, in the order they are drawn:
/// the 5-hour one, then the 7-day one, each with its used percentage.
///
/// Read out of Claude Code 2.1.346, the status line payload description:
/// `rate_limits` is optional — "Only present for subscribers … after first
/// API response, while at least one window is present" — and so is each of
/// `five_hour` and `seven_day` inside it, "present only while the API reports
/// it and its resets_at has not passed", each carrying `used_percentage`
/// (0–100) and `resets_at`. A window that is absent, or whose percentage is
/// not a number, is left out rather than drawn as zero: an empty bar would
/// say the quota is untouched when nothing is known about it.
///
/// `spend_limit`, a gateway's budget in the same block, is not drawn here.
fn rate_limit_windows(v: &Value) -> Vec<(&'static str, f64)> {
    [("5h", "five_hour"), ("7d", "seven_day")]
        .into_iter()
        .filter_map(|(label, key)| {
            v.pointer(&format!("/rate_limits/{key}/used_percentage"))
                .and_then(Value::as_f64)
                .filter(|p| p.is_finite())
                .map(|p| (label, p))
        })
        .collect()
}

/// One subscription window as `5h ▓▓▓░░░░░░░  30%`.
///
/// The same fixed-width bar as the context meter, with the label in front so
/// the two kinds of meter cannot be mistaken for each other — reading the
/// context meter as the quota is what #140 was about. Here the colour follows
/// the percentage itself: there is no reserve to measure against, the wall is
/// 100%.
fn rate_limit_segment(label: &str, pct: f64) -> String {
    let (code, body) = usage_parts(pct, pct);
    format!("{} {}", paint("90", label), paint(code, &body))
}

/// `CLAUDE_CONFIG_DIR`, or `None` when it is unset or empty.
///
/// Three places in this file read that variable — the account badge, the
/// settings files the context meter consults, and where `--install` writes
/// — and they have to agree, so the reading happens once.
///
/// Empty is treated as unset, and that is our decision rather than a copy
/// of Claude Code's. Its resolver keeps an empty value — `(ORe() ??
/// join(home, ".claude")).normalize("NFC")`, and `""` is not nullish, so
/// there is no fallback — and the build then has a hard error for the state
/// that produces, "CLAUDE_CONFIG_DIR is set but empty. Unset it or set it
/// to a folder you can write to", plus a path that works the directory out
/// from "the current one, the one where Claude Code was started and the
/// home folder" (all read out of Claude Code 2.1.332). So there is no one
/// directory to describe, and the literal reading is actively harmful here:
/// `create_dir_all("")` succeeds, so `--install` would write a
/// `settings.json` beside whatever the user was standing in, and the meter
/// would look for one there.
///
/// A value that is only blanks is kept, not trimmed. The resolver keeps it
/// too, and the status line's job is to describe the session the app is
/// running rather than the one it would prefer. `session::target_from_env`
/// trims; this does not. The build is not uniform about trimming either —
/// `fde()` trims the same variable, and an ownership precheck does
/// `e.env.CLAUDE_CONFIG_DIR?.trim()` — so there is no single rule to copy.
///
/// The value is read as an `OsStr`: a path that is not UTF-8 is still a
/// path, and the badge has always fallen back to `default` for one on its
/// own.
fn config_dir_from_env() -> Option<PathBuf> {
    config_dir_of(std::env::var_os("CLAUDE_CONFIG_DIR").as_deref())
}

/// The decision, with the value passed in — `cargo test` runs tests in
/// threads of one process, so a test that set the variable would be a test
/// of scheduling.
fn config_dir_of(raw: Option<&OsStr>) -> Option<PathBuf> {
    raw.filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// Account name for the current session, from `CLAUDE_CONFIG_DIR`:
/// `<name>` for a managed account, `default` for the standard `~/.claude/`
/// (or when the variable is unset), else the dir's basename.
fn account_label(config: &AppConfig, ccd: Option<&Path>) -> Option<String> {
    Some(name_of_config_dir(
        ccd,
        &config.accounts_dir(),
        dirs::home_dir().as_deref(),
    ))
}

/// What to call the account a config dir belongs to.
///
/// The decision with the environment passed in, so both the badge and
/// `--install` can use it and cannot disagree about which account the
/// session is under — they did: the badge read `CLAUDE_CONFIG_DIR` while
/// `--install` resolved the *working directory*, so installing from a
/// session under `work-2` wrote the status line into whatever account the
/// directory happened to be linked to.
fn name_of_config_dir(ccd: Option<&Path>, accounts_dir: &Path, home: Option<&Path>) -> String {
    let Some(p) = ccd else {
        return "default".to_string();
    };
    if let Ok(rel) = p.strip_prefix(accounts_dir)
        && let Some(first) = rel.components().next()
        && let Some(name) = first.as_os_str().to_str()
    {
        return name.to_string();
    }
    if let Some(home) = home
        && p == home.join(".claude")
    {
        return "default".to_string();
    }
    p.file_name()
        .and_then(|n| n.to_str())
        .map(String::from)
        .unwrap_or_else(|| "default".to_string())
}

fn git_branch(v: &Value) -> Option<String> {
    let cwd = cwd_of(v)?;
    let out = Command::new("git")
        .args(["-C", cwd, "branch", "--show-current"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let branch = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if branch.is_empty() {
        None
    } else {
        Some(branch)
    }
}

fn project_name(v: &Value) -> Option<String> {
    let dir = v
        .pointer("/workspace/project_dir")
        .and_then(Value::as_str)
        .or_else(|| cwd_of(v))?;
    Path::new(dir)
        .file_name()
        .and_then(|n| n.to_str())
        .map(String::from)
}

fn cwd_of(v: &Value) -> Option<&str> {
    v.pointer("/workspace/current_dir")
        .and_then(Value::as_str)
        .or_else(|| v.get("cwd").and_then(Value::as_str))
}

/// The margin this meter keeps back for auto-compaction, as a share of the
/// window, for the colour only.
///
/// It is our own figure, not Claude Code's. Claude Code keeps back a token
/// count, not a share: in 2.1.322 the compaction trigger sits at the window
/// less `min(maxOutputTokens, 20000)`, and `maxOutputTokens` is not in the
/// status line payload. So 16.5% is a stand-in — about right on a 200k
/// window, far too cautious on a 1M one, where it turns the bar red with a
/// third of the window still free. Worth replacing with the real reserve;
/// that is a change to the colour, not to the digits, and belongs in its own
/// change with its own measurements.
const AUTO_COMPACT_BUFFER_PCT: f64 = 16.5;

/// The range Claude Code accepts for an auto-compact window, in tokens.
///
/// Transcribed from Claude Code 2.1.322, the `modelSettings.autoCompactWindow`
/// settings description: "Auto-compact window for this model, in tokens
/// (100000 to 1000000), or \"auto\" for the window tuned for the model."
/// Anything outside it is reported as invalid and ignored, so it is ignored
/// here too rather than clamped.
const AUTO_COMPACT_WINDOW_MIN: f64 = 100_000.0;
const AUTO_COMPACT_WINDOW_MAX: f64 = 1_000_000.0;

/// What `autoCompactWindow` says in one settings file.
#[derive(Debug, PartialEq)]
enum WindowSetting {
    /// A window in tokens.
    Tokens(f64),
    /// `"auto"` — the window tuned for the model, i.e. no override. It
    /// *replaces* a top-level value for that model rather than falling
    /// through to it.
    Auto,
}

/// Context-window usage segment from Claude Code's `context_window` block.
///
/// The number shown is the used percentage of the window this session is
/// actually held to: the model's window, or the smaller `autoCompactWindow`
/// when one is configured.
///
/// `context_window` in the payload is always the **model's** window — Claude
/// Code resolves the auto-compact window separately and sends neither it nor
/// a percentage against it (read out of 2.1.322: the payload's
/// `context_window` is built from the model-window resolver, which honours
/// only `CLAUDE_CODE_MAX_CONTEXT_TOKENS`, and then only under
/// `DISABLE_COMPACT`). So a session capped at 400k on a 1M model reported 39%
/// here while Claude Code's own footer — which counts against the resolved
/// window — was nearly full. That is what this scaling fixes.
///
/// It did not used to scale at all. The percentage was once taken against the
/// *usable* window, with the auto-compaction reserve removed, which left two
/// numbers for one quantity with no way to tell which was which. Agreeing
/// with the application wins; the reserve still decides the *colour*, which is
/// where it carries real meaning — red keeps saying "compaction is about to
/// kick in" rather than an arbitrary fraction of the window. So the digits
/// answer "how full is this conversation" and the colour answers "how close is
/// the wall".
fn context_segment(v: &Value, ccd: Option<&Path>, env_window: Option<f64>) -> Option<String> {
    let remaining = v
        .pointer("/context_window/remaining_percentage")
        .and_then(Value::as_f64)?;
    // `context_window_size`, not `total_tokens` — the latter has never been a
    // field Claude Code sends, so this read always missed and silently fell
    // back to the default below.
    let total = v
        .pointer("/context_window/context_window_size")
        .and_then(Value::as_f64)
        .filter(|t| *t > 0.0)
        .unwrap_or(1_000_000.0);

    let effective = effective_window(total, configured_window(v, ccd, env_window));
    let shown = used_share(used_tokens(v, remaining, total), effective);
    Some(usage_segment(shown, used_of_usable(100.0 - shown)))
}

/// Tokens in the context window right now.
///
/// `total_input_tokens` is the exact count, and it is the same sum Claude
/// Code divides by the window for the percentages beside it — `input_tokens +
/// cache_creation_input_tokens + cache_read_input_tokens` (2.1.322). The
/// percentage is that ratio **rounded to a whole number**, so recovering
/// tokens from it costs up to half a point of the window — 5k on a 1M window
/// — and scaling to a smaller window multiplies that error by
/// `total / effective`. So the token count is preferred, and the percentage
/// stays only as the fallback for a payload without it.
fn used_tokens(v: &Value, remaining: f64, total: f64) -> f64 {
    v.pointer("/context_window/total_input_tokens")
        .and_then(Value::as_f64)
        .filter(|t| t.is_finite() && *t >= 0.0)
        .unwrap_or_else(|| (100.0 - remaining).clamp(0.0, 100.0) / 100.0 * total)
}

/// The window this session is held to: the configured auto-compact window,
/// never larger than the model's own window (Claude Code clamps it the same
/// way), and the model's window when nothing is configured.
fn effective_window(total: f64, configured: Option<f64>) -> f64 {
    match configured {
        Some(w) if w > 0.0 => w.min(total),
        _ => total,
    }
}

/// Used share of `window`, 0–100.
fn used_share(used: f64, window: f64) -> f64 {
    if window <= 0.0 {
        return 0.0;
    }
    (used / window * 100.0).clamp(0.0, 100.0)
}

/// How much of the *usable* window is spent, 0–100 — the window minus the
/// slice Claude Code keeps back for the compaction summary.
///
/// `remaining` is the share of the effective window still free.
fn used_of_usable(remaining: f64) -> f64 {
    let usable_remaining =
        (((remaining - AUTO_COMPACT_BUFFER_PCT) / (100.0 - AUTO_COMPACT_BUFFER_PCT)) * 100.0)
            .max(0.0);
    (100.0 - usable_remaining).clamp(0.0, 100.0)
}

/// The auto-compact window configured for this session, in tokens.
///
/// Precedence, transcribed from Claude Code 2.1.322's resolver:
/// `CLAUDE_CODE_AUTO_COMPACT_WINDOW` first — "`CLAUDE_CODE_AUTO_COMPACT_WINDOW`
/// is set and takes precedence" is what `/autocompact` says when it is — then
/// the `autoCompactWindow` setting, `modelSettings.<model>.autoCompactWindow`
/// ahead of the top-level key within one file.
///
/// The environment variable is a **window** in tokens, not a reserve: Claude
/// Code's own advice for enforcing a smaller window reads "set
/// `CLAUDE_CODE_AUTO_COMPACT_WINDOW=<tokens>` (or the `autoCompactWindow`
/// setting)". It used to be read here as a reserve to subtract, which made a
/// 400k setting look like a 40% reserve on a 1M window.
///
/// Not read: an organisation's managed (policy) settings, the flag settings a
/// host passes in — Claude Code's own order is `userSettings`,
/// `projectSettings`, `localSettings`, `flagSettings`, `policySettings` — and
/// the server-side and experiment defaults it consults below the settings. A window lowered by one of those is not reflected in the meter.
fn configured_window(v: &Value, ccd: Option<&Path>, env_window: Option<f64>) -> Option<f64> {
    let model = v
        .pointer("/model/id")
        .and_then(Value::as_str)
        .unwrap_or_default();

    if let Some(tokens) = env_window {
        return Some(tokens);
    }

    let docs: Vec<Value> = settings_files(v, ccd)
        .into_iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .filter_map(|s| serde_json::from_str::<Value>(&s).ok())
        .collect();
    window_from_docs(&docs, model)
}

/// Claude Code's settings files, highest precedence first.
///
/// The account's own settings directory is `CLAUDE_CONFIG_DIR` when it is set
/// — a managed account — and `~/.claude` otherwise, which is the same file
/// `statusline --install` writes to: both are handed the value `run` read,
/// so they cannot drift apart. The order itself is in `settings_files_in`,
/// where it can be asserted without touching process-wide state.
fn settings_files(v: &Value, ccd: Option<&Path>) -> Vec<std::path::PathBuf> {
    let user = ccd
        .map(Path::to_path_buf)
        .or_else(|| dirs::home_dir().map(|h| h.join(".claude")));
    settings_files_in(
        v.pointer("/workspace/project_dir")
            .and_then(Value::as_str)
            .or_else(|| cwd_of(v)),
        user.as_deref(),
    )
}

/// The files, highest precedence first: the project's local settings, the
/// project's shared settings, then the account's own `settings.json`.
///
/// That is Claude Code's order read backwards. Its own source list runs from
/// lowest precedence to highest — `userSettings`, `projectSettings`,
/// `localSettings`, `flagSettings`, `policySettings` (2.1.322) — and it
/// merges in that direction, so the last to speak wins. The first three are
/// the ones here, reversed; the two above them are not read.
fn settings_files_in(project: Option<&str>, user: Option<&Path>) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    if let Some(project) = project {
        let dir = Path::new(project).join(".claude");
        out.push(dir.join("settings.local.json"));
        out.push(dir.join("settings.json"));
    }
    if let Some(user) = user {
        out.push(user.join("settings.json"));
    }
    out
}

/// The first of `docs` that configures a window for `model_id` decides, in the
/// order given. A model block saying `"auto"` decides too — it means this
/// model keeps its own window, and does not fall through to a top-level value.
fn window_from_docs(docs: &[Value], model_id: &str) -> Option<f64> {
    for doc in docs {
        match settings_window(doc, model_id) {
            Some(WindowSetting::Tokens(t)) => return Some(t),
            Some(WindowSetting::Auto) => return None,
            None => continue,
        }
    }
    None
}

/// `autoCompactWindow` out of one settings document, for `model_id`.
fn settings_window(doc: &Value, model_id: &str) -> Option<WindowSetting> {
    if let Some(blocks) = doc.pointer("/modelSettings").and_then(Value::as_object) {
        for (key, block) in blocks {
            if model_key_matches(key, model_id)
                && let Some(value) = block.get("autoCompactWindow")
            {
                return window_setting(value);
            }
        }
    }
    doc.get("autoCompactWindow").and_then(window_setting)
}

/// One `autoCompactWindow` value: a token count in range, `"auto"`, or
/// nothing at all for a value Claude Code would reject.
fn window_setting(value: &Value) -> Option<WindowSetting> {
    if value.as_str() == Some("auto") {
        return Some(WindowSetting::Auto);
    }
    let tokens = value.as_f64()?;
    // Claude Code's schema is `int().min(100000).max(1000000)`, so a
    // fractional value fails it and the key reads as absent.
    if tokens.fract() == 0.0
        && (AUTO_COMPACT_WINDOW_MIN..=AUTO_COMPACT_WINDOW_MAX).contains(&tokens)
    {
        Some(WindowSetting::Tokens(tokens))
    } else {
        None
    }
}

/// `CLAUDE_CODE_AUTO_COMPACT_WINDOW` read the way Claude Code reads it.
///
/// Transcribed from 2.1.322: a trailing `k` or `m` multiplies by 1000 or
/// 1000000; under one token, or unparseable, it is ignored — "isn't a usable
/// size, so Claude Code ignores it" — and outside the 100000..=1000000 bounds
/// it is **clamped** to the nearer bound rather than dropped.
///
/// Reading it as a plain integer, as this did first, ignored `400k`
/// altogether and took `1` for a one-token window, which pinned the meter at
/// 100% on an empty context.
///
/// A settings value is deliberately not run through this: Claude Code
/// validates those against the same bounds when it loads the file and drops
/// an out-of-range one, where the environment variable is clamped. The
/// asymmetry is theirs.
fn env_window(raw: &str) -> Option<f64> {
    let s = raw.trim();
    let (digits, scale) = match s.chars().last()?.to_ascii_lowercase() {
        'm' => (&s[..s.len() - 1], 1_000_000.0),
        'k' => (&s[..s.len() - 1], 1_000.0),
        _ => (s, 1.0),
    };
    let tokens = digits.trim().parse::<f64>().ok()? * scale;
    if !tokens.is_finite() || tokens < 1.0 {
        return None;
    }
    Some(
        tokens
            .round()
            .clamp(AUTO_COMPACT_WINDOW_MIN, AUTO_COMPACT_WINDOW_MAX),
    )
}

/// Whether a `modelSettings` key addresses the model this session runs on.
///
/// Claude Code: "The canonical model name as key also matches its dated,
/// [1m], Bedrock and Vertex spellings." So `claude-opus-5` has to match
/// `claude-opus-5[1m]`, `claude-opus-5-20260301`,
/// `us.anthropic.claude-opus-5-v1:0` and `claude-opus-5@20260301`, while
/// staying off `claude-opus-5-5`, which is a different model.
///
/// **An alias is not understood here.** A key written `opus`, `sonnet` or
/// `opusplan` is resolved by Claude Code through its model registry, which
/// this has no access to — and guessing (reading `opus` as any opus model)
/// would apply a window Claude Code did not apply. Such a key is left
/// unmatched, so the meter falls back to the model's own window; the guides
/// say to write the canonical name.
fn model_key_matches(key: &str, model_id: &str) -> bool {
    key == model_id || canonical_model(key) == canonical_model(model_id)
}

/// A model id reduced to its canonical name.
///
/// Every strip here is deliberately narrow. Claude Code canonicalises through
/// its model registry; this is string surgery, and a strip one character too
/// eager silently applies one model's window to another. Two were: cutting at
/// any `.` made the key `foo.claude-opus-5` match `claude-opus-5`, and
/// cutting any `-v<digits>` collapsed Vertex's `claude-3-5-sonnet-v2` onto
/// `claude-3-5-sonnet`, a different model.
fn canonical_model(id: &str) -> String {
    let mut s = id.trim();
    // `claude-opus-5[1m]`, and Vertex's `claude-opus-5@20260301`.
    if let Some(i) = s.find(['[', '@']) {
        s = &s[..i];
    }
    // Bedrock's `us.anthropic.claude-opus-5-v1:0`, and the same name inside an
    // inference-profile ARN. Only a prefix ending in `anthropic` is a provider
    // prefix; anything else is part of whatever name this is.
    if let Some(i) = s.rfind('.')
        && s[..i].ends_with("anthropic")
    {
        s = &s[i + 1..];
    }
    let mut out = s.to_string();
    // ... and Bedrock's `-v1:0` revision suffix, which always carries the `:`.
    // Vertex's `-v2` does not, and there it names the model.
    if let Some(i) = out.rfind("-v")
        && let Some((rev, minor)) = out[i + 2..].split_once(':')
        && !rev.is_empty()
        && rev.chars().all(|c| c.is_ascii_digit())
        && !minor.is_empty()
        && minor.chars().all(|c| c.is_ascii_digit())
    {
        out.truncate(i);
    }
    // A dated spelling: `-20260301`. Truncating only an eight-digit tail keeps
    // `claude-opus-5-5` from collapsing onto `claude-opus-5`.
    if let Some(i) = out.rfind('-')
        && out[i + 1..].len() == 8
        && out[i + 1..].chars().all(|c| c.is_ascii_digit())
    {
        out.truncate(i);
    }
    out
}

/// A coloured 10-cell bar plus percentage, at a width that never changes.
///
/// `shown` is what the digits and the bar report — the used share of the whole
/// window, matching Claude Code. `urgency` is the same session measured
/// against the usable window, and only picks the colour.
///
/// The segment is a fixed 15 columns because this is the last thing on the
/// line and anything that changes its width moves everything. Two things used
/// to: a `💀 ` was prepended at the severe threshold, so crossing it shifted
/// the line by two columns — more in terminals that render the emoji
/// double-width, and they disagree, so with a redraw every few hundred
/// milliseconds it read as the line drifting. And the percentage was
/// unpadded, so it moved again between `99%` and `100%`. Measured: 14 columns
/// below the threshold, 16 above it, 17 at full.
///
/// Severity is carried by colour alone now. It is already the thing the eye
/// catches, and it costs no layout.
fn usage_segment(shown: f64, urgency: f64) -> String {
    let (code, body) = usage_parts(shown, urgency);
    paint(code, &body)
}

/// The SGR code and the text, before any painting.
///
/// Split out so that "the digits come from `shown` and the colour from
/// `urgency`" is assertable without `NO_COLOR` — a test that sets or clears
/// that variable passes alone and then fails inside the full suite, which is
/// exactly what the first version of this one did.
fn usage_parts(shown: f64, urgency: f64) -> (&'static str, String) {
    let p = shown.clamp(0.0, 100.0);
    let filled = ((p / 100.0) * BAR_WIDTH as f64).floor() as usize;
    let filled = filled.min(BAR_WIDTH);
    let bar = format!("{}{}", "▓".repeat(filled), "░".repeat(BAR_WIDTH - filled));
    // Right-aligned in a 4-wide field: "  5%", " 47%", "100%" all measure the
    // same, so the bar never shifts as the number grows a digit.
    let body = format!("{} {:>4}", bar, format!("{}%", p.round() as i64));
    (severity_code(urgency), body)
}

/// The SGR code for a 0–100 used value.
///
/// Split from the rendering so the choice can be asserted without `NO_COLOR`,
/// which the other tests here mutate.
///
/// Takes the urgency value — the session measured against the *usable*
/// window — not the percentage on screen, so "red" still means compaction is
/// imminent rather than an arbitrary fraction of the raw window.
///
/// Bold red at the top, not inverse and not blink. Blink was the original
/// choice and never worked: Claude Code parses SGR 5 and discards it, keeping
/// only colour, dim, bold, italic, underline, strikethrough and inverse.
/// Inverse replaced it and was worse — it fills the whole segment, background
/// included, so the bar stops reading as a bar and the block appears to swim
/// against its neighbours. Bold is emphasis without repainting the cell.
fn severity_code(pct: f64) -> &'static str {
    if pct >= 80.0 {
        "1;31" // bold red — compaction is about to kick in
    } else if pct >= 65.0 {
        "38;5;208" // orange
    } else if pct >= 50.0 {
        "33" // yellow
    } else {
        "32" // green
    }
}

/// Wrap `text` in an ANSI SGR sequence, unless `NO_COLOR` is set.
fn paint(code: &str, text: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        text.to_string()
    } else {
        format!("\x1b[{}m{}\x1b[0m", code, text)
    }
}

/// Render `bin` for the `statusLine.command` string.
///
/// Claude Code runs the status line command through a shell — on Windows that
/// shell is Git Bash (`/bin/bash.exe`), where a backslash is an escape
/// character, so a native `C:\Users\...` path collapses to `C:Users...` and the
/// binary is never found (the status line silently renders blank). A
/// forward-slash path (`C:/Users/...`) is understood by both Git Bash and the
/// Windows API, so it is safe regardless of which shell runs the command.
fn command_path(bin: &Path) -> String {
    let s = bin.display().to_string();
    if cfg!(windows) {
        s.replace('\\', "/")
    } else {
        s
    }
}

/// The settings object to add `statusLine` to: empty when there is no file
/// yet, the file's own object otherwise. `None` for a file that exists but is
/// not a JSON object, or cannot be read: writing over it would replace
/// everything in it with the one key this command adds.
fn settings_root(read: std::io::Result<String>) -> Option<Value> {
    match read {
        // Empty or only whitespace holds nothing to lose, so it is treated
        // as absent rather than refused.
        Ok(text) if text.trim().is_empty() => Some(serde_json::json!({})),
        Ok(text) => serde_json::from_str::<Value>(&text)
            .ok()
            .filter(Value::is_object),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(serde_json::json!({})),
        Err(_) => None,
    }
}

/// Which account `--install` writes to, and what to call it.
///
/// `CLAUDE_CONFIG_DIR` wins, because that is the account the session is
/// actually running under — the same thing the badge shows. Only without it
/// does the working directory decide, which is what someone installing from
/// a plain shell means.
///
/// The two used to disagree. `--install` resolved the directory and nothing
/// else, so `CLAUDE_CONFIG_DIR=…/accounts/work-2 claude-acc statusline
/// --install` wrote into `~/.claude/settings.json` and said `account
/// 'default'`, while `statusline` under the same variable drew a `work-2`
/// badge. There was no way to install the line into a named account at all
/// unless some directory happened to be linked to it.
fn install_target(
    ccd: Option<&Path>,
    accounts_dir: &Path,
    home: Option<&Path>,
    cwd_account: Option<&str>,
) -> (String, PathBuf) {
    let standard = || {
        home.map(|h| h.join(".claude"))
            .unwrap_or_else(|| PathBuf::from(".claude"))
    };
    if let Some(dir) = ccd {
        return (
            name_of_config_dir(Some(dir), accounts_dir, home),
            dir.to_path_buf(),
        );
    }
    match cwd_account {
        // A directory can be linked to `default`, and `get_default` can
        // return it: that is the standard account, not `accounts/default`.
        // `activate` has always read it that way.
        Some(name) if crate::config::is_reserved_name(name) => ("default".to_string(), standard()),
        Some(name) => (name.to_string(), accounts_dir.join(name)),
        None => ("default".to_string(), standard()),
    }
}

fn install_into_settings(config: &AppConfig, i18n: &I18n, ccd: Option<&Path>) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_default();
    let (label, settings_dir) = install_target(
        ccd,
        &config.accounts_dir(),
        dirs::home_dir().as_deref(),
        resolve::resolve_account(config, &cwd).as_deref(),
    );

    if let Err(e) = std::fs::create_dir_all(&settings_dir) {
        i18n.print(Msg::StatuslineInstallFailed(e.to_string()));
        return 1;
    }
    let settings_path = settings_dir.join("settings.json");

    let Some(mut root) = settings_root(std::fs::read_to_string(&settings_path)) else {
        i18n.print(Msg::StatuslineSettingsUnreadable(
            settings_path.display().to_string(),
        ));
        return 1;
    };

    let bin = config.base_dir.join("bin").join(binary_name());
    root["statusLine"] = serde_json::json!({
        "type": "command",
        "command": format!("{} statusline", command_path(&bin)),
        "padding": 0,
    });

    let serialized = match serde_json::to_string_pretty(&root) {
        Ok(s) => s,
        Err(e) => {
            i18n.print(Msg::StatuslineInstallFailed(e.to_string()));
            return 1;
        }
    };
    if let Err(e) = std::fs::write(&settings_path, serialized) {
        i18n.print(Msg::StatuslineInstallFailed(e.to_string()));
        return 1;
    }

    i18n.print(Msg::StatuslineInstalled(
        label,
        settings_path.display().to_string(),
    ));
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use std::ffi::OsString;

    /// A config dir with no settings file in it.
    ///
    /// Any test that asserts a *figure* has to pass one. With `None` the
    /// meter falls back to the real `~/.claude/settings.json`, so an
    /// `autoCompactWindow` in the settings of whoever runs the suite would
    /// decide the number — and the people this tool is for are exactly the
    /// ones who set it.
    fn empty_config_dir(tag: &str) -> PathBuf {
        scratch(tag)
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("cc-statusline-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_badge_and_the_meter_both_follow_the_config_dir_they_are_given() {
        // The bug this whole command's account handling exists for, end to
        // end: a session held to 400k read 39%, because the window was
        // resolved from the model rather than from that account's settings.
        // Both readers take the dir `run` resolved, so one fixture pins
        // both wires: the badge names the account, and the meter counts
        // against the window its settings.json sets.
        let base = scratch("segments");
        let config = AppConfig {
            base_dir: base.join("switch"),
        };
        let account = config.accounts_dir().join("work-2");
        std::fs::create_dir_all(&account).unwrap();
        std::fs::write(
            account.join("settings.json"),
            r#"{"autoCompactWindow": 400000}"#,
        )
        .unwrap();
        let project = base.join("proj");
        std::fs::create_dir_all(&project).unwrap();

        let payload: Value = serde_json::json!({
            "model": {"id": "claude-opus-5", "display_name": "Opus 5"},
            "workspace": {"current_dir": project.to_str().unwrap(),
                          "project_dir": project.to_str().unwrap()},
            "context_window": {
                "total_input_tokens": 393_500,
                "context_window_size": 1_000_000,
                "remaining_percentage": 61
            }
        });

        let with = segments(&payload, &config, Some(&account), None).join(" | ");
        // 393.5k of the 400k this account is held to. Worked out by hand:
        // 393500 / 400000 = 98.375%, shown rounded.
        assert!(with.contains("work-2"), "badge: {}", with);
        assert!(with.contains("98%"), "meter: {}", with);

        // Without a dir the badge falls back to the standard account. No
        // figure is asserted on this one: `None` is what sends the meter to
        // the real `~/.claude/settings.json`, so the number would be
        // whatever the person running the suite has set there.
        let without = segments(&payload, &config, None, None).join(" | ");
        assert!(without.contains("default"), "badge: {}", without);

        // An account that sets no window of its own: the model's 1M stands,
        // 393500 / 1000000 = 39.35%.
        let plain = config.accounts_dir().join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        let other = segments(&payload, &config, Some(&plain), None).join(" | ");
        assert!(other.contains("plain"), "badge: {}", other);
        assert!(other.contains("39%"), "meter: {}", other);

        // And the environment window outranks the settings file, the way
        // `/autocompact` says it does. The two have to disagree for the
        // order to be visible: this account sets 400k, the variable says
        // 500k, and 393500 / 500000 = 78.7%. With the order reversed it
        // would read 98% — the account's window — and an account that set
        // nothing would prove nothing either way.
        let by_env = segments(&payload, &config, Some(&account), Some(500_000.0)).join(" | ");
        assert!(by_env.contains("79%"), "meter: {}", by_env);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn install_writes_the_block_into_that_accounts_settings_file() {
        // The write itself, not just the decision: the reported path has to
        // be the file that changed, and the keys already in it have to
        // survive. Regression — `--install` reported `default` while
        // rewriting a file in another account.
        let base = scratch("install");
        let config = AppConfig {
            base_dir: base.join("switch"),
        };
        let target = config.accounts_dir().join("work-2");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(
            target.join("settings.json"),
            r#"{"theme":"dark","statusLine":{"type":"command","command":"old"}}"#,
        )
        .unwrap();
        let i18n = I18n { lang: Lang::En };

        assert_eq!(
            install_into_settings(&config, &i18n, Some(&target)),
            0,
            "install should succeed"
        );

        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(target.join("settings.json")).unwrap())
                .unwrap();
        // The command is the installed binary of this switch dir, not the
        // one that happened to be there.
        assert_eq!(
            written["statusLine"]["command"].as_str().unwrap(),
            format!(
                "{} statusline",
                command_path(&config.base_dir.join("bin").join(binary_name()))
            )
        );
        assert_eq!(written["statusLine"]["type"], "command");
        assert_eq!(written["statusLine"]["padding"], 0);
        // Untouched.
        assert_eq!(written["theme"], "dark");
        // And nothing was written anywhere else under the switch dir.
        assert!(!config.base_dir.join("settings.json").exists());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn install_creates_the_account_dir_and_the_file_when_absent() {
        let base = scratch("install-fresh");
        let config = AppConfig {
            base_dir: base.join("switch"),
        };
        let target = config.accounts_dir().join("fresh");
        let i18n = I18n { lang: Lang::En };

        assert_eq!(install_into_settings(&config, &i18n, Some(&target)), 0);
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(target.join("settings.json")).unwrap())
                .unwrap();
        assert!(
            written["statusLine"]["command"]
                .as_str()
                .unwrap()
                .ends_with(" statusline")
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn install_refuses_a_settings_file_it_cannot_parse() {
        // Rather than overwriting it: whatever is in there is the user's.
        let base = scratch("install-bad");
        let config = AppConfig {
            base_dir: base.join("switch"),
        };
        let target = config.accounts_dir().join("work");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("settings.json"), "{not json").unwrap();
        let i18n = I18n { lang: Lang::En };

        assert_eq!(install_into_settings(&config, &i18n, Some(&target)), 1);
        assert_eq!(
            std::fs::read_to_string(target.join("settings.json")).unwrap(),
            "{not json"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn a_blank_config_dir_is_no_config_dir() {
        // All three readers in this file go through this: the badge, the
        // settings files the meter consults, and where `--install` writes.
        // Taken literally, "" is the working directory — `create_dir_all("")`
        // succeeds — so `--install` would have written a `settings.json`
        // beside whatever the user was standing in and reported success,
        // and the meter would have looked for one there. Claude Code does
        // not silently fall back either: its resolver keeps the empty value
        // (`??`, so `""` is not replaced) and the build carries a hard
        // error for that state, "CLAUDE_CONFIG_DIR is set but empty"
        // (2.1.332). There is no session to describe, so `None` it is.
        let v = |s: &str| OsString::from(s);
        assert_eq!(config_dir_of(None), None);
        assert_eq!(config_dir_of(Some(&v(""))), None);
        assert_eq!(
            config_dir_of(Some(&v("/switch/accounts/work-2"))),
            Some(PathBuf::from("/switch/accounts/work-2"))
        );
        // Blanks are kept: the app's resolver keeps them too, and agreeing
        // with the app about which directory a session uses is the whole
        // point of this command, even where the value is nonsense.
        assert_eq!(config_dir_of(Some(&v("   "))), Some(PathBuf::from("   ")));
        assert_eq!(
            config_dir_of(Some(&v("  /switch/accounts/work-2  "))),
            Some(PathBuf::from("  /switch/accounts/work-2  "))
        );
        // A path that is not UTF-8 is still a path: `var_os` keeps it, and
        // the meter read it as one before this command shared a reader.
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = OsStr::from_bytes(b"/switch/accounts/\xff");
            assert_eq!(config_dir_of(Some(raw)), Some(PathBuf::from(raw)));
        }
    }

    #[test]
    fn install_writes_to_the_account_the_session_is_under() {
        // Regression: `--install` resolved the working directory and ignored
        // `CLAUDE_CONFIG_DIR`, so running it inside a `work-2` session wrote
        // `~/.claude/settings.json` and reported `account 'default'` — while
        // `statusline` under that same variable drew a `work-2` badge. Paths
        // written out by hand, compared as paths so the separator is the
        // platform's own.
        let accounts = Path::new("/switch/accounts");
        let home = Path::new("/home/me");

        // The variable wins, whatever the directory resolves to.
        assert_eq!(
            install_target(
                Some(Path::new("/switch/accounts/work-2")),
                accounts,
                Some(home),
                Some("work"),
            ),
            (
                "work-2".to_string(),
                PathBuf::from("/switch/accounts/work-2")
            ),
        );
        // A config dir that is not one of ours keeps its own basename and is
        // still where the line goes — someone pointed the session there on
        // purpose.
        assert_eq!(
            install_target(
                Some(Path::new("/elsewhere/sandbox")),
                accounts,
                Some(home),
                None
            ),
            ("sandbox".to_string(), PathBuf::from("/elsewhere/sandbox")),
        );
        // `CLAUDE_CONFIG_DIR` naming the standard dir is the standard
        // account, not a managed one called `.claude`.
        assert_eq!(
            install_target(Some(&home.join(".claude")), accounts, Some(home), None),
            ("default".to_string(), home.join(".claude")),
        );
        // Without the variable the directory decides, as before.
        assert_eq!(
            install_target(None, accounts, Some(home), Some("work")),
            ("work".to_string(), PathBuf::from("/switch/accounts/work")),
        );
        assert_eq!(
            install_target(None, accounts, Some(home), None),
            ("default".to_string(), home.join(".claude")),
        );
        // A directory can be linked to `default`, and that is the standard
        // account, not `accounts/default`.
        assert_eq!(
            install_target(None, accounts, Some(home), Some("default")),
            ("default".to_string(), home.join(".claude")),
        );
    }

    #[test]
    fn the_badge_and_the_install_target_name_the_same_account() {
        // They are one function now; this is what used to differ.
        let accounts = Path::new("/switch/accounts");
        let home = Path::new("/home/me");
        for dir in [
            "/switch/accounts/work-2",
            "/switch/accounts/work-2/",
            "/elsewhere/sandbox",
        ] {
            let (label, _) =
                install_target(Some(Path::new(dir)), accounts, Some(home), Some("work"));
            assert_eq!(
                label,
                name_of_config_dir(Some(Path::new(dir)), accounts, Some(home))
            );
        }
    }

    #[test]
    fn only_a_missing_file_or_a_json_object_is_edited() {
        // Regression: a settings.json that did not parse was replaced by
        // `{"statusLine": …}`, and everything else in it was lost.
        let read = |text: &str| Ok(text.to_string());
        assert_eq!(
            settings_root(read(r#"{"theme":"dark"}"#)),
            Some(serde_json::json!({"theme": "dark"}))
        );
        assert_eq!(
            settings_root(Err(std::io::ErrorKind::NotFound.into())),
            Some(serde_json::json!({}))
        );
        for broken in [r#"{"theme": "dark","#, "[]", "\"text\""] {
            assert_eq!(settings_root(read(broken)), None, "{broken:?}");
        }
        // Nothing in it, so nothing to lose: started fresh, as when absent.
        for empty in ["", "  \n\t"] {
            assert_eq!(
                settings_root(read(empty)),
                Some(serde_json::json!({})),
                "{empty:?}"
            );
        }
        assert_eq!(
            settings_root(Err(std::io::ErrorKind::PermissionDenied.into())),
            None
        );
    }

    // The payload shape is the one Claude Code 2.1.346 documents for the
    // status line: `rate_limits.{five_hour,seven_day}.used_percentage`.
    #[test]
    fn both_subscription_windows_are_read_in_order() {
        let v: Value = serde_json::from_str(
            r#"{"rate_limits":{
                "seven_day":{"used_percentage":18.2,"resets_at":1700600000},
                "five_hour":{"used_percentage":42,"resets_at":1700007200}}}"#,
        )
        .unwrap();
        assert_eq!(rate_limit_windows(&v), vec![("5h", 42.0), ("7d", 18.2)]);
    }

    // Each window is optional on its own, and the block is absent for API-key
    // sessions. A missing window must not be drawn as an empty bar, which
    // would claim the quota is untouched.
    #[test]
    fn a_missing_window_is_left_out_rather_than_drawn_as_zero() {
        let only_week: Value = serde_json::from_str(
            r#"{"rate_limits":{"seven_day":{"used_percentage":71,"resets_at":1700600000}}}"#,
        )
        .unwrap();
        assert_eq!(rate_limit_windows(&only_week), vec![("7d", 71.0)]);

        let none: Value = serde_json::from_str(r#"{"model":{"display_name":"Opus"}}"#).unwrap();
        assert_eq!(rate_limit_windows(&none), vec![]);

        let malformed: Value = serde_json::from_str(
            r#"{"rate_limits":{"five_hour":{"used_percentage":"42"},"seven_day":{}}}"#,
        )
        .unwrap();
        assert_eq!(rate_limit_windows(&malformed), vec![]);
    }

    #[test]
    fn a_subscription_window_is_a_labelled_bar_coloured_by_its_own_figure() {
        unsafe { std::env::set_var("NO_COLOR", "1") };
        assert_eq!(rate_limit_segment("5h", 42.0), "5h ▓▓▓▓░░░░░░  42%");
        assert_eq!(rate_limit_segment("7d", 100.0), "7d ▓▓▓▓▓▓▓▓▓▓ 100%");
        // Past the limit the figure stays on the scale, like the meter's.
        assert_eq!(rate_limit_segment("7d", 130.0), "7d ▓▓▓▓▓▓▓▓▓▓ 100%");
        // The colour is picked from the figure itself — no reserve applies.
        assert_eq!(usage_parts(85.0, 85.0).0, "1;31");
        assert_eq!(usage_parts(42.0, 42.0).0, "32");
    }

    #[test]
    fn the_subscription_meters_follow_the_context_meter() {
        unsafe { std::env::set_var("NO_COLOR", "1") };
        let base = scratch("rate-limits");
        let config = AppConfig {
            base_dir: base.join("switch"),
        };
        let account = config.accounts_dir().join("work");
        std::fs::create_dir_all(&account).unwrap();
        let payload = serde_json::json!({
            "context_window": {"total_input_tokens": 393_500,
                               "context_window_size": 1_000_000,
                               "remaining_percentage": 61},
            "rate_limits": {"five_hour": {"used_percentage": 42, "resets_at": 1},
                            "seven_day": {"used_percentage": 18, "resets_at": 1}}
        });
        let segs = segments(&payload, &config, Some(&account), None);
        let n = segs.len();
        assert!(n >= 4, "got {segs:?}");
        assert!(segs[n - 3].ends_with(" 39%"), "context meter: {segs:?}");
        assert_eq!(segs[n - 2], "5h ▓▓▓▓░░░░░░  42%");
        assert_eq!(segs[n - 1], "7d ▓░░░░░░░░░  18%");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn usage_segment_includes_rounded_percent() {
        // NO_COLOR keeps the assertion free of escape codes.
        unsafe { std::env::set_var("NO_COLOR", "1") };
        let seg = usage_segment(32.4, 32.4);
        assert!(seg.contains("32%"), "got {seg:?}");
        assert!(seg.contains('▓') && seg.contains('░'), "got {seg:?}");
    }

    // The number on screen is the used share of the whole window, so it
    // agrees with what Claude Code reports for the same session. It used to
    // be scaled to the usable window instead: a session at 393.5k of 1M read
    // as 39% in the application and 47% here, two numbers for one quantity.
    #[test]
    fn the_percentage_shown_is_the_one_the_application_shows() {
        let v: Value = serde_json::from_str(
            r#"{"context_window":{"remaining_percentage":60.65,"context_window_size":1000000}}"#,
        )
        .unwrap();
        unsafe { std::env::set_var("NO_COLOR", "1") };
        let home = empty_config_dir("shown-figure");
        let seg = context_segment(&v, Some(&home), None).expect("a segment");
        assert!(seg.contains("39%"), "got {seg:?}");
        assert!(!seg.contains("47%"), "the old normalised figure: {seg:?}");
        let _ = std::fs::remove_dir_all(&home);
    }

    // Severity is still measured against the usable window, so red keeps
    // meaning "compaction is imminent" rather than a share of the raw window.
    // Those are different numbers for the same session, which is the whole
    // point of passing two values.
    #[test]
    fn the_colour_follows_urgency_while_the_digits_follow_the_window() {
        // Raw 70% used, urgency already past the severe threshold — the two
        // inputs disagree on purpose, which is why there are two of them.
        // Asserted through `usage_parts` so this needs no NO_COLOR: the first
        // version cleared it and broke two unrelated tests in the full suite.
        let (code, body) = usage_parts(70.0, 85.0);
        assert_eq!(code, "1;31", "colour must follow urgency");
        assert!(
            body.contains("70%"),
            "digits must be the raw figure: {body:?}"
        );

        // And the other way round: a high raw figure with slack left stays
        // green rather than taking its colour from the digits.
        let (code, body) = usage_parts(70.0, 10.0);
        assert_eq!(code, "32");
        assert!(body.contains("70%"), "{body:?}");
    }

    // The segment is the last thing on the line, so any width change moves
    // everything to its left. Measured before the fix: 14 columns below the
    // severe threshold, 16 above it (a `💀 ` was prepended), 17 at 100%.
    #[test]
    fn the_segment_width_never_changes() {
        let widths: std::collections::BTreeSet<usize> =
            [0.0, 5.0, 39.0, 66.0, 67.0, 79.0, 80.0, 95.0, 99.4, 100.0]
                .into_iter()
                .map(|p| usage_parts(p, p).1.chars().count())
                .collect();
        assert_eq!(
            widths.len(),
            1,
            "the segment changes width across the range: {widths:?}"
        );
    }

    // A width that is stable only while the colour is stable would still
    // drift, since severity and width used to change together.
    #[test]
    fn crossing_the_severe_threshold_does_not_change_the_width() {
        let below = usage_parts(66.0, 79.9).1.chars().count();
        let above = usage_parts(67.0, 80.0).1.chars().count();
        assert_eq!(below, above);
    }

    // `CLAUDE_CODE_AUTO_COMPACT_WINDOW` and `autoCompactWindow` are a window
    // in tokens, not a reserve to subtract. Read as a reserve, a 400k setting
    // on a 1M model became a 40% reserve and the digits still counted against
    // the full 1M: a session held to 400k, and all but out of room, showed a
    // bar a third full.
    #[test]
    fn a_lowered_auto_compact_window_is_what_the_meter_counts_against() {
        // 393.5k of a 1M model window, but the session is held to 400k, so it
        // is all but full: 393.5 / 400 = 98.375%.
        let effective = effective_window(1_000_000.0, Some(400_000.0));
        assert_eq!(effective, 400_000.0);
        let shown = used_share(393_500.0, effective);
        assert!((shown - 98.375).abs() < 0.01, "got {shown}");

        // Nothing configured: the model window stands and the share is
        // Claude Code's own, unscaled.
        let plain = effective_window(1_000_000.0, None);
        assert_eq!(plain, 1_000_000.0);
        assert!((used_share(393_500.0, plain) - 39.35).abs() < 0.01);
    }

    // Claude Code clamps the configured window to the model's own, so a
    // 1M setting on a 200k model is still a 200k session.
    #[test]
    fn a_window_above_the_models_own_is_clamped_to_it() {
        assert_eq!(effective_window(200_000.0, Some(1_000_000.0)), 200_000.0);
        // And a nonsensical one is ignored rather than dividing by it.
        assert_eq!(effective_window(200_000.0, Some(0.0)), 200_000.0);
        assert_eq!(used_share(100_000.0, 0.0), 0.0);
    }

    #[test]
    fn the_shown_share_never_leaves_the_scale() {
        // Past the configured window — the model window is what Claude Code
        // holds the session to, and it is larger than the compaction trigger.
        assert_eq!(used_share(500_000.0, 400_000.0), 100.0);
        // An empty context, and a count that cannot be right.
        assert_eq!(used_share(0.0, 400_000.0), 0.0);
        assert_eq!(used_share(-5.0, 400_000.0), 0.0);
    }

    // `remaining_percentage` is rounded to a whole number before it is sent,
    // so recovering tokens from it and then scaling to a smaller window
    // multiplies the rounding error by total/effective: one point of a 1M
    // window is 10k tokens, which is 2.5 points of a 400k window. The exact
    // count in `total_input_tokens` is the same sum Claude Code divides, so
    // it is used when present.
    #[test]
    fn the_exact_token_count_is_preferred_to_the_rounded_percentage() {
        let exact = serde_json::json!({
            "context_window": {
                "remaining_percentage": 61.0,
                "context_window_size": 1_000_000,
                "total_input_tokens": 393_500,
            }
        });
        assert_eq!(used_tokens(&exact, 61.0, 1_000_000.0), 393_500.0);
        assert!(
            (used_share(used_tokens(&exact, 61.0, 1_000_000.0), 400_000.0) - 98.375).abs() < 0.01
        );

        // Without it, the rounded percentage is all there is: 39% of 1M is
        // 390k, which is 97.5% of a 400k window — a point adrift, and the
        // reason the exact count is preferred.
        let rounded = serde_json::json!({
            "context_window": { "remaining_percentage": 61.0, "context_window_size": 1_000_000 }
        });
        assert_eq!(used_tokens(&rounded, 61.0, 1_000_000.0), 390_000.0);
        assert_eq!(
            used_share(used_tokens(&rounded, 61.0, 1_000_000.0), 400_000.0),
            97.5
        );

        // A nonsense count falls back rather than poisoning the meter.
        let bad = serde_json::json!({
            "context_window": {
                "remaining_percentage": 61.0,
                "context_window_size": 1_000_000,
                "total_input_tokens": -1,
            }
        });
        assert_eq!(used_tokens(&bad, 61.0, 1_000_000.0), 390_000.0);
    }

    // The environment variable is parsed the way Claude Code parses it: a
    // k/m suffix, a clamp to 100000..=1000000, and an unusable size ignored.
    // Read as a plain integer, `400k` was ignored and `1` became a one-token
    // window that pinned the meter at 100% on an empty context.
    #[test]
    fn the_environment_window_is_parsed_the_way_claude_code_parses_it() {
        assert_eq!(env_window("400000"), Some(400_000.0));
        assert_eq!(env_window(" 400000 "), Some(400_000.0));
        assert_eq!(env_window("400k"), Some(400_000.0));
        assert_eq!(env_window("400K"), Some(400_000.0));
        assert_eq!(env_window("0.5m"), Some(500_000.0));
        // Clamped to the bounds, not dropped.
        assert_eq!(env_window("50000"), Some(100_000.0));
        assert_eq!(env_window("1"), Some(100_000.0));
        assert_eq!(env_window("2m"), Some(1_000_000.0));
        // Not a usable size.
        assert_eq!(env_window("0"), None);
        assert_eq!(env_window(""), None);
        assert_eq!(env_window("lots"), None);
        assert_eq!(env_window("k"), None);
        assert_eq!(env_window("-400000"), None);
    }

    #[test]
    fn the_default_reserve_decides_the_colour() {
        // Remaining == the default 16.5% reserve: usable window fully spent.
        assert_eq!(used_of_usable(16.5), 100.0);
        // An empty context reads as nothing used.
        assert_eq!(used_of_usable(100.0), 0.0);
        // Past the trigger it stays pinned at the top of the scale.
        assert_eq!(used_of_usable(0.0), 100.0);
    }

    // The order of these three files is what decides which window wins, and
    // it used to rest on the order of two `push` calls that no test read:
    // swapping them left every test green.
    #[test]
    fn the_settings_files_are_read_highest_precedence_first() {
        let files = settings_files_in(Some("/w/proj"), Some(Path::new("/h/.claude")));
        // Compared as paths, not as strings: `Path`'s equality is
        // component-wise, where a rendered string carries the platform's
        // separator and this test failed on Windows for saying `\` where it
        // meant "the next component".
        assert_eq!(
            files,
            vec![
                Path::new("/w/proj/.claude/settings.local.json").to_path_buf(),
                Path::new("/w/proj/.claude/settings.json").to_path_buf(),
                Path::new("/h/.claude/settings.json").to_path_buf(),
            ]
        );

        // Either end may be missing: a payload without a directory, and a
        // machine where neither `CLAUDE_CONFIG_DIR` nor a home dir resolves.
        assert_eq!(
            settings_files_in(None, Some(Path::new("/h/.claude"))),
            vec![std::path::PathBuf::from("/h/.claude/settings.json")]
        );
        assert_eq!(settings_files_in(Some("/w/proj"), None).len(), 2);
        assert!(settings_files_in(None, None).is_empty());
    }

    #[test]
    fn the_highest_precedence_settings_file_decides_the_window() {
        let local = serde_json::json!({ "autoCompactWindow": 400_000 });
        let project = serde_json::json!({ "autoCompactWindow": 600_000 });
        let user = serde_json::json!({ "autoCompactWindow": 900_000 });
        assert_eq!(
            window_from_docs(&[local, project.clone(), user.clone()], "claude-opus-5"),
            Some(400_000.0)
        );
        // A file that says nothing is skipped, not treated as "auto".
        let silent = serde_json::json!({ "model": "opus" });
        assert_eq!(
            window_from_docs(&[silent, project, user], "claude-opus-5"),
            Some(600_000.0)
        );
        assert_eq!(window_from_docs(&[], "claude-opus-5"), None);
    }

    #[test]
    fn a_model_block_replaces_the_top_level_window_for_that_model() {
        let doc = serde_json::json!({
            "autoCompactWindow": 900_000,
            "modelSettings": { "claude-opus-5": { "autoCompactWindow": 400_000 } },
        });
        assert_eq!(
            settings_window(&doc, "claude-opus-5"),
            Some(WindowSetting::Tokens(400_000.0))
        );
        // Another model falls through to the top-level value.
        assert_eq!(
            settings_window(&doc, "claude-sonnet-5"),
            Some(WindowSetting::Tokens(900_000.0))
        );

        // "auto" in a model block means this model keeps its own window — it
        // replaces the top-level value rather than falling through to it.
        let auto = serde_json::json!({
            "autoCompactWindow": 400_000,
            "modelSettings": { "claude-opus-5": { "autoCompactWindow": "auto" } },
        });
        assert_eq!(
            settings_window(&auto, "claude-opus-5"),
            Some(WindowSetting::Auto)
        );
        // It also settles the question for the files below it: a lower-
        // precedence window must not be picked up after an "auto".
        let below = serde_json::json!({ "autoCompactWindow": 500_000 });
        assert_eq!(window_from_docs(&[auto, below], "claude-opus-5"), None);
    }

    // Claude Code: "The canonical model name as key also matches its dated,
    // [1m], Bedrock and Vertex spellings."
    #[test]
    fn a_canonical_key_matches_the_models_other_spellings() {
        for id in [
            "claude-opus-5",
            "claude-opus-5[1m]",
            "claude-opus-5-20260301",
            "claude-opus-5@20260301",
            "us.anthropic.claude-opus-5-v1:0",
        ] {
            assert!(model_key_matches("claude-opus-5", id), "{id}");
        }
        // A different model with a longer name is not the same model.
        assert!(!model_key_matches("claude-opus-5", "claude-opus-5-5"));
        assert!(!model_key_matches("claude-opus-5", "claude-sonnet-5"));
        // And the key may itself be written in one of those spellings.
        assert!(model_key_matches("claude-opus-5[1m]", "claude-opus-5"));
        // A Bedrock inference-profile ARN carries the same name.
        assert!(model_key_matches(
            "claude-opus-5",
            "arn:aws:bedrock:us-east-1:1:inference-profile/us.anthropic.claude-opus-5-v1:0"
        ));
    }

    // Every strip in `canonical_model` is string surgery standing in for
    // Claude Code's model registry, and two of them used to reach too far:
    // one model's window was applied to another.
    #[test]
    fn a_key_that_is_merely_similar_is_not_the_same_model() {
        // `-v2` in a Vertex name is part of the model, not a Bedrock
        // revision — those always carry the `:`, as in `-v1:0`.
        assert!(!model_key_matches(
            "claude-3-5-sonnet",
            "claude-3-5-sonnet-v2@20240620"
        ));
        assert!(!model_key_matches("claude-opus-5-v2", "claude-opus-5"));
        assert!(model_key_matches(
            "claude-3-5-sonnet-v2",
            "claude-3-5-sonnet-v2@20240620"
        ));

        // A dotted prefix is a provider prefix only when it ends in
        // `anthropic`; `foo.claude-opus-5` is not this model.
        assert!(!model_key_matches("foo.claude-opus-5", "claude-opus-5"));
        assert!(model_key_matches(
            "us.anthropic.claude-opus-5-v1:0",
            "claude-opus-5"
        ));

        // An alias goes through Claude Code's registry, which is not
        // reachable from here, so it matches nothing rather than guessing.
        assert!(!model_key_matches("opus", "claude-opus-5"));
        assert!(!model_key_matches("sonnet", "claude-sonnet-5"));
    }

    // Out of Claude Code's accepted 100000..=1000000, a value is reported as
    // invalid and ignored. Ignoring it here keeps the meter on the model
    // window rather than inventing a window Claude Code is not using.
    #[test]
    fn an_out_of_range_or_malformed_window_is_ignored() {
        for bad in [
            serde_json::json!({ "autoCompactWindow": 50_000 }),
            serde_json::json!({ "autoCompactWindow": 2_000_000 }),
            serde_json::json!({ "autoCompactWindow": "400k" }),
            serde_json::json!({ "autoCompactWindow": true }),
            // Claude Code's schema is `int()`, so a fractional size fails it.
            serde_json::json!({ "autoCompactWindow": 400_000.5 }),
            serde_json::json!({ "autoCompactWindow": null }),
        ] {
            assert_eq!(settings_window(&bad, "claude-opus-5"), None, "{bad}");
        }
        // The boundaries themselves are accepted.
        let min = serde_json::json!({ "autoCompactWindow": 100_000 });
        assert_eq!(
            settings_window(&min, "claude-opus-5"),
            Some(WindowSetting::Tokens(100_000.0))
        );
        let max = serde_json::json!({ "autoCompactWindow": 1_000_000 });
        assert_eq!(
            settings_window(&max, "claude-opus-5"),
            Some(WindowSetting::Tokens(1_000_000.0))
        );
    }

    // Two attributes have been wrong here. Blink (SGR 5) never rendered:
    // Claude Code parses it and drops it, keeping only colour, dim, bold,
    // italic, underline, strikethrough and inverse. Inverse then replaced it
    // and survived projection but repainted the whole segment background, so
    // the bar stopped reading as a bar and appeared to swim. Bold is emphasis
    // that leaves the cell alone.
    #[test]
    fn the_near_limit_warning_uses_an_attribute_that_survives() {
        assert_eq!(severity_code(85.0), "1;31");

        // Every code this can emit, listed so a future edit that reintroduces
        // blink fails here. Scanning for a "5" parameter would not do: the
        // orange code is `38;5;208`, where the 5 selects the 256-colour
        // palette and has nothing to do with blinking.
        let emitted: std::collections::BTreeSet<&str> = [0.0, 50.0, 65.0, 80.0, 100.0]
            .into_iter()
            .map(severity_code)
            .collect();
        assert_eq!(
            emitted,
            ["1;31", "32", "33", "38;5;208"].into_iter().collect(),
            "an unexpected SGR code appeared — check it survives Claude Code's \
             projection, which keeps only colour, dim, bold, italic, underline, \
             strikethrough and inverse"
        );
    }

    #[test]
    fn severity_steps_at_the_documented_thresholds() {
        assert_eq!(severity_code(49.9), "32");
        assert_eq!(severity_code(50.0), "33");
        assert_eq!(severity_code(64.9), "33");
        assert_eq!(severity_code(65.0), "38;5;208");
        assert_eq!(severity_code(79.9), "38;5;208");
        assert_eq!(severity_code(80.0), "1;31");
    }

    // The skull is gone on purpose: it was prepended only past the severe
    // threshold, so crossing it shifted the whole line — by two columns, or
    // more in the terminals that render the emoji double-width, and they
    // disagree. Colour carries severity now, at no cost in layout.
    #[test]
    fn no_marker_is_prepended_at_any_level() {
        for p in [0.0, 40.0, 80.0, 85.0, 100.0] {
            let seg = usage_parts(p, p).1;
            assert!(!seg.contains('💀'), "marker reappeared at {p}: {seg:?}");
            assert!(
                seg.starts_with('▓') || seg.starts_with('░'),
                "the bar must start the segment at {p}: {seg:?}"
            );
        }
    }

    #[test]
    fn the_reserve_shows_in_the_colour_not_in_the_digits() {
        // The window variable used to have to be cleared here, because
        // `configured_window` read it itself and another test could have set
        // it. It is a parameter now, so there is nothing process-wide left
        // to clear.
        unsafe { std::env::set_var("NO_COLOR", "1") };
        // remaining == the 16.5% reserve: the *usable* window is fully spent,
        // but 83.5% of the real window is what has been used and what Claude
        // Code reports. The digits say so; severity is the colour's job, and
        // `severity_steps_at_the_documented_thresholds` covers that.
        let v = serde_json::json!({
            "context_window": { "remaining_percentage": 16.5, "context_window_size": 1_000_000 }
        });
        let home = empty_config_dir("reserve-colour");
        let seg = context_segment(&v, Some(&home), None).unwrap();
        assert!(seg.contains("84%"), "got {seg:?}");
        assert!(
            !seg.contains("100%"),
            "the old normalised figure is back: {seg:?}"
        );

        // A fresh context reads as nothing used, either way round.
        let v = serde_json::json!({
            "context_window": { "remaining_percentage": 100.0, "context_window_size": 1_000_000 }
        });
        assert!(
            context_segment(&v, Some(&home), None)
                .unwrap()
                .contains("0%")
        );

        // And a full one reads as full rather than overflowing.
        let v = serde_json::json!({
            "context_window": { "remaining_percentage": 0.0, "context_window_size": 1_000_000 }
        });
        assert!(
            context_segment(&v, Some(&home), None)
                .unwrap()
                .contains("100%")
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn context_segment_absent_without_context_window() {
        let v = serde_json::json!({ "model": { "display_name": "Opus" } });
        // No config dir needed: there is no figure to assert, and the block
        // is missing, so nothing is read at all.
        assert!(context_segment(&v, None, None).is_none());
    }

    #[test]
    fn project_name_prefers_project_dir() {
        let v = serde_json::json!({
            "workspace": {"project_dir": "/a/b/myproj", "current_dir": "/a/b/myproj/sub"}
        });
        assert_eq!(project_name(&v).as_deref(), Some("myproj"));
    }

    #[test]
    fn project_name_falls_back_to_cwd() {
        let v = serde_json::json!({ "cwd": "/x/y/zproj" });
        assert_eq!(project_name(&v).as_deref(), Some("zproj"));
    }

    #[test]
    fn paint_respects_no_color() {
        unsafe { std::env::set_var("NO_COLOR", "1") };
        assert_eq!(paint("31", "hi"), "hi");
    }

    #[test]
    fn command_path_uses_forward_slashes() {
        // Whatever the platform, the rendered command must never contain a
        // backslash — Git Bash (used by Claude Code on Windows) would treat it
        // as an escape and the status line would render blank.
        let p = Path::new("base").join("bin").join("claude-acc");
        let rendered = command_path(&p);
        assert!(
            !rendered.contains('\\'),
            "command path must not contain backslashes: {rendered:?}"
        );
        assert!(rendered.contains("bin/claude-acc"), "got {rendered:?}");
    }
}
