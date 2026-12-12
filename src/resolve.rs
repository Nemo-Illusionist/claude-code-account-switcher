use crate::config::AppConfig;
use crate::identity;
use std::path::Path;

/// How much of an account's 5-hour window is left, as far as anything can be
/// known without the network.
///
/// `Known(percent_used)` is Claude Code's own last reading for that account,
/// taken from `cachedUsageUtilization` in its `.claude.json` — a local JSON
/// read, no token, no Keychain, no request. `Unknown` means there is no
/// usable reading: the account has never had one, or the one on disk belongs
/// to a different identity than the account is signed in as, which
/// `identity::cached_usage` refuses rather than reports.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Remaining {
    Known(f64),
    Unknown,
}

/// Pick one account out of several bound to the same directory.
///
/// Least-used wins, with two rules that matter more than the arithmetic:
///
/// * **A window whose reset has passed counts as empty.** Cached figures go
///   stale in the direction that matters most — an account that hit its limit
///   is recorded at 100% and stays recorded that way long after the five
///   hours are up. `identity::window_has_reset` is what separates a figure
///   describing the window running now from one describing a window that is
///   over, and it is why no age limit is needed: a reading whose reset is
///   still ahead is current by construction.
/// * **No reading at all counts as empty, and loses every tie.** The
///   alternative — treating an unknown account as full — would mean a second
///   account never gets picked until its owner happens to open `/usage`
///   there, which looks exactly like the feature not working. Optimism costs
///   a session that starts on an account which turns out to be spent, and
///   that is visible and recoverable; pessimism costs the account being
///   ignored for ever, quietly.
///
/// Ties go to the earlier account in the list, which is binding order, so the
/// choice is stable: the same inputs give the same answer, and a directory
/// whose accounts are all idle keeps using the one bound first until
/// something is actually spent.
pub fn pick(candidates: &[(String, Remaining)]) -> Option<String> {
    candidates
        .iter()
        .enumerate()
        .min_by(|(i, (_, a)), (j, (_, b))| {
            let key = |r: &Remaining| match r {
                Remaining::Known(used) => (used.clamp(0.0, 100.0), 0u8),
                Remaining::Unknown => (0.0, 1u8),
            };
            let (ua, ra) = key(a);
            let (ub, rb) = key(b);
            ua.total_cmp(&ub).then(ra.cmp(&rb)).then(i.cmp(j))
        })
        .map(|(_, (name, _))| name.clone())
}

/// What is known about `name`'s 5-hour window right now.
fn remaining(config: &AppConfig, name: &str) -> Remaining {
    let dir = if name == "default" {
        match identity::standard_token_dir() {
            Some(dir) => dir,
            None => return Remaining::Unknown,
        }
    } else {
        config.account_path(name)
    };
    let Some((usage, _age)) = identity::cached_usage(&dir) else {
        return Remaining::Unknown;
    };
    let Some(window) = usage.five_hour else {
        return Remaining::Unknown;
    };
    if identity::window_has_reset(&window) {
        return Remaining::Known(0.0);
    }
    Remaining::Known(window.utilization)
}

/// The account a launch in a directory bound to `dir` exactly would use —
/// the chosen one, not the first bound. `status` and `whoami` answer with
/// this: naming the first would tell someone the directory uses an account
/// that a launch there is not going to pick.
pub fn account_for_linked_dir(config: &AppConfig, dir: &str) -> Option<String> {
    let accounts = config.get_link_accounts(dir).ok()?;
    if accounts.is_empty() {
        return None;
    }
    choose(config, &accounts)
}

/// The account a launch in `dir` should use.
fn choose(config: &AppConfig, accounts: &[String]) -> Option<String> {
    // The ordinary case is one account, and it must not read a single file.
    if accounts.len() < 2 {
        return accounts.first().cloned();
    }
    let candidates: Vec<(String, Remaining)> = accounts
        .iter()
        .map(|name| (name.clone(), remaining(config, name)))
        .collect();
    pick(&candidates).or_else(|| accounts.first().cloned())
}

/// Walk up from `dir` to root, checking links for each ancestor.
pub fn resolve_account(config: &AppConfig, dir: &Path) -> Option<String> {
    let mut current = dir.to_path_buf();
    loop {
        if let Some(dir_str) = current.to_str()
            && let Ok(accounts) = config.get_link_accounts(dir_str)
            && !accounts.is_empty()
            && let Some(chosen) = choose(config, &accounts)
        {
            return Some(chosen);
        }
        if !current.pop() {
            break;
        }
    }
    // Fallback to default
    config.get_default().ok().flatten()
}

/// Find the linked directory (for status display).
pub fn find_linked_dir(config: &AppConfig, dir: &Path) -> Option<String> {
    let mut current = dir.to_path_buf();
    loop {
        if let Some(dir_str) = current.to_str()
            && let Ok(accounts) = config.get_link_accounts(dir_str)
            && !accounts.is_empty()
        {
            return Some(dir_str.to_string());
        }
        if !current.pop() {
            break;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(name: &str, used: f64) -> (String, Remaining) {
        (name.to_string(), Remaining::Known(used))
    }
    fn unknown(name: &str) -> (String, Remaining) {
        (name.to_string(), Remaining::Unknown)
    }

    #[test]
    fn the_account_with_the_most_left_is_taken() {
        assert_eq!(
            pick(&[known("work", 80.0), known("work-2", 12.5)]),
            Some("work-2".to_string())
        );
        assert_eq!(
            pick(&[known("work", 12.5), known("work-2", 80.0)]),
            Some("work".to_string())
        );
    }

    #[test]
    fn an_account_nothing_is_known_about_is_treated_as_free() {
        // And so it beats one that is known to be half spent: the opposite
        // rule would leave a freshly added account unused until its owner
        // opened `/usage` there, which reads as the binding being ignored.
        assert_eq!(
            pick(&[known("work", 50.0), unknown("work-2")]),
            Some("work-2".to_string())
        );
    }

    #[test]
    fn a_known_idle_account_wins_against_an_unknown_one() {
        // Both count as empty, so this is the tie rule: a figure beats no
        // figure, whatever the order they are bound in.
        assert_eq!(
            pick(&[unknown("work"), known("work-2", 0.0)]),
            Some("work-2".to_string())
        );
        assert_eq!(
            pick(&[known("work", 0.0), unknown("work-2")]),
            Some("work".to_string())
        );
    }

    #[test]
    fn an_exact_tie_goes_to_the_one_bound_first() {
        // Stability is the point: the same inputs must give the same answer,
        // or every prompt would resolve somewhere else.
        assert_eq!(
            pick(&[known("work", 40.0), known("work-2", 40.0)]),
            Some("work".to_string())
        );
        assert_eq!(
            pick(&[known("work-2", 40.0), known("work", 40.0)]),
            Some("work-2".to_string())
        );
        assert_eq!(pick(&[unknown("a"), unknown("b")]), Some("a".to_string()));
    }

    #[test]
    fn a_figure_over_a_hundred_is_still_the_fullest() {
        // The API has returned over 100 before now; clamping keeps it from
        // sorting as something other than "spent".
        assert_eq!(
            pick(&[known("work", 140.0), known("work-2", 99.0)]),
            Some("work-2".to_string())
        );
    }

    #[test]
    fn nothing_bound_picks_nothing() {
        assert_eq!(pick(&[]), None);
    }

    #[test]
    fn one_account_is_itself() {
        assert_eq!(pick(&[known("work", 99.0)]), Some("work".to_string()));
    }
}
