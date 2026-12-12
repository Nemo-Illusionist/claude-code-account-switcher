use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Filename the installed binary lives under inside `~/.claude-switch/bin/`.
/// Windows requires the `.exe` extension or the OS won't execute the file
/// even when the path is given explicitly.
pub fn binary_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "claude-acc.exe"
    } else {
        "claude-acc"
    }
}

/// Account names: ASCII letters, digits, hyphens, underscores. Rejects path
/// separators, regex metacharacters, whitespace, and unicode — anything
/// unsafe in a filesystem path or shell expansion.
pub fn validate_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Whether `name` is the reserved "default" name — not a real managed
/// account directory, used across commands to mean "the standard ~/.claude
/// account". `add`, `remove`, and `clone-settings` reject it as a target
/// (there's nothing to add/remove/clone-into for the standard account).
pub fn is_reserved_name(name: &str) -> bool {
    name == "default"
}

pub struct AppConfig {
    pub base_dir: PathBuf,
}

/// The contents of `accounts/`, as `read_accounts_dir` reads them.
///
/// The two reported lists are split by what the user can do about them, not
/// by what the entry is, because that is what the hint has to say — and a
/// hint that is false for part of its own list is worse than none.
///
/// The name decides first. Every command takes an account by name and
/// checks the name before anything else, so an entry named something
/// `validate_name` rejects is untouchable whatever it is: `run`, `remove`
/// and `login` all refuse it, symlink or not. Only among names a command
/// would accept does the kind of entry matter.
#[derive(Debug, Default, PartialEq)]
pub struct AccountsDir {
    /// Directories whose name a command here could have created.
    pub accounts: Vec<String>,
    /// Entries no command can act on: a name `validate_name` rejects, or
    /// an acceptable name on something that is not a directory — a plain
    /// file, a symlink to one, a dangling symlink. `run` and `remove` both
    /// stop at `is_dir`, so neither can reach or clear any of them.
    pub unnamed: Vec<String>,
    /// Symlinks to a directory, under a name a command would accept: `run`
    /// and `remove` do reach these, because `is_dir` follows a symlink,
    /// while `list` skips them and `gui::account_dir` refuses storage
    /// behind one outright. Half an account, in other words.
    pub linked: Vec<String>,
}

// Required, not gratuitous: since `config` became a library module, `new()`
// is reachable as library API, so `clippy::new_without_default` fires and
// `-D warnings` fails the build without this impl. Note it inherits `new()`'s
// `expect("Cannot determine home directory")`: unlike most `Default` impls it
// can panic. That is not new behaviour, since every caller of `new()` already
// panics there.
impl Default for AppConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl AppConfig {
    pub fn new() -> Self {
        let home = dirs::home_dir().expect("Cannot determine home directory");
        Self {
            base_dir: home.join(".claude-switch"),
        }
    }

    pub fn accounts_dir(&self) -> PathBuf {
        self.base_dir.join("accounts")
    }

    pub fn config_path(&self) -> PathBuf {
        self.base_dir.join("config")
    }

    pub fn links_path(&self) -> PathBuf {
        self.base_dir.join("links")
    }

    pub fn init(&self) -> io::Result<()> {
        fs::create_dir_all(self.accounts_dir())?;
        if !self.config_path().exists() {
            fs::write(self.config_path(), "default=\n")?;
        }
        if !self.links_path().exists() {
            fs::write(self.links_path(), "")?;
        }
        // Migration: repos → links
        let old_repos = self.base_dir.join("repos");
        if old_repos.exists()
            && fs::read_to_string(self.links_path())
                .map(|s| s.is_empty())
                .unwrap_or(true)
        {
            fs::rename(&old_repos, self.links_path())?;
        }
        Ok(())
    }

    pub fn account_path(&self, name: &str) -> PathBuf {
        self.accounts_dir().join(name)
    }

    pub fn account_exists(&self, name: &str) -> bool {
        self.account_path(name).is_dir()
    }

    /// Every managed account, by name.
    pub fn list_accounts(&self) -> io::Result<Vec<String>> {
        Ok(self.read_accounts_dir()?.accounts)
    }

