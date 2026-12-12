use crate::config::{AppConfig, validate_name};
use crate::environment::strip_claude_auth_env;
use crate::i18n::{I18n, Msg};
use crate::identity;
use crate::sessions;
use crate::windows_invocation::{InvocationError, claude_command};
use std::path::Path;
use std::process::Command;

/// Builds the `claude` invocation for `run`. For the "default" account this
/// must strip any inherited `CLAUDE_CONFIG_DIR` (e.g. exported by the shell's
/// directory-link hook) so `claude-acc run default` really runs the standard
/// ~/.claude/ account rather than whatever the current directory is linked to.
///
/// `claude` on PATH usually resolves to claude-acc's own IDE wrapper
/// (~/.claude-switch/bin/claude, see src/ide.rs), which re-derives
/// CLAUDE_CONFIG_DIR from $PWD whenever it finds the var unset — that would
/// silently undo the "default" request in a linked directory. CLAUDE_ACC_RUN_DEFAULT
/// tells the wrapper this is an explicit default run so it skips that step.
///
/// Also strips ANTHROPIC_API_KEY / ANTHROPIC_AUTH_TOKEN / CLAUDE_CODE_OAUTH_TOKEN /
/// AWS_BEARER_TOKEN_BEDROCK — any of these leaking in from the parent shell can
/// override which identity claude actually uses, regardless of CLAUDE_CONFIG_DIR.
///
/// On Windows, `claude` is spawned through the hardened invocation in
/// windows_invocation.rs — see its module doc for why a plain
/// `Command::new("claude").args(args)` isn't safe there.
fn build_command(args: &[String], acc_dir: Option<&Path>) -> Result<Command, InvocationError> {
    let mut cmd = claude_command(args)?;
    match acc_dir {
        Some(dir) => {
            cmd.env("CLAUDE_CONFIG_DIR", dir);
            cmd.env_remove("CLAUDE_ACC_RUN_DEFAULT");
        }
        None => {
            cmd.env_remove("CLAUDE_CONFIG_DIR");
            cmd.env("CLAUDE_ACC_RUN_DEFAULT", "1");
        }
    }
    strip_claude_auth_env(&mut cmd);
    Ok(cmd)
}

/// Whether the arguments `run` forwards start one of Claude Code's own
/// authentication flows — the ones that write or delete Keychain entries.
///
/// This matters because `claude auth login` has been observed writing to the
/// *standard* account's Keychain entries even when it was scoped to another
/// `CLAUDE_CONFIG_DIR`: the bare pre-2.1 service and `~/.claude`'s scoped
/// one, both of which `identity::side_effect_keychain_services` names. `add`
/// and `login` have always bracketed their own spawn with a snapshot for
/// that reason. `run` forwards the very same flows verbatim — a
/// `claude-acc run <account> setup-token` is a login by another name — and
/// was not bracketing anything, so that collateral write landed on the
/// standard account and stayed.
///
/// The subcommand list is read from `claude --help` / `claude auth --help`
/// of 2.1.346: `auth` takes `login`, `logout`, `status` and `help`, and
/// `setup-token` is a top-level command. That `setup-token` writes the same
/// entries as `auth login` is inferred from it being the same auth family —
/// it was not reproduced, since doing so means completing a real login — and
/// the guard is cheap enough to cover it either way. `login` and `logout`
/// are the ones this guards; `status` and `help` are left out because bracketing them
/// would restore entries for no reason.
///
/// **This covers the commands that log in, not everything that can write a
/// credential.** Claude Code refreshes an expired OAuth token and stores
/// the result from an ordinary session too — its build carries
/// `oauth_refresh_store_refused` and `secure_storage_credentials_write`
/// next to the Keychain calls — and `/login` inside a running session never
/// appears in an argument list at all. Neither is guarded, and guarding
/// them would be worse: a bracket around a session that lasts hours
/// restores, at its exit, whatever the entries were when it started,
/// rolling back a `login default` made in another terminal meanwhile. Nor
/// does the guard reach a credential that went to the plaintext
/// `.credentials.json` fallback, or the companion item an oversized one is
/// split across — only the two base services are captured.
///
/// **Matched against the first argument only.** Claude Code accepts
/// `claude [options] [command]`, so options — some of which take values —
/// may precede the subcommand, and this tool cannot know that grammar for
/// every build it is pointed at. Scanning the whole list instead would fire
/// on a prompt that merely contains the word
/// (`run <account> "how do I use setup-token"`), whose bracket carries the
/// roll-back hazard above. The cost is real misses, not only exotic ones:
/// `run <account> --debug auth login` is exactly what someone types when a
/// login misbehaves, and it goes unguarded. A miss leaves the behaviour
/// that shipped before this guard existed.
///
/// Not interrupt-safe either: Ctrl-C at the browser prompt kills
/// `claude-acc` along with `claude`, so the restore never runs and the
/// collateral write stands. Same outcome as a miss — the entries are not
/// destroyed — but it is not protection.
fn starts_an_auth_flow(args: &[String]) -> bool {
    match args.split_first() {
        Some((first, _)) if first == "setup-token" => true,
        Some((first, rest)) if first == "auth" => {
            matches!(rest.first().map(String::as_str), Some("login" | "logout"))
        }
        _ => false,
    }
}

