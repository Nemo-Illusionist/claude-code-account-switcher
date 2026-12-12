//! `run <account> <auth flow>` must not disturb the standard account's
//! credentials — end to end, through the real binary.
//!
//! The unit tests in `src/commands/run.rs` cover the two decisions (is this
//! an auth flow; what does a guarded spawn do in what order). They cannot
//! cover the wiring: that `run` passes *those* decisions to *those* Keychain
//! functions. Three separate mutations of that wiring left the unit suite
//! green, including the one that takes the snapshot and never puts it back —
//! which is the pre-fix behaviour verbatim. So this drives
//! `claude-acc run …` as a process, with `security` and `claude` replaced by
//! stubs on PATH, and asserts the state of the entries afterwards.
//!
//! macOS-only, and the whole file is gated rather than each test: the guard
//! is macOS-only (`identity::guard_is_needed`), so on Linux and Windows
//! there is nothing here to compile, helpers included.
#![cfg(target_os = "macos")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The scoped service name for a config dir, via the `shasum` CLI rather
/// than this crate's own `scoped_service`: an expectation computed by the
/// code under test would agree with a wrong implementation for ever. The
/// derivation itself is pinned separately, against hardcoded digests, in
/// `tests/shell/keychain_service.zsh`.
fn scoped_service(dir: &Path) -> String {
    let out = Command::new("shasum")
        .args(["-a", "256"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .as_mut()
                .expect("stdin")
                .write_all(dir.to_str().expect("utf-8 path").as_bytes())?;
            child.wait_with_output()
        })
        .expect("shasum should run on macOS");
    let digest = String::from_utf8_lossy(&out.stdout);
    format!("Claude Code-credentials-{}", &digest[..8])
}

const LEGACY: &str = "Claude Code-credentials";

struct World {
    root: PathBuf,
    home: PathBuf,
    store: PathBuf,
    bin: PathBuf,
}

impl World {
    /// `security` and `claude` are shell stubs; the "Keychain" is a
    /// directory, one file per service. The stub `claude` writes through the
    /// same stub `security`, so what the test observes is what a real
    /// collateral write would leave behind.
    ///
    /// `read_exit` is what the stub's *reads* exit with when the item is
    /// missing: 44 is `errSecItemNotFound`, which is the ordinary case, and
    /// anything else stands for a Keychain that would not answer — locked,
    /// or a denied access prompt.
    fn new(tag: &str, read_failure: Option<i32>) -> Self {
        let root = std::env::temp_dir().join(format!("cc-run-auth-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let home = root.join("home");
        let store = root.join("keychain");
        let bin = root.join("bin");
        for dir in [&home, &store, &bin] {
            fs::create_dir_all(dir).expect("scratch dirs");
        }
        fs::create_dir_all(home.join(".claude")).expect("standard account dir");
        fs::create_dir_all(home.join(".claude-switch/accounts/omnisgm")).expect("account dir");

        // `-U` matters: without it the real `security` refuses to overwrite
        // an existing item (exit 45, "The specified item already exists")
        // and leaves the old value, so a restore that dropped the flag
        // would silently do nothing. The stub enforces that.
        let read_failure = read_failure.unwrap_or(44);
        fs::write(
            bin.join("security"),
            format!(
                r#"#!/bin/sh
action="$1"; shift
svc=""; blob=""; have_blob=0; update=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        -U) update=1; shift ;;
        -s) svc="$2"; shift 2 ;;
        -a) shift 2 ;;
        -w) if [ "$action" = "add-generic-password" ]; then blob="$2"; have_blob=1; shift 2
            else shift; fi ;;
        *) shift ;;
    esac
done
file="$CC_STORE/$(printf '%s' "$svc" | tr ' /' '__')"
case "$action" in
    add-generic-password)
        [ "$have_blob" = 1 ] || exit 1
        if [ -f "$file" ] && [ "$update" = 0 ]; then exit 45; fi
        # A Keychain that reads but refuses writes: the restore then cannot
        # undo the collateral write, and must say so.
        [ -z "${{CC_WRITE_FAIL:-}}" ] || exit 1
        printf '%s' "$blob" > "$file" ;;
    find-generic-password)
        # A Keychain that will not answer refuses every read, including of
        # an item that is there — which is the whole point: "cannot read"
        # must not look like "not there".
        [ "{read_failure}" = 44 ] || exit {read_failure}
        [ -f "$file" ] || exit 44
        cat "$file" ;;
    delete-generic-password)
        [ -f "$file" ] || exit 44
        rm -f "$file" ;;
    *) exit 1 ;;
