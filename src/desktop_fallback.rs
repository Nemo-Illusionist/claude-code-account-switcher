// Fill an account's emptied Claude Code login from a Claude Desktop profile
// signed in to the same account.
//
// Claude Code wipes its own credentials when the server calls the refresh
// token dead: both tokens become "", `expiresAt` 0, and for "Refresh token
// expired" it adds `loginEnded: "time_limit"` (read out of Claude Code
// 2.1.321, the build Claude Desktop 5.1231.2 bundles). Desktop keeps its own
// login, so the same person is often still signed in there, and its access
// token works for the CLI as it is: the entry used carries `user:inference`
// and `user:sessions:claude_code`. Checked by running 2.1.317 and 2.1.321
// against a credentials file built this way.
//
// Only the access token is lent. The refresh token stays Desktop's: if both
// renewed one refresh token, one would likely end the other's login. The
// gap is `refreshToken: null`, which is what Claude Code itself writes for a
// token it was handed (`CLAUDE_CODE_OAUTH_TOKEN`). Not "": 2.1.321 reads an
// empty refresh token as a dead login.
//
// Windows only. There the profile key comes from DPAPI with no prompt; on
// macOS it sits behind a Keychain prompt, which cannot appear on every `cd`.

use crate::config::AppConfig;
use crate::desktop_auth::{self, TokenEntry};
use crate::{desktop, identity};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

pub const CREDENTIALS: &str = ".credentials.json";

/// Whether `creds` (the parsed `.credentials.json`, `None` when there is
/// none) leaves Claude Code with no login it can use or renew by itself.
/// Anything with a refresh token is Claude Code's to renew, and left alone.
pub fn needs_token(creds: Option<&Value>, now_ms: i64) -> bool {
    let Some(oauth) = creds.and_then(|c| c.get("claudeAiOauth")) else {
        return true;
    };
    let set = |name: &str| {
        oauth
            .get(name)
            .and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
    };
    if set("refreshToken") {
        return false;
    }
    let live = set("accessToken")
        && oauth
            .get("expiresAt")
            .and_then(Value::as_i64)
            .is_none_or(|exp| exp > now_ms);
    !live
}

/// The first `:`-field of a key names the account on macOS
/// (`<accountUuid>:<orgUuid>:…`); on Windows it is `acct` and the account
/// leads the second (`acct:<accountUuid>|<uuid>:<orgUuid>:…`).
fn names_account(key: &str, uuid: &str) -> bool {
    key.split(':')
        .take(2)
        .filter_map(|field| field.split('|').next())
        .any(|id| id.eq_ignore_ascii_case(uuid))
}

/// The scope list at the end of a key, after the audience URL.
fn scopes(key: &str) -> Vec<String> {
    key.split_once("://")
        .and_then(|(_, rest)| rest.split_once(':'))
        .map(|(_, list)| list.split_whitespace().map(String::from).collect())
        .unwrap_or_default()
}

/// The entry to lend account `uuid`: one naming that account, able to run
/// inference, and with an expiry still ahead. No expiry means no way to tell
/// Claude Code when to stop using it, so such an entry is passed over.
pub fn pick_for<'a>(
    entries: &'a [TokenEntry],
    uuid: &str,
    now_secs: i64,
) -> Option<&'a TokenEntry> {
    entries.iter().find(|e| {
        names_account(&e.key, uuid)
            && scopes(&e.key).iter().any(|s| s == "user:inference")
            && e.expires_at.is_some_and(|exp| exp > now_secs)
    })
}

/// `creds` with `entry` lent into it. Every other field is kept: the account
/// and organisation uuids stay what Claude Code wrote.
pub fn adopt(creds: Option<Value>, entry: &TokenEntry) -> Value {
    let mut creds = creds.filter(Value::is_object).unwrap_or_else(|| json!({}));
    let root = creds.as_object_mut().expect("filtered to an object");
    let oauth = root.entry("claudeAiOauth").or_insert_with(|| json!({}));
    if !oauth.is_object() {
        *oauth = json!({});
    }
    let o = oauth.as_object_mut().expect("just made an object");
    o.insert("accessToken".into(), json!(entry.token));
    o.insert("refreshToken".into(), Value::Null);
    o.insert(
        "expiresAt".into(),
        json!(entry.expires_at.map(|s| s * 1000)),
    );
    o.insert("scopes".into(), json!(scopes(&entry.key)));
    if let Some(plan) = &entry.subscription_type {
        o.insert("subscriptionType".into(), json!(plan));
    }
    if let Some(tier) = &entry.rate_limit_tier {
        o.insert("rateLimitTier".into(), json!(tier));
    }
    // Both describe the login that ended, not the one lent.
    o.remove("loginEnded");
    o.remove("refreshTokenExpiresAt");
    creds
}