    /// What is under `accounts/`, split into the accounts and everything
    /// else.
    ///
    /// No command here can create an entry whose name `validate_name`
    /// rejects — `add`, `login`, `import` and `clone-settings` all refuse one
    /// before touching the filesystem. Enumerating them anyway turned a
    /// stray `accounts/work.lock` into a row of `list`, a line of `usage`, a
    /// completion candidate and a `doctor` finding that advised
    /// `claude-acc login work.lock`, which rejects its own argument — and
    /// into an account the `ide` pass then wrote a symlink into.
    ///
    /// The rest is reported rather than dropped, so a filtered-out entry
    /// stays discoverable instead of becoming invisible — see `AccountsDir`
    /// for why the two reported lists are separate.
    ///
    /// A symlink is in neither account list: `file_type()` does not follow
    /// one, which is why `list_accounts` never showed one.
    ///
    /// Dotfiles are skipped entirely, not reported. `.DS_Store` appears the
    /// moment anyone opens the directory in Finder, and a hint naming it on
    /// every run — about a file that comes straight back — is worse than
    /// silence. It also keeps this in step with `claude-switch.sh`, whose
    /// globs do not match dotfiles without `GLOB_DOTS`.
    pub fn read_accounts_dir(&self) -> io::Result<AccountsDir> {
        let dir = self.accounts_dir();
        let mut out = AccountsDir::default();
        if !dir.exists() {
            return Ok(out);
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            // Lossy, not skipped: a name that is not UTF-8 is exactly the
            // sort of entry that should not go unmentioned.
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            // In the order a command checks them. The name first: one that
            // refuses the name never looks at the entry at all, so what the
            // entry is cannot change the answer.
            if !validate_name(&name) {
                out.unnamed.push(name);
                continue;
            }
            // Then `is_dir`, the next thing every command does — and it
            // follows a symlink, so this is about the target, not the link.
            if !entry.path().is_dir() {
                out.unnamed.push(name);
            } else if entry.file_type()?.is_symlink() {
                out.linked.push(name);
            } else {
                out.accounts.push(name);
            }
        }
        out.linked.sort();
        out.unnamed.sort();
        out.accounts.sort();
        Ok(out)
    }

    // --- config file ---

    /// The `key=value` lines of the config file, in file order. Unparseable
    /// lines are dropped rather than preserved — the file is ours, and a
    /// stray line is more likely damage than something worth keeping.
    fn read_settings(&self) -> Vec<(String, String)> {
        let Ok(content) = fs::read_to_string(self.config_path()) else {
            return Vec::new();
        };
        content
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .filter(|(k, _)| !k.is_empty())
            .collect()
    }

    fn write_settings(&self, settings: &[(String, String)]) -> io::Result<()> {
        let content: String = settings
            .iter()
            .map(|(k, v)| format!("{}={}\n", k, v))
            .collect();
        replace_file(&self.config_path(), &content)
    }