esac
"#
            ),
        )
        .expect("security stub");

        // Writes the entry for the dir it was scoped to and clobbers the two
        // the standard account reads — what `claude auth login` was observed
        // doing. Only for the flows that log in; `--version` and
        // `auth status` write nothing.
        fs::write(
            bin.join("claude"),
            r#"#!/bin/sh
scoped() {
    printf 'Claude Code-credentials-%s' "$(printf '%s' "$1" | shasum -a 256 | cut -c1-8)"
}
case "$1 ${2-}" in
    "setup-token "*|"auth login"|"auth logout")
        # One call per service: a service name contains a space, so a
        # space-separated list would split in the middle of one.
        write() {
            security add-generic-password -U -s "$1" -a "$(id -un)" -w 'new-account-token'
        }
        write "$(scoped "$CLAUDE_CONFIG_DIR")"
        write 'Claude Code-credentials'
        # CC_SKIP_STANDARD leaves the standard account's scoped entry alone,
        # so the restore has to delete an item that is not there.
        [ -n "${CC_SKIP_STANDARD:-}" ] || write "$(scoped "$HOME/.claude")"
        exit 7 ;;
esac
exit 0
"#,
        )
        .expect("claude stub");

        for stub in ["security", "claude"] {
            Command::new("chmod")
                .arg("+x")
                .arg(bin.join(stub))
                .status()
                .expect("chmod");
        }
        World {
            root,
            home,
            store,
            bin,
        }
    }

    fn path_for(&self, service: &str) -> PathBuf {
        self.store.join(service.replace([' ', '/'], "_"))
    }

    fn seed(&self, service: &str, blob: &str) {
        fs::write(self.path_for(service), blob).expect("seed entry");
    }

    fn entry(&self, service: &str) -> String {
        fs::read_to_string(self.path_for(service)).unwrap_or_else(|_| "<absent>".to_string())
    }

    fn standard_scoped(&self) -> String {
        scoped_service(&self.home.join(".claude"))
    }

    fn account_scoped(&self) -> String {
        scoped_service(&self.home.join(".claude-switch/accounts/omnisgm"))
    }

    /// `claude-acc run omnisgm <args>`, with the stubs in front of the real
    /// tools and a scratch HOME. Returns (exit code, stdout+stderr).
    fn run(&self, args: &[&str], extra_env: &[(&str, &str)]) -> (i32, String) {
        let mut argv = vec!["run", "omnisgm"];
        argv.extend_from_slice(args);
        self.invoke(&argv, extra_env)
    }

    /// Any other subcommand, same environment. Returns stdout+stderr.
    fn claude_acc(&self, args: &[&str], extra_env: &[(&str, &str)]) -> String {
        self.invoke(args, extra_env).1
    }

    fn invoke(&self, args: &[&str], extra_env: &[(&str, &str)]) -> (i32, String) {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_claude-acc"));
        cmd.args(args);
        cmd.env("HOME", &self.home);
        cmd.env("CC_STORE", &self.store);
        cmd.env(
            "PATH",
            format!(
                "{}:{}",
                self.bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        );
        cmd.env("CLAUDE_ACC_LANG", "en");
        cmd.env_remove("CLAUDE_SECURESTORAGE_CONFIG_DIR");
        for (k, v) in extra_env {
            cmd.env(k, v);
        }
        let out = cmd.output().expect("claude-acc should run");
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        (out.status.code().unwrap_or(-1), text)
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn setup_token_leaves_the_standard_accounts_entries_as_they_were() {
    let w = World::new("guarded", None);
    w.seed(LEGACY, "standard-token");
    w.seed(&w.standard_scoped(), "standard-token");

    let (code, _) = w.run(&["setup-token"], &[]);

    assert_eq!(w.entry(LEGACY), "standard-token");
    assert_eq!(w.entry(&w.standard_scoped()), "standard-token");
    // And the account being logged in to keeps what it just obtained —
    // restoring that too would make the whole command pointless.
    assert_eq!(w.entry(&w.account_scoped()), "new-account-token");
    // The child's exit code reaches the caller.
    assert_eq!(code, 7);
}

#[test]
fn an_entry_that_was_absent_is_absent_again() {
    let w = World::new("absent", None);
    // Nothing seeded: the auth flow creates both, and leaving them would
    // make the new account's token the standard account's credentials.
    let (_, _) = w.run(&["auth", "login"], &[]);

    assert_eq!(w.entry(LEGACY), "<absent>");
    assert_eq!(w.entry(&w.standard_scoped()), "<absent>");
}

#[test]
fn an_ordinary_launch_is_not_bracketed() {
    let w = World::new("plain", None);
    w.seed(LEGACY, "written-meanwhile");

    let (_, _) = w.run(&["--version"], &[]);

    // A restore here would roll back a login made in another terminal while
    // a long session was open.
    assert_eq!(w.entry(LEGACY), "written-meanwhile");
}

#[test]
fn a_keychain_that_will_not_answer_is_left_alone_and_said_so() {
    // Regression: `security` exits 44 for "no such item" and something else
    // when it cannot answer — locked, or the access prompt denied. Reading
    // both as "absent" made the restore *delete*, so a guard meant to keep
    // the standard account signed in signed it out instead.
    let w = World::new("locked", Some(51));
    w.seed(LEGACY, "standard-token");
    w.seed(&w.standard_scoped(), "standard-token");

    let (_, output) = w.run(&["setup-token"], &[]);

    // Not deleted. Overwritten by the flow, because the run went unguarded —
    // which is the old behaviour, and the warning says so rather than
    // leaving the user to find out.
    assert_ne!(w.entry(LEGACY), "<absent>");
    assert_ne!(w.entry(&w.standard_scoped()), "<absent>");
    assert!(
        output.contains("could not read the standard account's Keychain"),
        "expected the unguarded warning, got: {output}"
    );
}

#[test]
fn deleting_an_entry_that_is_already_gone_is_not_a_failure() {
    // `security delete-generic-password` exits 44 when there is nothing to
    // delete, which is the outcome the restore asked for. Counting it as a
    // failure would print the restore-failed warning on the ordinary case
    // where the standard account had no scoped entry to begin with.
    let w = World::new("nodelete", None);

    let (_, output) = w.run(&["setup-token"], &[("CC_SKIP_STANDARD", "1")]);

    assert_eq!(w.entry(LEGACY), "<absent>");
    assert!(
        !output.contains("could not restore"),
        "a delete of an absent entry is not a failure, got: {output}"
    );
}

#[test]
fn login_reports_a_keychain_that_will_not_answer_too() {
    // `run` is not the only caller: `add` and `login` take the same guard,
    // and their warning is wired separately. Driven through `login`, whose
    // spawn the stub answers like any other.
    let w = World::new("login", Some(51));
    w.seed(LEGACY, "standard-token");

    let out = w.claude_acc(&["login", "omnisgm"], &[]);

    assert!(
        out.contains("could not read the standard account's Keychain"),
        "expected the unguarded warning from login, got: {out}"
    );
}

#[test]
fn add_reports_a_keychain_that_will_not_answer_too() {
    // The third caller. `add` creates the directory itself and then runs the
    // same login, so its warning is wired separately again.
    let w = World::new("add", Some(51));
    w.seed(LEGACY, "standard-token");

    let out = w.claude_acc(&["add", "fresh-account"], &[]);

    assert!(
        out.contains("could not read the standard account's Keychain"),
        "expected the unguarded warning from add, got: {out}"
    );
}

#[test]
fn a_restore_that_cannot_be_written_is_reported() {
    // Otherwise the standard account quietly holds the new account's token,
    // and the first sign of it is a `claude` start under the wrong identity.
    let w = World::new("writefail", None);
    w.seed(LEGACY, "standard-token");
    w.seed(&w.standard_scoped(), "standard-token");

    let (_, output) = w.run(&["setup-token"], &[("CC_WRITE_FAIL", "1")]);

    assert!(
        output.contains("could not restore the standard account's Keychain"),
        "expected the restore-failed warning, got: {output}"
    );
}

#[test]
fn a_shared_credential_store_is_not_guarded() {
    // CLAUDE_SECURESTORAGE_CONFIG_DIR points every config dir at one entry,
    // so the item the login writes *is* the standard account's. Restoring it
    // threw the fresh credentials away and said nothing.
    let w = World::new("shared", None);
    w.seed(LEGACY, "standard-token");

    let (_, _) = w.run(&["setup-token"], &[("CLAUDE_SECURESTORAGE_CONFIG_DIR", "")]);

    assert_eq!(w.entry(LEGACY), "new-account-token");
}
