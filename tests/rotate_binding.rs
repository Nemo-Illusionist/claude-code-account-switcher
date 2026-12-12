//! A directory bound to several accounts, driven through the real binary.
//!
//! The unit tests next to `resolve::pick` and the links storage pin the
//! decision and the file format; what they cannot see is whether the command
//! a person types reaches them — `link --add` has to parse, write, warn, and
//! the listing has to read back what was written. Mutating the wiring between
//! those pieces leaves the unit tests green.
//!
//! Unix only: the scratch home is set through `HOME`, which is what
//! `dirs::home_dir` reads there. On Windows it reads the profile from the
//! registry instead, so the same test would run against the real
//! `~/.claude-switch`.
#![cfg(unix)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

struct Scratch {
    home: PathBuf,
    project: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let base = std::env::temp_dir().join(format!("cc-rotate-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = base.join("home");
        let project = base.join("project");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&project).unwrap();
        for name in ["work", "work-2", "work-3"] {
            fs::create_dir_all(home.join(".claude-switch/accounts").join(name)).unwrap();
        }
        // macOS puts the temp dir behind a symlink (/var -> /private/var) and
        // the binary sees the resolved path, so the key the links file is
        // written under is the canonical one.
        let home = home.canonicalize().unwrap();
        let project = project.canonicalize().unwrap();
        Self { home, project }
    }

    fn acc(&self, args: &[&str]) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_claude-acc"))
            .args(args)
            .current_dir(&self.project)
            .env("HOME", &self.home)
            .env("CLAUDE_ACC_LANG", "en")
            .output()
            .expect("failed to run claude-acc");
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    }

    /// Bind the project directly, without going through `link`: a test about
    /// what `remove` does to an existing multi-account binding must not get
    /// that binding from the feature it is testing against.
    fn bind(&self, accounts: &str) {
        let dir = self.home.join(".claude-switch");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("links"),
            format!("{}={}\n", self.project.to_str().unwrap(), accounts),
        )
        .unwrap();
    }

    fn links(&self) -> String {
        fs::read_to_string(self.home.join(".claude-switch/links")).unwrap_or_default()
    }

    /// Claude Code's own cached reading for one account, as it writes it:
    /// `cachedUsageUtilization` stamped with the account it belongs to.
    /// `resets_at` is what decides whether the figure still describes the
    /// window running now.
    fn seed_usage(&self, name: &str, used: &str, resets_at: &str) {
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let json = format!(
            r#"{{"oauthAccount":{{"accountUuid":"uuid-{name}"}},
                 "cachedUsageUtilization":{{"accountUuid":"uuid-{name}",
                   "fetchedAtMs":{now_ms},
                   "utilization":{{"five_hour":{{"utilization":{used},
                     "resets_at":"{resets_at}"}}}}}}}}"#
        );
        let dir = self.home.join(".claude-switch/accounts").join(name);
        fs::write(dir.join(".claude.json"), json).unwrap();
    }

    fn forget_usage(&self, name: &str) {
        let _ = fs::remove_file(
            self.home
                .join(".claude-switch/accounts")
                .join(name)
                .join(".claude.json"),
        );
    }

    fn project_line(&self) -> String {
        let prefix = format!("{}=", self.project.to_str().unwrap());
        self.links()
            .lines()
            .find(|l| l.starts_with(&prefix))
            .map(|l| l[prefix.len()..].to_string())
            .unwrap_or_default()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Some(base) = self.home.parent() {
            let _ = fs::remove_dir_all(base);
        }
    }
}

const FUTURE: &str = "2099-01-01T00:00:00Z";
const PAST: &str = "2020-01-01T00:00:00Z";

#[test]
fn add_binds_a_second_account_and_says_what_that_changes() {
    let s = Scratch::new("add");
    s.acc(&["link", "work"]);
    let out = s.acc(&["link", "work-2", "--add"]);

    assert_eq!(s.project_line(), "work,work-2");
    // The cost of rotating is not guessable from the command, so it is said
    // at the moment the binding becomes a rotating one.
    assert!(
        out.contains("rotates between work, work-2"),
        "no rotation warning in: {out}"
    );
    assert!(
        out.contains("--resume"),
        "the warning has to name what happens to session history: {out}"
    );
}

#[test]
fn a_plain_link_still_replaces_the_binding() {
    let s = Scratch::new("replace");
    s.acc(&["link", "work"]);
    s.acc(&["link", "work-2", "--add"]);
    let out = s.acc(&["link", "work-3"]);
    assert_eq!(s.project_line(), "work-3");
    assert!(
        !out.contains("rotates between"),
        "one account is not a rotation: {out}"
    );
}

#[test]
fn adding_the_same_account_twice_says_so_and_changes_nothing() {
    let s = Scratch::new("dupe");
    s.acc(&["link", "work"]);
    s.acc(&["link", "work-2", "--add"]);
    let out = s.acc(&["link", "work-2", "--add"]);
    assert!(out.contains("nothing to add"), "{out}");
    assert_eq!(s.project_line(), "work,work-2");
}

