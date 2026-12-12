use crate::config::AppConfig;
use crate::i18n::{I18n, Msg};
use crate::resolve;

pub fn run(config: &AppConfig, i18n: &I18n) {
    let links = config.all_links().unwrap_or_default();
    if links.is_empty() {
        i18n.print(Msg::LinksEmpty);
        return;
    }

    i18n.print(Msg::LinksHeader);

    let cwd = std::env::current_dir().ok();
    let active_dir = cwd
        .as_deref()
        .and_then(|d| resolve::find_linked_dir(config, d));

    let home = dirs::home_dir();
    let mut sorted = links;
    sorted.sort_by(|a, b| a.0.cmp(&b.0));

    for (dir, accounts) in &sorted {
        let display = home
            .as_deref()
            .and_then(|h| h.to_str())
            .and_then(|h_str| dir.strip_prefix(h_str).map(|rest| format!("~{}", rest)))
            .unwrap_or_else(|| dir.clone());

        // With several bound, the list alone does not say which one a launch
        // would take — that depends on how much quota each has left right
        // now — so the chosen one is named.
        let mut line = format!("  {} → {}", display, accounts.join(", "));
        if accounts.len() > 1
            && let Some(chosen) = resolve::resolve_account(config, std::path::Path::new(dir))
        {
            line.push_str(&format!("  {}", i18n.msg(Msg::LinksChosen(chosen))));
        }
        if Some(dir) == active_dir.as_ref() {
            line.push_str(&format!("  {}", i18n.msg(Msg::LinksActive)));
        }
        println!("{}", line);
    }
}