/// Spawn, optionally bracketed by the Keychain snapshot/restore pair.
///
/// The three steps are parameters rather than calls because the defect was
/// the *shape* of this code, not a value it computed: `run` spawned an auth
/// flow with nothing around it. `starts_an_auth_flow` decides whether to
/// guard and is tested on its own; what is tested here is that a guarded
/// spawn takes the snapshot **before** the spawn and restores it after,
/// and that an unguarded one touches the Keychain not at all. Neither
/// needs a Keychain or a `claude` to exist.
fn spawn_bracketed<S>(
    guard: bool,
    snapshot: impl FnOnce() -> S,
    spawn: impl FnOnce() -> i32,
    restore: impl FnOnce(S),
) -> i32 {
    if !guard {
        return spawn();
    }
    let snapshot = snapshot();
    let code = spawn();
    restore(snapshot);
    code
}

pub fn run(config: &AppConfig, i18n: &I18n, name: &str, args: &[String]) {
    if name == "default" {
        let dir = crate::identity::standard_token_dir();
        if let Some(dir) = dir.as_deref() {
            super::session::preflight_resume(config, i18n, args, sessions::DEFAULT_LABEL, dir);
        }
        std::process::exit(super::spawn_claude(build_command(args, None), i18n));
    }

    if !validate_name(name) {
        i18n.print(Msg::NameInvalid);
        std::process::exit(1);
    }

    if !config.account_exists(name) {
        i18n.print(Msg::LoginNotFound(name.to_string()));
        std::process::exit(1);
    }

    let acc_dir = config.account_path(name);
    claude_acc::desktop_fallback::fill(config, &acc_dir);
    super::session::preflight_resume(config, i18n, args, name, &acc_dir);
    let built = build_command(args, Some(&acc_dir));

    // An auth flow forwarded to another account must not take the standard
    // account's credentials with it — see `starts_an_auth_flow`. Bracketed
    // exactly as `add` and `login` do it, and only for a named account: for
    // `default` the standard account's entries *are* the target, which is
    // why that branch returned above without coming through here.
    let code = spawn_bracketed(
        starts_an_auth_flow(args),
        || {
            let guard = identity::snapshot_side_effect_keychain();
            if guard.is_unreadable() {
                i18n.print(Msg::KeychainGuardUnreadable);
            }
            guard
        },
        || super::spawn_claude(built, i18n),
        |guard| {
            if !identity::restore_side_effect_keychain(guard) {
                i18n.print(Msg::KeychainRestoreFailed);
            }
        },
    );
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_account_strips_inherited_config_dir() {
        // Simulate the shell hook having exported CLAUDE_CONFIG_DIR for a
        // linked directory before `claude-acc run default` is invoked.
        unsafe {
            std::env::set_var("CLAUDE_CONFIG_DIR", "/tmp/some-linked-account");
        }

        let cmd = build_command(&[], None).unwrap();
        let removed = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("CLAUDE_CONFIG_DIR"));

        unsafe {
            std::env::remove_var("CLAUDE_CONFIG_DIR");
        }

        // env_remove() records the key with a `None` value so the child
        // process never sees it, regardless of what the parent inherited.
        assert_eq!(
            removed,
            Some((std::ffi::OsStr::new("CLAUDE_CONFIG_DIR"), None))
        );
    }

    #[test]
    fn default_account_marks_run_default_for_the_ide_wrapper() {
        // The `claude` on PATH is usually claude-acc's own IDE wrapper,
        // which re-derives CLAUDE_CONFIG_DIR from $PWD when it sees the var
        // unset. This marker tells it to skip that for an explicit default run.
        let cmd = build_command(&[], None).unwrap();
        let marker = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("CLAUDE_ACC_RUN_DEFAULT"));

        assert_eq!(
            marker,
            Some((
                std::ffi::OsStr::new("CLAUDE_ACC_RUN_DEFAULT"),
                Some(std::ffi::OsStr::new("1"))
            ))
        );
    }

    #[test]
    fn named_account_sets_config_dir() {
        let dir = Path::new("/tmp/some-account");
        let cmd = build_command(&[], Some(dir)).unwrap();
        let set = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("CLAUDE_CONFIG_DIR"));

        assert_eq!(
            set,
            Some((
                std::ffi::OsStr::new("CLAUDE_CONFIG_DIR"),
                Some(std::ffi::OsStr::new("/tmp/some-account"))
            ))
        );
    }

    #[test]
    fn named_account_clears_run_default_marker() {
        let dir = Path::new("/tmp/some-account");
        let cmd = build_command(&[], Some(dir)).unwrap();
        let marker = cmd
            .get_envs()
            .find(|(k, _)| *k == std::ffi::OsStr::new("CLAUDE_ACC_RUN_DEFAULT"));

        assert_eq!(
            marker,
            Some((std::ffi::OsStr::new("CLAUDE_ACC_RUN_DEFAULT"), None))
        );
    }

    fn argv(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| a.to_string()).collect()
    }

    /// What the three injected steps did, in the order they ran. The
    /// snapshot carries the Keychain state it saw, so a restore that ran
    /// before the spawn — or one handed a value read afterwards — reads
    /// differently here.
    fn trace(guard: bool, keychain_after_spawn: &str) -> (Vec<String>, i32) {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let keychain = RefCell::new("default-token".to_string());
        let code = spawn_bracketed(
            guard,
            || {
                log.borrow_mut().push("snapshot".to_string());
                keychain.borrow().clone()
            },
            || {
                // Stands in for the auth flow's collateral write to the
                // standard account's entries.
                *keychain.borrow_mut() = keychain_after_spawn.to_string();
                log.borrow_mut().push("spawn".to_string());
                7
            },
            |snapshot: String| {
                *keychain.borrow_mut() = snapshot;
                log.borrow_mut().push("restore".to_string());
            },
        );
        let mut out = log.into_inner();
        out.push(format!("keychain={}", keychain.into_inner()));
        (out, code)
    }

    #[test]
    fn a_guarded_spawn_snapshots_first_and_puts_the_entries_back() {
        // Regression: `run <account> setup-token` ran the auth flow with
        // nothing around it, so the write it made to the standard account's
        // Keychain entries (identity::side_effect_keychain_services) was
        // left in place. Expected sequence written out by hand.
        let (log, code) = trace(true, "clobbered-by-the-auth-flow");
        assert_eq!(
            log,
            vec!["snapshot", "spawn", "restore", "keychain=default-token"]
        );
        // The child's exit code is the command's own, not the restore's.
        assert_eq!(code, 7);
    }

    #[test]
    fn an_unguarded_spawn_does_not_touch_the_keychain_at_all() {
        // An ordinary launch must not snapshot: the restore at its exit
        // would roll back a default login made elsewhere in the meantime.
        let (log, code) = trace(false, "written-by-a-long-session");
        assert_eq!(log, vec!["spawn", "keychain=written-by-a-long-session"]);
        assert_eq!(code, 7);
    }

    #[test]
    fn the_auth_flows_that_write_keychain_entries_are_recognised() {
        // Regression: `run <account> setup-token` performed a login without
        // the snapshot/restore `add` and `login` wrap theirs in, so the
        // collateral write to the standard account's Keychain entries (see
        // identity::side_effect_keychain_services) stayed. The three
        // subcommands below are the writers in `claude --help` /
        // `claude auth --help` of 2.1.346.
        assert!(starts_an_auth_flow(&argv(&["setup-token"])));
        assert!(starts_an_auth_flow(&argv(&["auth", "login"])));
        assert!(starts_an_auth_flow(&argv(&["auth", "logout"])));
    }

    #[test]
    fn reads_and_ordinary_launches_are_left_alone() {
        // Bracketing a read would restore entries for no reason, and the
        // restore is not harmless: it would roll back a default login made
        // in another terminal while this one was running.
        assert!(!starts_an_auth_flow(&argv(&["auth", "status"])));
        assert!(!starts_an_auth_flow(&argv(&["auth"])));
        assert!(!starts_an_auth_flow(&argv(&[])));
        assert!(!starts_an_auth_flow(&argv(&["--version"])));
        assert!(!starts_an_auth_flow(&argv(&["doctor"])));
        // `login` alone is not a Claude Code command — `auth login` is. A
        // match here would mean guessing at an argument that goes to the
        // prompt.
        assert!(!starts_an_auth_flow(&argv(&["login"])));
    }

    #[test]
    fn a_prompt_that_merely_mentions_an_auth_command_is_not_one() {
        // The reason the match is anchored to the first argument: a session
        // asking about `setup-token` is an ordinary, possibly long-running
        // launch, and wrapping it would make its exit clobber whatever the
        // standard account's entries had become by then.
        assert!(!starts_an_auth_flow(&argv(&[
            "-p",
            "how do I use setup-token"
        ])));
        assert!(!starts_an_auth_flow(&argv(&["how do I run auth login"])));
    }

    #[test]
    fn an_option_before_the_subcommand_is_a_known_miss() {
        // Not a wish: `claude [options] [command]` lets options with values
        // precede the subcommand, so no first-argument rule can catch this
        // shape, and parsing Claude Code's option grammar is not something
        // this tool can promise across builds. `setup-token` takes no
        // options, so the shape is not one anybody types — and an unguarded
        // run is the behaviour that shipped before, not a new break.
        assert!(!starts_an_auth_flow(&argv(&["--bare", "setup-token"])));
    }

    #[test]
    fn help_for_an_auth_command_is_guarded_too() {
        // `setup-token --help` writes nothing, so this bracket is
        // unnecessary — pinned rather than fixed: distinguishing it means
        // tracking which flags turn a write into a read, and the cost of
        // being wrong in this direction is two Keychain reads on a command
        // that exits at once.
        assert!(starts_an_auth_flow(&argv(&["setup-token", "--help"])));
    }

    #[test]
    fn strips_auth_env_vars_that_could_override_the_selected_account() {
        for acc_dir in [None, Some(Path::new("/tmp/some-account"))] {
            let cmd = build_command(&[], acc_dir).unwrap();
            for var in crate::environment::CLAUDE_AUTH_ENV_VARS {
                let removed = cmd
                    .get_envs()
                    .find(|(k, _)| *k == std::ffi::OsStr::new(*var));
                assert_eq!(
                    removed,
                    Some((std::ffi::OsStr::new(*var), None)),
                    "{var} not stripped for acc_dir={acc_dir:?}"
                );
            }
        }
    }
}