#[test]
fn an_account_that_does_not_exist_is_refused_before_anything_is_written() {
    let s = Scratch::new("missing");
    s.acc(&["link", "work"]);
    s.acc(&["link", "nope", "--add"]);
    assert_eq!(s.project_line(), "work");
}

#[test]
fn the_listing_names_both_accounts_and_the_one_chosen_now() {
    let s = Scratch::new("list");
    s.acc(&["link", "work"]);
    s.acc(&["link", "work-2", "--add"]);

    s.seed_usage("work", "80", FUTURE);
    s.seed_usage("work-2", "10", FUTURE);
    let out = s.acc(&["links"]);
    assert!(out.contains("work, work-2"), "{out}");
    assert!(out.contains("(now: work-2)"), "{out}");

    // A window whose reset has passed is spent, however high the figure: the
    // account recorded at 100% is the one that is free again.
    s.seed_usage("work", "100", PAST);
    s.seed_usage("work-2", "60", FUTURE);
    let out = s.acc(&["links"]);
    assert!(out.contains("(now: work)"), "{out}");

    // Nothing known about an account counts as free, so it gets used rather
    // than waiting for its owner to open /usage there.
    s.seed_usage("work", "50", FUTURE);
    s.forget_usage("work-2");
    let out = s.acc(&["links"]);
    assert!(out.contains("(now: work-2)"), "{out}");

    // But a figure beats no figure on a tie.
    s.seed_usage("work", "0", FUTURE);
    let out = s.acc(&["links"]);
    assert!(out.contains("(now: work)"), "{out}");
}

#[test]
fn one_account_is_listed_without_a_choice_to_explain() {
    let s = Scratch::new("single");
    s.acc(&["link", "work"]);
    s.seed_usage("work", "90", FUTURE);
    let out = s.acc(&["links"]);
    assert!(out.contains("→ work"), "{out}");
    assert!(!out.contains("(now:"), "nothing to choose between: {out}");
}

#[test]
fn a_fraction_of_a_percent_does_not_split_the_two_implementations() {
    // The zsh script can only compare what `jq` hands it, and `jq` rounds.
    // So the Rust side rounds too: 41.4 and 40.6 are a tie in both, and a
    // tie goes to the account bound first. Without this they would pick
    // different accounts from the same files.
    let s = Scratch::new("round");
    s.bind("work,work-2");
    s.seed_usage("work", "41.4", FUTURE);
    s.seed_usage("work-2", "40.6", FUTURE);
    assert_eq!(s.acc(&["whoami"]).trim(), "work");
    // Far enough apart to round differently, and the figure decides again.
    s.seed_usage("work-2", "39.4", FUTURE);
    assert_eq!(s.acc(&["whoami"]).trim(), "work-2");
}

#[test]
fn a_reset_time_that_will_not_parse_is_not_a_reading() {
    // An undatable figure cannot be told from a spent window, and the zsh
    // side cannot date it at all — jq's strptime fails the whole cache
    // entry. So it counts as nothing known, which loses the tie against an
    // account known to be idle.
    let s = Scratch::new("undatable");
    s.bind("work,work-2");
    s.seed_usage("work", "0", "not a timestamp");
    s.seed_usage("work-2", "0", FUTURE);
    assert_eq!(s.acc(&["whoami"]).trim(), "work-2");
}

#[test]
fn an_account_whose_directory_is_gone_is_not_chosen() {
    // Nothing is known about a deleted account, and unknown counts as free,
    // so without a check it would win every time and then resolve to
    // nothing at launch.
    let s = Scratch::new("gone");
    s.bind("work,work-2");
    s.seed_usage("work", "70", FUTURE);
    fs::remove_dir_all(s.home.join(".claude-switch/accounts/work-2")).unwrap();
    assert_eq!(s.acc(&["whoami"]).trim(), "work");
}

#[test]
fn status_and_whoami_name_the_account_a_launch_would_take() {
    // Naming the first bound account would tell someone the directory uses
    // one account while a launch there picks another.
    let s = Scratch::new("status");
    s.bind("work,work-2");
    s.seed_usage("work", "80", FUTURE);
    s.seed_usage("work-2", "10", FUTURE);
    let status = s.acc(&["status"]);
    assert!(status.contains("work-2"), "{status}");
    assert_eq!(s.acc(&["whoami"]).trim(), "work-2");

    s.seed_usage("work", "10", FUTURE);
    s.seed_usage("work-2", "80", FUTURE);
    assert_eq!(s.acc(&["whoami"]).trim(), "work");
}

#[test]
fn removing_one_account_leaves_the_directory_bound_to_the_others() {
    let s = Scratch::new("remove");
    // The old removal compared the whole value of the line, so once a line
    // could hold several names it matched none of them and the removed
    // account stayed bound. Written straight to the file, so the check fails
    // on a build without `--add` rather than passing on a one-account
    // binding.
    s.bind("work,work-2");
    s.acc(&["remove", "work-2", "--force", "--purge"]);
    assert_eq!(s.project_line(), "work");
}