    /// Run one read-modify-write of `config` or `links` under an exclusive
    /// lock on `.config.lock`, so two processes saving at the same moment
    /// cannot each drop the other's change. Advisory:
    /// `claude-switch.sh` takes the same file with `zsystem flock`, whose
    /// fcntl lock excludes this one on macOS.
    ///
    /// This blocks with no timeout, deliberately and unlike the shell side.
    /// `claude-switch.sh` waits five seconds and then edits unlocked, so a
    /// stuck holder cannot wedge someone's interactive shell. Here the caller
    /// is a one-shot command, so waiting is the safer failure: proceeding
    /// unlocked is how a binding gets lost, which is the bug this exists to
    /// prevent. A holder keeps the lock only for one small file rewrite, and
    /// the OS releases it when that process exits however it exits.
    fn locked<T>(&self, edit: impl FnOnce() -> io::Result<T>) -> io::Result<T> {
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.base_dir.join(".config.lock"))?;
        lock.lock()?;
        edit()
    }

    /// The value of `key`, or `None` when it is absent or empty. Empty is
    /// treated as absent so `default=` keeps meaning "no default set".
    pub fn get_setting(&self, key: &str) -> Option<String> {
        self.read_settings()
            .into_iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .filter(|v| !v.is_empty())
    }

    /// Set `key`, leaving every other setting in the file untouched. New keys
    /// are appended; existing ones are updated in place.
    pub fn set_setting(&self, key: &str, value: &str) -> io::Result<()> {
        self.locked(|| {
            let mut settings = self.read_settings();
            match settings.iter_mut().find(|(k, _)| k == key) {
                Some(entry) => entry.1 = value.to_string(),
                None => settings.push((key.to_string(), value.to_string())),
            }
            self.write_settings(&settings)
        })
    }

    pub fn get_default(&self) -> io::Result<Option<String>> {
        Ok(self.get_setting("default"))
    }

    pub fn set_default(&self, name: &str) -> io::Result<()> {
        self.set_setting("default", name)
    }

    pub fn clear_default(&self) -> io::Result<()> {
        self.set_setting("default", "")
    }

    // --- links file ---

    /// Every binding, as `directory -> accounts`.
    ///
    /// A line is `dir=account`, or `dir=account,account,…` for a directory
    /// bound to several. The comma is safe as the separator because
    /// `validate_name` admits only `[A-Za-z0-9_-]`, so no account name can
    /// contain one — and a name that somehow does is dropped here rather
    /// than silently becoming two.
    ///
    /// Order is the order they were bound in, and it is meaningful: it
    /// decides ties when two accounts have the same amount of quota left
    /// (`resolve::resolve_account`). Duplicates are collapsed, since a
    /// directory bound twice to one account is a typo, not a weighting.
    pub fn all_links(&self) -> io::Result<Vec<(String, Vec<String>)>> {
        let content = fs::read_to_string(self.links_path())?;
        let mut links = Vec::new();
        for line in content.lines() {
            if let Some((dir, accounts)) = line.split_once('=') {
                let dir = dir.trim();
                if dir.is_empty() {
                    continue;
                }
                let mut names: Vec<String> = Vec::new();
                for name in accounts.split(',') {
                    let name = name.trim();
                    if name.is_empty() || !(name == "default" || validate_name(name)) {
                        continue;
                    }
                    if !names.iter().any(|n| n == name) {
                        names.push(name.to_string());
                    }
                }
                if !names.is_empty() {
                    links.push((dir.to_string(), names));
                }
            }
        }
        Ok(links)
    }

    /// Every account bound to `dir`, in binding order. Empty when the
    /// directory has no binding of its own — callers that walk ancestors
    /// cannot tell those apart from a dir bound to nothing, and there is no
    /// such thing: an empty list is never written.
    pub fn get_link_accounts(&self, dir: &str) -> io::Result<Vec<String>> {
        Ok(self
            .all_links()?
            .into_iter()
            .find(|(d, _)| d == dir)
            .map(|(_, accounts)| accounts)
            .unwrap_or_default())
    }

    /// The first account bound to `dir`, for callers that want one name and
    /// not a choice — `status`, `whoami`, the manager's listing. Which
    /// account a *launch* uses is `resolve::resolve_account`, and with
    /// several bound they are not the same answer.
    pub fn get_link(&self, dir: &str) -> io::Result<Option<String>> {
        Ok(self.get_link_accounts(dir)?.into_iter().next())
    }

    /// Bind `dir` to exactly `account`, replacing whatever was there.
    pub fn set_link(&self, dir: &str, account: &str) -> io::Result<()> {
        self.set_link_accounts(dir, std::slice::from_ref(&account.to_string()))
    }

    /// Bind `dir` to `accounts`, in that order. An empty list removes the
    /// binding, so the file never holds a directory bound to nothing.
    pub fn set_link_accounts(&self, dir: &str, accounts: &[String]) -> io::Result<()> {
        self.locked(|| {
            let mut links = self.all_links()?;
            links.retain(|(d, _)| d != dir);
            if !accounts.is_empty() {
                links.push((dir.to_string(), accounts.to_vec()));
            }
            self.write_links(&links)
        })
    }

    /// Add `account` to `dir`'s binding, keeping the ones already there.
    /// `Ok(false)` means it was bound already. The whole read-modify-write
    /// is under the lock, so two shells adding at once cannot drop one of
    /// the additions.
    pub fn add_link_account(&self, dir: &str, account: &str) -> io::Result<bool> {
        self.locked(|| {
            let mut links = self.all_links()?;
            if let Some((_, accounts)) = links.iter_mut().find(|(d, _)| d == dir) {
                if accounts.iter().any(|n| n == account) {
                    return Ok(false);
                }
                accounts.push(account.to_string());
            } else {
                links.push((dir.to_string(), vec![account.to_string()]));
            }
            self.write_links(&links)?;
            Ok(true)
        })
    }

    pub fn remove_link(&self, dir: &str) -> io::Result<bool> {
        self.locked(|| {
            let mut links = self.all_links()?;
            let before = links.len();
            links.retain(|(d, _)| d != dir);
            if links.len() == before {
                return Ok(false);
            }
            self.write_links(&links)?;
            Ok(true)
        })
    }

    /// Forget `account` everywhere — `remove` calls this. With several
    /// accounts bound to a directory only that one goes: dropping the whole
    /// line would unbind directories from accounts that still exist.
    pub fn remove_links_for_account(&self, account: &str) -> io::Result<()> {
        self.locked(|| {
            let mut links = self.all_links()?;
            for (_, accounts) in links.iter_mut() {
                accounts.retain(|a| a != account);
            }
            links.retain(|(_, accounts)| !accounts.is_empty());
            self.write_links(&links)
        })
    }

    fn write_links(&self, links: &[(String, Vec<String>)]) -> io::Result<()> {
        let content: String = links
            .iter()
            .map(|(d, accounts)| format!("{}={}", d, accounts.join(",")))
            .collect::<Vec<_>>()
            .join("\n");
        let content = if content.is_empty() {
            String::new()
        } else {
            content + "\n"
        };
        replace_file(&self.links_path(), &content)
    }
}

