use crate::config::{AppConfig, validate_name};
use crate::i18n::{I18n, Msg};

pub fn run(config: &AppConfig, i18n: &I18n, name: &str, add: bool) {
    if name != "default" && !validate_name(name) {
        i18n.print(Msg::NameInvalid);
        std::process::exit(1);
    }
    if name != "default" && !config.account_exists(name) {
        i18n.print(Msg::LinkNotFound(name.to_string()));
        super::list::run(config, i18n);
        std::process::exit(1);
    }

    let dir = std::env::current_dir().expect("Cannot get current directory");
    let dir_str = dir.to_str().expect("Invalid directory path");
    let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or(dir_str);

    if add {
        let added = config
            .add_link_account(dir_str, name)
            .expect("Failed to update links");
        if !added {
            i18n.print(Msg::LinkAlreadyAdded(name.to_string()));
            return;
        }
    } else {
        config
            .set_link(dir_str, name)
            .expect("Failed to update links");
    }

    if add {
        // Not LinkDone: `dir → account` reads as "this is the account now",
        // which is what a plain `link` means and an `--add` does not.
        i18n.print(Msg::LinkAdded(dir_name.to_string(), name.to_string()));
    } else if name == "default" {
        i18n.print(Msg::LinkDoneDefault(dir_name.to_string()));
    } else {
        i18n.print(Msg::LinkDone(dir_name.to_string(), name.to_string()));
    }

    // A directory bound to several accounts behaves differently from one
    // bound to one, in a way nobody would guess from the command: the
    // history of a conversation lives in the account it was started under.
    // Said once, when the binding becomes a rotating one — and on every
    // further `--add`, since each changes which accounts are in play.
    let accounts = config.get_link_accounts(dir_str).unwrap_or_default();
    if accounts.len() > 1 {
        i18n.print(Msg::LinkRotationWarning(accounts.join(", ")));
    }
}
