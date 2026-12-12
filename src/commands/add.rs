use crate::config::{AppConfig, is_reserved_name, validate_name};
use crate::environment::strip_claude_auth_env;
use crate::i18n::{I18n, Msg};
use crate::ide;
use crate::identity;
use crate::seed;
use crate::windows_invocation::{InvocationError, claude_command};
use std::fs;
use std::path::Path;
use std::process::Command;

/// Builds the `claude auth login` invocation scoped to `acc_dir`. Also
/// strips ANTHROPIC_API_KEY / ANTHROPIC_AUTH_TOKEN / CLAUDE_CODE_OAUTH_TOKEN /
/// AWS_BEARER_TOKEN_BEDROCK — a leaked one of these can make the login skip
/// the OAuth flow entirely, or auth a different identity than acc_dir intends.
/// On Windows, spawned through the hardened invocation in
/// windows_invocation.rs — see its module doc for why.
fn build_login_command(acc_dir: &Path) -> Result<Command, InvocationError> {
    let args = ["auth".to_string(), "login".to_string()];
    let mut cmd = claude_command(&args)?;
    cmd.env("CLAUDE_CONFIG_DIR", acc_dir);
    strip_claude_auth_env(&mut cmd);
    Ok(cmd)
}

pub fn run(config: &AppConfig, i18n: &I18n, name: &str, seed_from_default: bool) {
    if is_reserved_name(name) {
        i18n.print(Msg::ReservedName(name.to_string()));
        std::process::exit(1);
    }

    if !validate_name(name) {
        i18n.print(Msg::NameInvalid);
        std::process::exit(1);
    }

    let acc_dir = config.account_path(name);
    if acc_dir.is_dir() {
        i18n.print(Msg::AddExists(name.to_string()));
        std::process::exit(1);
    }

    fs::create_dir_all(&acc_dir).expect("Failed to create account directory");
    ide::ensure_account_symlink(&acc_dir).ok();

    // Seed before printing AddCreated, so the copy report is logically
    // attached to "what the new account got". Errors here are non-fatal —
    // an empty account dir is still usable.
    if seed_from_default {
        match seed::copy_user_config(&acc_dir) {
            Ok(report) if report.is_empty() => {
                // Spelled the way `clone-settings` spells it, which is
                // `home_relative`'s output: no trailing slash.
                i18n.print(Msg::SeedNothingToCopy("~/.claude".to_string()));
            }
            Ok(report) => {
                for entry in &report.copied {
                    i18n.print(Msg::SeedCopied(entry.to_string()));
                }
            }
            Err(e) => eprintln!("seed: {}", e),
        }
    }

    i18n.print(Msg::AddCreated(name.to_string()));

    // `claude auth login` can write to the standard account's own Keychain
    // entries as a side effect, even though this login is scoped to
    // acc_dir's CLAUDE_CONFIG_DIR — snapshot/restore undoes that collateral.
    // See identity::snapshot_side_effect_keychain for why.
    let keychain_guard = identity::snapshot_side_effect_keychain();
    if keychain_guard.is_unreadable() {
        i18n.print(Msg::KeychainGuardUnreadable);
    }
    let code = super::spawn_claude(build_login_command(&acc_dir), i18n);
    if !identity::restore_side_effect_keychain(keychain_guard) {
        i18n.print(Msg::KeychainRestoreFailed);
    }

    // The account directory stays — it may already be seeded, and `login` is
    // the natural retry. What must not stay is the success banner: printing
    // "Done. Use:" over a login that never happened told a human the wrong
    // thing and told a script nothing at all, since the exit code was 0.
    if code != 0 {
        i18n.print(Msg::AddLoginFailed(name.to_string()));
        std::process::exit(code);
    }

    // Best-effort: hint if this login turned out to be the same identity as
    // an already-known account (a leftover from a prior doctor run's cache —
    // see identity::find_duplicate_account). Never blocks; just a heads-up.
    let known = super::known_account_cache_paths(config, name);
    if let Some(existing) = identity::find_duplicate_account(&acc_dir, &known) {
        i18n.print(Msg::DuplicateAccountWarning(name.to_string(), existing));
    }

    // Record which account this directory now belongs to, so a later
    // re-login as somebody else is reported rather than silently accepted.
    // Best-effort: the login is what mattered, and `claude-acc lock` can
    // always do this by hand.
    super::lock::write_after_login(config, name);

    println!();
    i18n.print(Msg::AddDone);
    i18n.print(Msg::AddHintDefault(name.to_string()));
    i18n.print(Msg::AddHintLink(name.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_command_sets_config_dir() {
        let dir = Path::new("/tmp/some-account");
        let cmd = build_login_command(dir).unwrap();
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
    fn login_command_strips_auth_env_vars() {
        let dir = Path::new("/tmp/some-account");
        let cmd = build_login_command(dir).unwrap();
        for var in crate::environment::CLAUDE_AUTH_ENV_VARS {
            let removed = cmd
                .get_envs()
                .find(|(k, _)| *k == std::ffi::OsStr::new(*var));
            assert_eq!(
                removed,
                Some((std::ffi::OsStr::new(*var), None)),
                "{var} not stripped"
            );
        }
    }

    #[test]
    fn login_command_uses_claude_auth_login_args() {
        let dir = Path::new("/tmp/some-account");
        let cmd = build_login_command(dir).unwrap();
        let args: Vec<_> = cmd.get_args().collect();
        // On Windows, claude_command wraps the real argv in a hardened
        // cmd.exe invocation (see windows_invocation.rs) — the raw "auth
        // login" args aren't visible as separate Command args any more.
        if cfg!(windows) {
            assert_eq!(
                args,
                vec![
                    "/d",
                    "/v:off",
                    "/s",
                    "/c",
                    "\"\"claude\" \"auth\" \"login\"\""
                ]
            );
        } else {
            assert_eq!(args, vec!["auth", "login"]);
        }
    }
}