/// Lend `acc_dir` a Desktop token if it needs one; `true` if it did. Quiet
/// by design, as it runs on every `cd`: whatever it cannot read leaves the
/// account exactly as it was.
pub fn fill(config: &AppConfig, acc_dir: &Path) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let path = acc_dir.join(CREDENTIALS);
    let creds = match fs::read_to_string(&path) {
        Ok(raw) => match serde_json::from_str::<Value>(&raw) {
            Ok(v) => Some(v),
            // Not ours to overwrite: a file Claude Code cannot read either.
            Err(_) => return false,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => return false,
    };
    let now = desktop_auth::now_secs();
    if !needs_token(creds.as_ref(), now * 1000) {
        return false;
    }
    let Some(id) = identity::local_identity(acc_dir) else {
        return false;
    };
    // Decrypting starts PowerShell, so only profiles whose plaintext uuid
    // already matches get that far.
    // shortcut: a matching profile whose own token has expired costs that
    // start on every `cd` until Desktop is opened again; cache the miss if it shows.
    let profiles = desktop::list_profiles(config)
        .unwrap_or_default()
        .into_iter()
        .map(|name| desktop::profile_path(config, &name))
        .chain(desktop::standard_profile())
        .filter(|p| {
            desktop_auth::last_known_account_uuid(p)
                .is_some_and(|u| u.eq_ignore_ascii_case(&id.uuid))
        });
    for profile in profiles {
        let Ok(entries) = desktop_auth::profile_entries(&profile) else {
            continue;
        };
        if let Some(entry) = pick_for(&entries, &id.uuid, now) {
            return write_atomically(&path, &adopt(creds, entry)).is_ok();
        }
    }
    false
}