/// Sibling temp + rename, as `identity::write_lock_at` does. A plain write
/// truncates first, so a reader — or a crash — mid-write sees an empty file,
/// and for `links` that is every binding gone. Callers hold `locked`, so the
/// fixed temp name cannot collide.
/// Where `replace_file` stages its write for `path`.
///
/// `pid` is passed in rather than read here so the naming rule is assertable
/// without spawning a process.
fn tmp_path(path: &Path, pid: u32) -> PathBuf {
    path.with_extension(format!("tmp.{}", pid))
}

fn replace_file(path: &Path, content: &str) -> io::Result<()> {
    // The temporary name carries the process id, so two writers cannot share
    // it. Under the lock they are already serialised — but `locked` is
    // advisory and `claude-switch.sh` deliberately falls back to an unlocked
    // edit when `zsh/system` is missing or the lock does not come free, which
    // is exactly the state where a single fixed `config.tmp` would let two
    // processes interleave their bytes and then rename the result into place.
    let tmp = tmp_path(path, std::process::id());
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_name_accepts_alphanumeric() {
        assert!(validate_name("work"));
        assert!(validate_name("personal-2"));
        assert!(validate_name("a_b"));
        assert!(validate_name("WORK"));
        assert!(validate_name("123"));
        assert!(validate_name("a"));
    }

    #[test]
    fn validate_name_rejects_empty() {
        assert!(!validate_name(""));
    }

    #[test]
    fn validate_name_rejects_path_separators_and_traversal() {
        assert!(!validate_name("a/b"));
        assert!(!validate_name("../etc"));
        assert!(!validate_name(".."));
        assert!(!validate_name("."));
    }

    #[test]
    fn validate_name_rejects_whitespace() {
        assert!(!validate_name("a b"));
        assert!(!validate_name("a\tb"));
        assert!(!validate_name(" leading"));
    }

    #[test]
    fn validate_name_rejects_regex_metachars() {
        assert!(!validate_name("a.b"));
        assert!(!validate_name("a[b"));
        assert!(!validate_name("a+b"));
        assert!(!validate_name("a*b"));
    }

    #[test]
    fn validate_name_rejects_links_format_break() {
        // `=` would corrupt the path=name links file format.
        assert!(!validate_name("a=b"));
    }

    #[test]
    fn validate_name_rejects_unicode() {
        assert!(!validate_name("работа"));
        assert!(!validate_name("café"));
    }

    fn temp_config(tag: &str) -> AppConfig {
        let base = std::env::temp_dir().join(format!("cc-config-{}-{}", tag, std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let config = AppConfig { base_dir: base };
        config.init().unwrap();
        config
    }

    #[test]
    #[cfg(unix)]
    fn a_symlink_is_reported_apart_from_a_name_no_command_accepts() {
        // The two need different words: `remove` and `run` follow a symlink
        // (`is_dir` does), so "nothing of ours can clear it up" is false for
        // one and true for the other, and "delete it yourself" pointed at
        // `rm` on a link into live data.
        let c = temp_config("list-symlink");
        let dir = c.accounts_dir();
        fs::create_dir_all(dir.join("plain")).unwrap();
        fs::create_dir_all(dir.join("work.lock")).unwrap();
        let outside = c.base_dir.join("elsewhere");
        fs::create_dir_all(&outside).unwrap();
        std::os::unix::fs::symlink(&outside, dir.join("linked")).unwrap();
        // A symlink named something no command accepts belongs with the
        // untouchable ones, not with the symlinks: `run` and `remove` stop
        // at the name and never reach it, so "they follow them" would be
        // false and "make it a real directory" would not help — a directory
        // of that name is not an account either.
        std::os::unix::fs::symlink(&outside, dir.join("linked.2")).unwrap();
        // And a symlink that does not lead to a directory goes with them
        // too: `run` and `remove` stop at `is_dir`, which follows the link,
        // so they cannot reach a link to a file or a dangling one either —
        // exactly like the plain file beside them.
        fs::write(c.base_dir.join("target.txt"), "x").unwrap();
        std::os::unix::fs::symlink(c.base_dir.join("target.txt"), dir.join("tofile")).unwrap();
        std::os::unix::fs::symlink(c.base_dir.join("gone"), dir.join("dangling")).unwrap();
        fs::write(dir.join("personal"), "a file with a name add would take").unwrap();

        let read = c.read_accounts_dir().unwrap();
        assert_eq!(read.accounts, vec!["plain"]);
        assert_eq!(
            read.unnamed,
            vec!["dangling", "linked.2", "personal", "tofile", "work.lock"]
        );
        // Only the one that leads to a directory: that is the entry both
        // commands actually reach.
        assert_eq!(read.linked, vec!["linked"]);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn a_dotfile_is_not_reported_at_all() {
        // `.DS_Store` arrives whenever anyone opens the directory in Finder.
        // A line naming it on every run, about a file that comes straight
        // back, is worse than silence — and `claude-switch.sh`'s globs skip
        // dotfiles anyway, so reporting them here would split the two.
        let c = temp_config("list-dotfiles");
        let dir = c.accounts_dir();
        fs::create_dir_all(dir.join("work")).unwrap();
        fs::write(dir.join(".DS_Store"), "finder").unwrap();
        fs::create_dir_all(dir.join(".hidden")).unwrap();

        let read = c.read_accounts_dir().unwrap();
        assert_eq!(read.accounts, vec!["work"]);
        assert_eq!(read.unnamed, Vec::<String>::new());
        assert_eq!(read.linked, Vec::<String>::new());
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn a_directory_no_command_could_have_created_is_not_an_account() {
        // Regression: `accounts/work.lock` — a directory left beside an
        // account by something else — was listed as an account, and `doctor`
        // told the user to run `claude-acc login work.lock`, which `login`
        // rejects. Every name here is checked against `validate_name`'s own
        // rules by hand, not by calling it.
        let c = temp_config("list-accounts");
        let dir = c.accounts_dir();
        // No two names here differ only by case: macOS and Windows would
        // fold them onto one directory and the fixture would not be what it
        // reads as.
        for name in ["work", "work-2", "a_b", "work.lock", "work lock", ".hidden"] {
            fs::create_dir_all(dir.join(name)).unwrap();
        }
        fs::write(dir.join("notes.txt"), "not a directory").unwrap();

        assert_eq!(c.list_accounts().unwrap(), vec!["a_b", "work", "work-2"]);
        // What is left over is reported, except the dotfile: see
        // `a_dotfile_is_not_reported_at_all`.
        assert_eq!(
            c.read_accounts_dir().unwrap().unnamed,
            vec!["notes.txt", "work lock", "work.lock"]
        );
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn setting_round_trips() {
        let c = temp_config("round-trip");
        assert_eq!(c.get_setting("resume_hook"), None);
        c.set_setting("resume_hook", "off").unwrap();
        assert_eq!(c.get_setting("resume_hook").as_deref(), Some("off"));
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn setting_an_empty_value_reads_back_as_absent() {
        // `default=` is how "no default account" is stored, so an empty
        // value has to be indistinguishable from a missing key.
        let c = temp_config("empty");
        c.set_setting("default", "").unwrap();
        assert_eq!(c.get_setting("default"), None);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn setting_one_key_leaves_the_others_alone() {
        // Regression: set_default used to rewrite the whole file, which would
        // silently drop every other setting.
        let c = temp_config("preserve");
        c.set_setting("resume_hook", "off").unwrap();
        c.set_default("work").unwrap();
        assert_eq!(c.get_setting("resume_hook").as_deref(), Some("off"));
        assert_eq!(c.get_default().unwrap().as_deref(), Some("work"));

        c.clear_default().unwrap();
        assert_eq!(c.get_setting("resume_hook").as_deref(), Some("off"));
        assert_eq!(c.get_default().unwrap(), None);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn updating_a_key_does_not_append_a_duplicate() {
        let c = temp_config("no-dup");
        c.set_setting("resume_hook", "off").unwrap();
        c.set_setting("resume_hook", "on").unwrap();
        let raw = fs::read_to_string(c.config_path()).unwrap();
        assert_eq!(raw.matches("resume_hook=").count(), 1, "{}", raw);
        assert_eq!(c.get_setting("resume_hook").as_deref(), Some("on"));
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn a_directory_can_name_several_accounts() {
        let c = temp_config("multi");
        fs::write(
            c.links_path(),
            "/p/one=work\n/p/two=work,work-2,\t  personal  \n",
        )
        .unwrap();
        assert_eq!(
            c.all_links().unwrap(),
            vec![
                ("/p/one".to_string(), vec!["work".to_string()]),
                (
                    "/p/two".to_string(),
                    vec![
                        "work".to_string(),
                        "work-2".to_string(),
                        "personal".to_string()
                    ]
                ),
            ]
        );
        // The single-name accessor keeps meaning one name: the first.
        assert_eq!(c.get_link("/p/two").unwrap(), Some("work".to_string()));
        assert_eq!(
            c.get_link_accounts("/p/two").unwrap(),
            vec![
                "work".to_string(),
                "work-2".to_string(),
                "personal".to_string()
            ]
        );
        assert!(c.get_link_accounts("/p/nothing").unwrap().is_empty());
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn a_name_no_command_accepts_is_dropped_rather_than_split() {
        // Written by hand, or by an older build with a name in it that this
        // one rejects. `a b` is not a name here, and neither is the empty
        // string a stray comma leaves behind — taking either as an account
        // would send a launch to a directory that cannot exist.
        let c = temp_config("multi-bad");
        fs::write(c.links_path(), "/p=work,,a b,work-2,\n").unwrap();
        assert_eq!(
            c.get_link_accounts("/p").unwrap(),
            vec!["work".to_string(), "work-2".to_string()]
        );
        // And a line whose every name is unusable is no binding at all,
        // rather than a directory bound to nothing.
        fs::write(c.links_path(), "/p=a b\n").unwrap();
        assert!(c.all_links().unwrap().is_empty());
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn the_same_account_twice_is_one_account() {
        // A directory bound twice to one account is a typo, not a weighting.
        let c = temp_config("multi-dupe");
        fs::write(c.links_path(), "/p=work,work\n").unwrap();
        assert_eq!(c.get_link_accounts("/p").unwrap(), vec!["work".to_string()]);
        assert!(!c.add_link_account("/p", "work").unwrap());
        assert_eq!(c.get_link_accounts("/p").unwrap(), vec!["work".to_string()]);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn adding_keeps_the_accounts_already_bound_and_their_order() {
        // Order is not cosmetic: it decides ties in resolve::pick.
        let c = temp_config("multi-add");
        assert!(c.add_link_account("/p", "work").unwrap());
        assert!(c.add_link_account("/p", "work-2").unwrap());
        assert_eq!(
            c.get_link_accounts("/p").unwrap(),
            vec!["work".to_string(), "work-2".to_string()]
        );
        assert_eq!(
            fs::read_to_string(c.links_path()).unwrap(),
            "/p=work,work-2\n"
        );
        // Binding without --add is still a replacement.
        c.set_link("/p", "personal").unwrap();
        assert_eq!(
            c.get_link_accounts("/p").unwrap(),
            vec!["personal".to_string()]
        );
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn removing_an_account_leaves_the_others_bound() {
        // The old `retain(|(_, a)| a != account)` compared the whole value,
        // so once a line could hold several names it matched none of them:
        // a removed account stayed bound and a launch there resolved to a
        // directory that no longer exists.
        let c = temp_config("multi-remove");
        c.set_link_accounts(
            "/p",
            &[
                "work".to_string(),
                "work-2".to_string(),
                "personal".to_string(),
            ],
        )
        .unwrap();
        c.set_link("/q", "work").unwrap();
        c.remove_links_for_account("work-2").unwrap();
        assert_eq!(
            c.get_link_accounts("/p").unwrap(),
            vec!["work".to_string(), "personal".to_string()]
        );
        // A directory left with nothing loses its line instead of becoming
        // a binding to no account at all.
        c.remove_links_for_account("work").unwrap();
        assert!(c.get_link_accounts("/q").unwrap().is_empty());
        assert_eq!(
            c.all_links().unwrap(),
            vec![("/p".to_string(), vec!["personal".to_string()])]
        );
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn concurrent_adders_do_not_drop_each_others_accounts() {
        // `add_link_account` is a read-modify-write of one line, which is
        // exactly the shape that lost a binding before set_link was locked.
        let c = temp_config("multi-concurrent");
        let base = c.base_dir.clone();
        std::thread::scope(|s| {
            for t in 0..8 {
                let base = base.clone();
                s.spawn(move || {
                    let c = AppConfig { base_dir: base };
                    c.add_link_account("/p", &format!("acc-{t}")).unwrap();
                });
            }
        });
        assert_eq!(c.get_link_accounts("/p").unwrap().len(), 8);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn concurrent_writers_do_not_lose_each_others_links() {
        // Regression: set_link was an unlocked read-modify-write, so two
        // processes saving at once each wrote back the file they had read
        // and one binding silently vanished. Separate `AppConfig`s open
        // separate lock handles, exactly like two processes.
        let c = temp_config("concurrent");
        let base = c.base_dir.clone();
        std::thread::scope(|s| {
            for t in 0..8 {
                let base = base.clone();
                s.spawn(move || {
                    let c = AppConfig { base_dir: base };
                    for i in 0..25 {
                        c.set_link(&format!("/p/{t}/{i}"), "work").unwrap();
                    }
                });
            }
        });
        assert_eq!(c.all_links().unwrap().len(), 200);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    #[test]
    fn a_write_leaves_no_temp_file_behind() {
        let c = temp_config("no-tmp");
        c.set_link("/p", "work").unwrap();
        c.set_default("work").unwrap();
        let mut names: Vec<_> = fs::read_dir(&c.base_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, [".config.lock", "accounts", "config", "links"]);
        let _ = fs::remove_dir_all(&c.base_dir);
    }

    // Follow-up to #160: the staging name was a fixed `config.tmp`, shared by
    // every process. Under the lock that is harmless, but `locked` is
    // advisory and `claude-switch.sh` falls back to an unlocked edit when
    // `zsh/system` is missing or the lock does not come free within five
    // seconds — and in that state two writers would interleave their bytes
    // into one temporary and rename the result into place.
    #[test]
    fn the_staging_name_is_specific_to_one_process() {
        let p = Path::new("/base/links");
        assert_ne!(
            tmp_path(p, 101),
            tmp_path(p, 102),
            "two processes must not stage through the same file"
        );
        assert_eq!(tmp_path(p, 101), Path::new("/base/links.tmp.101"));
    }

    // It must still sit beside the target: `rename` is only atomic within one
    // filesystem, and staging in the system temp directory would cross one.
    #[test]
    fn the_staging_file_is_a_sibling_of_its_target() {
        let p = Path::new("/base/links");
        assert_eq!(tmp_path(p, 7).parent(), p.parent());
    }

    // And it must not collide with a real file. Both names this tool writes
    // are extensionless, so appending rather than replacing is what keeps
    // `config` and `links` distinguishable once staged.
    #[test]
    fn the_staging_names_of_the_two_files_differ() {
        assert_ne!(
            tmp_path(Path::new("/base/config"), 7),
            tmp_path(Path::new("/base/links"), 7)
        );
    }

    #[test]
    fn is_reserved_name_matches_only_default() {
        assert!(is_reserved_name("default"));
        assert!(!is_reserved_name("work"));
        assert!(!is_reserved_name("Default"));
        assert!(!is_reserved_name(""));
    }
}