/// Through a sibling temp file and a rename, so Claude Code never reads half.
fn write_atomically(path: &Path, value: &Value) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("json.claude-acc-{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec(value)?)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCOUNT: &str = "0dd3e66e-0000-4000-8000-000000000001";
    const NOW_SECS: i64 = 2_000_000_000;

    fn entry(key: &str, expires_at: Option<i64>) -> TokenEntry {
        TokenEntry {
            token: "sk-ant-oat01-desktop".into(),
            account_uuid: None,
            has_profile_scope: key.contains("user:profile"),
            expires_at,
            key: key.into(),
            subscription_type: Some("max".into()),
            rate_limit_tier: Some("default_claude_max_5x".into()),
        }
    }

    fn windows_key(account: &str, scopes: &str) -> String {
        format!(
            "acct:{account}|11111111-2222-4333-8444-555555555555:org-1:https://api.anthropic.com:{scopes}"
        )
    }

    // The file Claude Code 2.1.321 leaves after "Refresh token expired".
    fn wiped() -> Value {
        json!({"claudeAiOauth": {
            "accessToken": "", "refreshToken": "", "expiresAt": 0,
            "refreshTokenExpiresAt": 1, "scopes": ["user:inference"],
            "subscriptionType": "max", "accountUuid": ACCOUNT,
            "organizationUuid": "org-1", "loginEnded": "time_limit"
        }})
    }

    #[test]
    fn a_wiped_or_missing_login_needs_a_token() {
        assert!(needs_token(Some(&wiped()), 0));
        assert!(needs_token(None, 0));
        assert!(needs_token(Some(&json!({})), 0));
    }

    #[test]
    fn a_login_with_a_refresh_token_is_left_to_claude_code() {
        let expired = json!({"claudeAiOauth": {
            "accessToken": "a", "refreshToken": "r", "expiresAt": 1
        }});
        assert!(!needs_token(Some(&expired), 5));
    }

    #[test]
    fn a_lent_token_is_kept_until_it_expires() {
        let lent = json!({"claudeAiOauth": {
            "accessToken": "a", "refreshToken": null, "expiresAt": 10_000
        }});
        assert!(!needs_token(Some(&lent), 9_999));
        assert!(needs_token(Some(&lent), 10_000));
    }

    #[test]
    fn an_access_token_with_no_expiry_counts_as_live() {
        let handed = json!({"claudeAiOauth": {"accessToken": "a", "expiresAt": null}});
        assert!(!needs_token(Some(&handed), i64::MAX));
    }

    #[test]
    fn the_inference_entry_for_the_account_is_picked() {
        let entries = [
            entry(&windows_key(ACCOUNT, "user:profile"), Some(NOW_SECS + 60)),
            entry(
                &windows_key(ACCOUNT, "user:inference user:sessions:claude_code"),
                Some(NOW_SECS + 60),
            ),
        ];
        assert_eq!(
            pick_for(&entries, ACCOUNT, NOW_SECS).map(|e| e.key.as_str()),
            Some(entries[1].key.as_str())
        );
    }

    #[test]
    fn the_macos_key_layout_names_its_account_too() {
        let entries = [entry(
            &format!("{ACCOUNT}:org-1:https://api.anthropic.com:user:inference"),
            Some(NOW_SECS + 60),
        )];
        assert!(pick_for(&entries, &ACCOUNT.to_uppercase(), NOW_SECS).is_some());
    }

    #[test]
    fn nothing_is_lent_across_accounts_or_past_expiry() {
        let other = "99999999-0000-4000-8000-000000000002";
        let key = windows_key(other, "user:inference");
        assert!(pick_for(&[entry(&key, Some(NOW_SECS + 60))], ACCOUNT, NOW_SECS).is_none());
        // The second uuid in a Windows key is not the account.
        let second = "acct:aaaaaaaa-0000-4000-8000-000000000003|0dd3e66e-0000-4000-8000-000000000001:org-1:https://api.anthropic.com:user:inference";
        assert!(pick_for(&[entry(second, Some(NOW_SECS + 60))], ACCOUNT, NOW_SECS).is_none());
        let mine = windows_key(ACCOUNT, "user:inference");
        assert!(pick_for(&[entry(&mine, Some(NOW_SECS))], ACCOUNT, NOW_SECS).is_none());
        assert!(pick_for(&[entry(&mine, None)], ACCOUNT, NOW_SECS).is_none());
    }

    #[test]
    fn adopting_lends_the_access_token_and_keeps_the_rest() {
        let key = windows_key(ACCOUNT, "user:inference user:sessions:claude_code");
        let out = adopt(Some(wiped()), &entry(&key, Some(NOW_SECS + 60)));
        assert_eq!(
            out,
            json!({"claudeAiOauth": {
                "accessToken": "sk-ant-oat01-desktop",
                "refreshToken": null,
                "expiresAt": 2_000_000_060_000_i64,
                "scopes": ["user:inference", "user:sessions:claude_code"],
                "subscriptionType": "max",
                "rateLimitTier": "default_claude_max_5x",
                "accountUuid": ACCOUNT,
                "organizationUuid": "org-1"
            }})
        );
        // And what it wrote is a login Claude Code can use, not a dead one.
        assert!(!needs_token(Some(&out), (NOW_SECS + 59) * 1000));
    }

    #[test]
    fn adopting_into_nothing_builds_the_file() {
        let key = windows_key(ACCOUNT, "user:inference");
        for start in [
            None,
            Some(json!("not an object")),
            Some(json!({"claudeAiOauth": 5})),
        ] {
            let out = adopt(start, &entry(&key, Some(NOW_SECS + 60)));
            assert_eq!(out["claudeAiOauth"]["accessToken"], "sk-ant-oat01-desktop");
            assert_eq!(out["claudeAiOauth"]["refreshToken"], Value::Null);
            assert_eq!(out["claudeAiOauth"]["scopes"], json!(["user:inference"]));
        }
    }

    #[test]
    fn the_write_replaces_the_file_and_leaves_no_temp_behind() {
        let dir = std::env::temp_dir().join(format!("cc-desktop-fallback-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(CREDENTIALS);
        fs::write(&path, "old").unwrap();
        write_atomically(&path, &json!({"a": 1})).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), r#"{"a":1}"#);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}
