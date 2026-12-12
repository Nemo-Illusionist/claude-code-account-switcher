#!/usr/bin/env zsh
# ============================================================
# Claude Code Account Switcher (macOS / zsh)
# ============================================================
# Bind Claude Code accounts to specific directories.
#
# Install: add to ~/.zshrc:
#   source /path/to/claude-switch.sh
#
# Language: auto-detected from LANG, override with CLAUDE_ACC_LANG=en|ru
#
# Usage:
#   claude-acc                     — help
#   claude-acc list                — list accounts
#   claude-acc add <name>          — add account (opens login)
#   claude-acc remove <name>       — remove account (to the Trash)
#   claude-acc default [name]      — show/set default account
#   claude-acc link <name>         — link account to current directory
#   claude-acc unlink              — unlink current directory
#   claude-acc status              — show active account
# ============================================================

CLAUDE_SWITCH_DIR="$HOME/.claude-switch"
CLAUDE_SWITCH_ACCOUNTS_DIR="$CLAUDE_SWITCH_DIR/accounts"
CLAUDE_SWITCH_CONFIG="$CLAUDE_SWITCH_DIR/config"
CLAUDE_SWITCH_LINKS="$CLAUDE_SWITCH_DIR/links"
CLAUDE_SWITCH_BIN="$CLAUDE_SWITCH_DIR/bin"
CLAUDE_SWITCH_DESKTOP_DIR="$CLAUDE_SWITCH_DIR/desktop"
CLAUDE_SWITCH_SCRIPT="${(%):-%x}"
CLAUDE_SWITCH_SCRIPT="${CLAUDE_SWITCH_SCRIPT:A}"

# =============================================================
# Localization / i18n
# =============================================================

_claude_acc_lang() {
    # Both expansions are defaulted: neither variable is ours, and under
    # `setopt nounset` an unset one is a fatal error rather than an empty
    # string. This function backs `_msg`, so without the defaults *every*
    # message the script prints fails for anyone with nounset in their
    # .zshrc — and $LANG really is absent in minimal non-interactive
    # environments (#137).
    if [[ -n "${CLAUDE_ACC_LANG:-}" ]]; then
        echo "${CLAUDE_ACC_LANG}"
    elif [[ "${LANG:-}" == ru_* ]]; then
        echo "ru"
    else
        echo "en"
    fi
}

typeset -gA _claude_msg_en _claude_msg_ru

_claude_msg_en=(
    help_title          "Claude Code Account Switcher"
    help_commands       "Commands:"
    help_list           "List accounts"
    help_add            "Add account"
    help_login          "Re-login to an account"
    help_remove         "Remove account (to the Trash; --purge deletes outright)"
    help_default        "Show/set default account"
    help_reset          "Reset default to ~/.claude/"
    help_link           "Link account to current directory (--add: rotate between several)"
    help_unlink         "Unlink current directory"
    help_links          "Show all directory links"
    help_status         "Current account and context"
    help_usage          "Show 5h / 7d usage for every account"
    help_update         "Update claude-switch.sh from GitHub"
    help_run            "Run claude under a specific account"
    help_doctor         "Audit each account OAuth identity (email, UUID)"
    help_whoami         "Print active account email (or name fallback)"
    help_chrome         "Show or set Claude in Chrome per account"
    help_clone_settings "Copy another account's config (or ~/.claude/) into an existing account"
    help_import         "Import an existing Claude config dir (no re-login)"
    help_help           "Help"
    list_empty          "No accounts. Add one: claude-acc add <name>"
    list_header         "Claude Code accounts:"
    list_default        "(default)"
    list_standard       "(standard)"
    add_usage           "Usage: claude-acc add <name>"
    add_example         "Example: claude-acc add personal"
    add_exists          "Account '%s' already exists."
    add_created         "Account '%s' created. Starting login..."
    add_done            "Done. Use:"
    add_hint_default    "  claude-acc default %s   — set as default"
    add_hint_link       "  claude-acc link %s      — link to current directory"
    login_usage         "Usage: claude-acc login <name>"
    login_not_found     "Account '%s' not found."
    login_start         "Logging in to '%s'..."
    login_done          "Done."
    link_already_added  "Already bound to '%s'; nothing to add."
    link_added          "%s + account '%s'"
    link_write_failed   "Could not write the links file."
    links_chosen        "(now: %s)"
    link_rotation_warning "This directory now rotates between %s: each launch takes whichever has the most of its 5-hour rate limit left.
  Worth knowing: sessions, settings and MCP servers belong to the account they were made under, so \`claude --continue\` and \`--resume\` see only the history of the account chosen this time. \`claude-acc sessions\` lists them across accounts, and \`claude-acc session copy <id> --to <account>\` brings one over."
    keychain_guard_unreadable "Warning: could not read the standard account's Keychain entries, so this command runs unprotected and may overwrite them. Unlock the Keychain (security unlock-keychain) to get the protection back; if the standard account stops resolving afterwards, run: claude-acc login default"
    keychain_restore_failed "Warning: could not restore the standard account's Keychain entries, so they may now hold this login's credentials. Run: claude-acc login default"
    remove_usage        "Usage: claude-acc remove [-f] [--purge] <name>"
    remove_not_found    "Account '%s' not found."
    remove_confirm      "Remove account '%s'? It goes to the Trash, so this is undoable. [y/N] "
    remove_purge_confirm "Remove account '%s' permanently? This cannot be undone. [y/N] "
    remove_cancelled    "Cancelled."
    remove_deleted      "Account '%s' deleted."
    remove_trashed      "Account '%s' moved to the Trash: %s\n  Nothing is gone yet — drag it back out to undo this."
    default_current     "Default: %s"
    default_standard    "Default: ~/.claude/"
    default_not_found   "Account '%s' not found. Available:"
    default_set         "Default account: %s"
    reset_done          "Reset to ~/.claude/"
    link_usage          "Usage: claude-acc link [--add] <name>"
    link_desc           "Links account to the current directory. --add keeps the accounts already bound, so the directory rotates between them."
    link_not_found      "Account '%s' not found. Available:"
    link_done           "%s → account '%s'"
    link_done_default   "%s → ~/.claude/ (default)"
    reserved_name       "'%s' is a reserved name."
    name_invalid        "Account name must contain only letters, digits, hyphens, and underscores."
    seed_copied         "  copied: %s"
    seed_nothing        "  nothing to copy from %s"
    lock_usage          "Usage: claude-acc lock <name> [--force]"
    lock_done           "Account '%s' pinned to %s.\n  A later login as anyone else will show up in \`claude-acc doctor\` as drift."
    lock_already        "Account '%s' is already pinned to %s."
    lock_would_replace  "Account '%s' is pinned to %s, but is signed in as %s.\n  That is drift — the thing the pin exists to report. If the new identity is the one you want here, re-pin deliberately: claude-acc lock %s --force"
    lock_no_identity    "Account '%s' has no signed-in identity to pin. Log in first: claude-acc login %s"
    lock_write_failed   "Could not write the pin: %s"
    doctor_lock_drift   "⚠ DRIFT: pinned to %s, signed in as %s"
    doctor_lock_unknown "pinned, but not signed in"
    lock_corrupt        "Account '%s' has a pin that cannot be read: %s\n  Not replacing it — a corrupted pin is how this protection gets switched off unnoticed. Inspect it, then re-pin on purpose: claude-acc lock %s --force"
    doctor_lock_corrupt "⚠ pin unreadable — the drift check is off for this account"
    doctor_drift_hint   "Drift means this directory is signed in as an account it was not pinned to — work done here would go to the wrong one. Put it back with \`claude-acc login <name>\`, or accept the new identity with \`claude-acc lock <name> --force\`."
    doctor_chrome_off   "Claude in Chrome is off in: %s. Claude Code keeps that switch per config dir, so the browser tools stay missing there until it is turned on: \`claude-acc chrome <account> --on\`, from a shell outside a Claude Code session."
    doctor_stray_entries "Not accounts, in %s: %s. Nothing here created those, and no command here can act on them — \`remove\` takes an account directory and nothing else — so clearing them up is yours to do."
    doctor_linked_entries "Symlinks, in %s: %s. \`run\` and \`remove\` follow one, while \`list\` skips it and the GUI refuses account storage behind a symlink outright — so make it a real directory if it is meant to be an account. Removing it should remove the link, not whatever it leads to."
    doctor_cred_shared  "CLAUDE_SECURESTORAGE_CONFIG_DIR is set to %s, so every account shares one stored credential instead of having its own. Whichever account signed in last is the one the Keychain holds, which is why accounts above may report the same identity. Unset it to get per-account credentials back."
    doctor_cred_legacy  "CLAUDE_SECURESTORAGE_CONFIG_DIR is set but empty, which makes Claude Code drop the per-directory suffix and store every account's credentials under the single legacy entry. Managed accounts are not allowed to read that entry, so they will report no token at all. Unset the variable entirely."
    help_lock           "Pin an account to its current identity"
    chrome_usage        "Usage: claude-acc chrome [<account>] [--on|--off]"
    chrome_state        "  %s  Claude in Chrome: %s"
    chrome_set          "  %s  Claude in Chrome: %s (restart any session in that account)"
    chrome_refused      "  %s  Claude Code refused: %s"
    chrome_claude_missing "chrome: could not run \`claude\` — the write goes through its own edit-chrome-settings, so Claude Code has to be on PATH (%s)"
    chrome_no_standard  "chrome: no standard ~/.claude/ account on this machine"
    clone_settings_usage "Usage: claude-acc clone-settings <name> [--from <account>]"
    clone_settings_same_account "clone-settings: --from %s is the account being seeded. Name the account to copy from."
    import_usage        "Usage: claude-acc import <name> <path> [--move]"
    import_source_not_dir "Source '%s' is not a directory."
    import_source_managed "That path is already inside ~/.claude-switch/accounts/."
    import_source_holds_accounts "That path holds ~/.claude-switch/accounts/, so it cannot be imported into it."
    import_move_standard "Not moving a directory that holds ~/.claude, the standard account. Import it without --move."
    import_failed       "Import failed: %s"
    import_done         "Imported '%s' → %s"
    import_rekeyed      "Moved the Keychain token to the new location."
    import_verified     "Verified identity: %s"
    run_usage           "Usage: claude-acc run <name> [args...]"
    run_not_found       "Account '%s' not found."
    doctor_header       "Auditing %d account(s):"
    doctor_no_token     "no token (run: claude-acc login %s)"
    doctor_offline      "token present, but API unreachable"
    doctor_all_ok       "All accounts healthy."
    doctor_partial      "%d of %d accounts healthy."
    doctor_shared_identity "↔ same identity as %s"
    doctor_missing_dep  "claude-acc doctor needs '%s' on PATH."
    unlink_none         "No link for the current directory."
    unlink_done         "Unlinked %s. Default account will be used."
    status_active       "Active account: %s %s"
    status_linked       "(linked to %s)"
    status_default      "(default)"
    status_standard     "Active account: ~/.claude/ (standard)"
    usage_header        "Claude Code usage:"
    usage_resets_in     "resets in %s"
    usage_available_now "available now"
    usage_from_cache   "API unreachable — showing Claude Code's own reading, taken %s"
    usage_window_has_reset "window has reset since — the saved figure is the old one"
    usage_missing_dep   "claude-acc usage needs '%s' on PATH."
    update_fetching     "Fetching latest claude-switch.sh..."
    update_download_failed "Download failed."
    update_script_unknown  "Can't locate the installed claude-switch.sh."
    update_done         "Updated %s. Re-source it: source %s"
    update_missing_dep  "claude-acc update needs '%s' on PATH."
    links_empty         "No links. Use: claude-acc link <name>"
    links_header        "Links:"
    links_active        "← active"
    help_desktop        "Manage Claude Desktop profiles"
    desktop_usage       "Usage: claude-acc desktop add|clone-config|clone-runtime|list|run|remove [<name>]"
    desktop_usage_rust  "claude-acc desktop usage needs the Rust CLI — decrypting a profile token needs PBKDF2-SHA1 + AES, which stock macOS openssl can't do."
    desktop_app_not_found "Claude.app not found in /Applications or ~/Applications. Set CLAUDE_ACC_DESKTOP_APP to its path."
    desktop_no_default  "'default' isn't a desktop profile — that's the app's own, which you open as usual."
    desktop_exists      "Desktop profile '%s' already exists."
    desktop_not_found   "Desktop profile '%s' not found. Create it: claude-acc desktop add %s"
    desktop_created     "Desktop profile '%s' created. Opening Claude on it..."
    desktop_signin_hint "It opens signed out — sign in there with the account for this profile."
    desktop_quit_first  "Quit Claude before signing in. Signing in finishes through a claude:// link, and the system hands that to whichever instance is registered for it — with another one open, the new profile never receives it. Currently open:"
    desktop_running_instance "  pid %s  —  %s"
    desktop_quit_first_hint "Quit them, sign in, and after that profiles open side by side as usual. To go ahead anyway: --force"
    desktop_signin_forced "Claude is already running; --force given, so the sign-in may not arrive."
    desktop_disk_note   "The profile is fully isolated, so the app would re-download its whole runtime into it — about 10.5 GB. To skip that, clone it instead (free, on APFS):"
    desktop_disk_hint   "  claude-acc desktop clone-runtime %s"
    desktop_runtime_no_source "%s has no downloaded runtime to clone."
    desktop_runtime_keep "This profile already has a downloaded runtime. Replace it with --force."
    desktop_runtime_would_copy "The profile is on a different filesystem from the source, so this would copy every byte instead of cloning it — the opposite of the point. Not done."
    desktop_runtime_cloned "Cloned %s runtime component(s) from %s."
    desktop_runtime_unverified "Whether the app accepts a pre-seeded runtime is untested — if this profile misbehaves, delete its vm_bundles/, claude-code/ and claude-code-vm/, and it will fetch its own."
    desktop_runtime_failed "Could not clone the runtime."
    desktop_hint_run    "Open it again later:  claude-acc desktop run %s"
    desktop_list_empty  "No desktop profiles. Add one: claude-acc desktop add <name>"
    desktop_list_header "Claude Desktop profiles:"
    desktop_signed_in   "(signed in)"
    desktop_signed_out  "(signed out)"
    desktop_standard    "(the app's own profile)"
    desktop_launching   "Opening Claude on profile '%s'..."
    desktop_launch_failed "Could not open Claude."
    desktop_remove_warn "This deletes the whole profile '%s' — its sign-in, its settings and its MCP servers. Quit that window first."
    desktop_remove_confirm "Delete profile '%s'? [y/N] "
    desktop_remove_cancelled "Cancelled."
    desktop_removed     "Desktop profile '%s' deleted."
    desktop_clone_no_source "%s has no claude_desktop_config.json to copy."
    desktop_clone_keep  "This profile already has a claude_desktop_config.json. Replace it with --force."
    desktop_clone_done  "MCP servers and preferences copied from %s."
    desktop_clone_auth_note "Server definitions only — any that sign in separately will ask for that again in the new profile."
    desktop_clone_failed "Could not copy the config."
)

_claude_msg_ru=(
    help_title          "Claude Code Account Switcher"
    help_commands       "Команды:"
    help_list           "Список аккаунтов"
    help_add            "Добавить аккаунт"
    help_login          "Перелогиниться в аккаунт"
    help_remove         "Удалить аккаунт (в Корзину; --purge — насовсем)"
    help_default        "Показать/задать дефолтный аккаунт"
    help_reset          "Сбросить дефолт на ~/.claude/"
    help_link           "Привязать аккаунт к текущей директории (--add: чередовать несколько)"
    help_unlink         "Убрать привязку с текущей директории"
    help_links          "Показать все привязки директорий"
    help_status         "Текущий аккаунт и контекст"
    help_usage          "Показать использование 5ч / 7д по всем аккаунтам"
    help_update         "Обновить claude-switch.sh с GitHub"
    help_run            "Запустить claude под конкретным аккаунтом"
    help_doctor         "Аудит OAuth-личности каждого аккаунта (email, UUID)"
    help_whoami         "Email активного аккаунта (или имя как fallback)"
    help_chrome         "Показать или задать Claude in Chrome по аккаунтам"
    help_clone_settings "Скопировать конфиг другого аккаунта (или ~/.claude/) в существующий"
    help_import         "Импортировать существующую config-папку (без релогина)"
    help_help           "Справка"
    list_empty          "Нет аккаунтов. Добавьте: claude-acc add <name>"
    list_header         "Аккаунты Claude Code:"
    list_default        "(по умолчанию)"
    list_standard       "(стандартный)"
    add_usage           "Использование: claude-acc add <name>"
    add_example         "Пример:        claude-acc add personal"
    add_exists          "Аккаунт '%s' уже существует."
    add_created         "Аккаунт '%s' создан. Запускаю логин..."
    add_done            "Готово. Используйте:"
    add_hint_default    "  claude-acc default %s   — сделать дефолтным"
    add_hint_link       "  claude-acc link %s      — привязать к текущей директории"
    login_usage         "Использование: claude-acc login <name>"
    login_not_found     "Аккаунт '%s' не найден."
    login_start         "Вхожу в '%s'..."
    login_done          "Готово."
    link_already_added  "Уже привязана к '%s' — добавлять нечего."
    link_added          "%s + аккаунт '%s'"
    link_write_failed   "Не удалось записать файл привязок."
    links_chosen        "(сейчас: %s)"
    link_rotation_warning "Эта директория теперь чередует %s: каждый запуск берёт тот аккаунт, у которого больше осталось от 5-часового лимита.
  Что стоит знать: сессии, настройки и MCP-серверы принадлежат тому аккаунту, под которым были созданы, поэтому \`claude --continue\` и \`--resume\` видят историю только выбранного в этот раз аккаунта. \`claude-acc sessions\` показывает их по всем аккаунтам, а \`claude-acc session copy <id> --to <аккаунт>\` переносит нужную."
    keychain_guard_unreadable "Внимание: не удалось прочитать записи Keychain стандартного аккаунта, поэтому эта команда выполняется без защиты и может их перезаписать. Разблокируйте Keychain (security unlock-keychain), чтобы защита вернулась; если после этого стандартный аккаунт перестанет определяться — запустите: claude-acc login default"
    keychain_restore_failed "Внимание: не удалось вернуть записи Keychain стандартного аккаунта — возможно, в них теперь лежат учётные данные этого логина. Запустите: claude-acc login default"
    remove_usage        "Использование: claude-acc remove [-f] [--purge] <name>"
    remove_not_found    "Аккаунт '%s' не найден."
    remove_confirm      "Удалить аккаунт '%s'? Он уйдёт в Корзину, это обратимо. [y/N] "
    remove_purge_confirm "Удалить аккаунт '%s' навсегда? Это необратимо. [y/N] "
    remove_cancelled    "Отменено."
    remove_deleted      "Аккаунт '%s' удалён."
    remove_trashed      "Аккаунт '%s' перемещён в Корзину: %s\n  Пока ничего не пропало — чтобы отменить, достаньте его обратно."
    default_current     "По умолчанию: %s"
    default_standard    "По умолчанию: ~/.claude/"
    default_not_found   "Аккаунт '%s' не найден. Доступные:"
    default_set         "Аккаунт по умолчанию: %s"
    reset_done          "Сброшено на ~/.claude/"
    link_usage          "Использование: claude-acc link [--add] <name>"
    link_desc           "Привязывает аккаунт к текущей директории. --add сохраняет уже привязанные, и тогда директория чередует их."
    link_not_found      "Аккаунт '%s' не найден. Доступные:"
    link_done           "%s → аккаунт '%s'"
    link_done_default   "%s → ~/.claude/ (default)"
    reserved_name       "'%s' — зарезервированное имя."
    name_invalid        "Имя аккаунта может содержать только буквы, цифры, дефисы и подчёркивания."
    seed_copied         "  скопировано: %s"
    seed_nothing        "  нечего копировать из %s"
    lock_usage          "Использование: claude-acc lock <name> [--force]"
    lock_done           "Аккаунт '%s' закреплён за %s.\n  Если позже войти под кем-то другим, \`claude-acc doctor\` покажет расхождение."
    lock_already        "Аккаунт '%s' уже закреплён за %s."
    lock_would_replace  "Аккаунт '%s' закреплён за %s, а вход выполнен под %s.\n  Это и есть расхождение, ради которого закрепление и делается. Если новая личность здесь и нужна — закрепите её осознанно: claude-acc lock %s --force"
    lock_no_identity    "У аккаунта '%s' нет личности, которую можно закрепить — вход не выполнен. Сначала: claude-acc login %s"
    lock_write_failed   "Не удалось записать закрепление: %s"
    doctor_lock_drift   "⚠ РАСХОЖДЕНИЕ: закреплён за %s, вход под %s"
    doctor_lock_unknown "закреплён, но вход не выполнен"
    lock_corrupt        "У аккаунта '%s' закрепление не читается: %s\n  Не заменяю — повреждённое закрепление это и есть способ незаметно отключить защиту. Посмотрите файл, потом закрепите осознанно: claude-acc lock %s --force"
    doctor_lock_corrupt "⚠ закрепление не читается — проверка расхождений для этого аккаунта не работает"
    doctor_drift_hint   "Расхождение значит, что каталог залогинен под аккаунтом, за которым он не закреплён, — работа отсюда уйдёт не туда. Вернуть: \`claude-acc login <name>\`. Принять новую личность: \`claude-acc lock <name> --force\`."
    doctor_chrome_off   "Claude in Chrome выключен в: %s. Claude Code хранит этот переключатель отдельно для каждой config-папки, поэтому браузерные инструменты там не появятся, пока его не включить: \`claude-acc chrome <аккаунт> --on\`, из оболочки вне сессии Claude Code."
    doctor_stray_entries "Это не аккаунты, лежит в %s: %s. Их здесь никто не создавал, и сделать с ними отсюда нельзя ничего — \`remove\` принимает только папку аккаунта, — так что убирать их вам."
    doctor_linked_entries "Это симлинки, лежат в %s: %s. \`run\` и \`remove\` по ним идут, а \`list\` их пропускает, GUI же отказывается от хранилища за симлинком наотрез — так что если это задумано как аккаунт, сделайте настоящий каталог. Удалять, если решите, нужно сам симлинк, а не то, куда он ведёт."
    doctor_cred_shared  "CLAUDE_SECURESTORAGE_CONFIG_DIR выставлена в %s, поэтому все аккаунты делят одну сохранённую запись вместо собственной. В Keychain лежат креды того аккаунта, под которым логинились последними — отсюда и одинаковые личности в строках выше. Снимите переменную, чтобы вернуть раздельные креды."
    doctor_cred_legacy  "CLAUDE_SECURESTORAGE_CONFIG_DIR выставлена, но пуста — из-за этого Claude Code отбрасывает суффикс по папке и держит креды всех аккаунтов в одной legacy-записи. Управляемым аккаунтам читать её нельзя, поэтому они вообще сообщат об отсутствии токена. Снимите переменную совсем."
    help_lock           "Закрепить аккаунт за его текущей личностью"
    chrome_usage        "Использование: claude-acc chrome [<аккаунт>] [--on|--off]"
    chrome_state        "  %s  Claude in Chrome: %s"
    chrome_set          "  %s  Claude in Chrome: %s (перезапустите сессии этого аккаунта)"
    chrome_refused      "  %s  Claude Code отказался: %s"
    chrome_claude_missing "chrome: не удалось запустить \`claude\` — запись идёт через его же edit-chrome-settings, поэтому Claude Code должен быть в PATH (%s)"
    chrome_no_standard  "chrome: на этой машине нет стандартного аккаунта ~/.claude/"
    clone_settings_usage "Использование: claude-acc clone-settings <name> [--from <аккаунт>]"
    clone_settings_same_account "clone-settings: --from %s — это и есть аккаунт, который заполняем. Укажите, из какого аккаунта копировать."
    import_usage        "Использование: claude-acc import <name> <путь> [--move]"
    import_source_not_dir "Источник '%s' не является директорией."
    import_source_managed "Этот путь уже внутри ~/.claude-switch/accounts/."
    import_source_holds_accounts "Этот путь содержит ~/.claude-switch/accounts/, поэтому его нельзя импортировать туда."
    import_move_standard "Директория содержит ~/.claude, стандартный аккаунт, и не будет перемещена. Импортируйте её без --move."
    import_failed       "Импорт не удался: %s"
    import_done         "Импортирован '%s' → %s"
    import_rekeyed      "Токен Keychain перенесён на новое место."
    import_verified     "Личность подтверждена: %s"
    run_usage           "Использование: claude-acc run <name> [args...]"
    run_not_found       "Аккаунт '%s' не найден."
    doctor_header       "Проверка %d аккаунт(ов):"
    doctor_no_token     "нет токена (запустите: claude-acc login %s)"
    doctor_offline      "токен есть, API недоступен"
    doctor_all_ok       "Все аккаунты в порядке."
    doctor_partial      "%d из %d аккаунтов в порядке."
    doctor_shared_identity "↔ та же личность, что и %s"
    doctor_missing_dep  "claude-acc doctor требует '%s' в PATH."
    unlink_none         "Нет привязки для текущей директории."
    unlink_done         "Привязка убрана для %s. Будет использован дефолтный аккаунт."
    status_active       "Активный аккаунт: %s %s"
    status_linked       "(привязан к %s)"
    status_default      "(по умолчанию)"
    status_standard     "Активный аккаунт: ~/.claude/ (стандартный)"
    usage_header        "Использование Claude Code:"
    usage_resets_in     "сброс через %s"
    usage_available_now "доступно сейчас"
    usage_from_cache   "API недоступен — показываем замер самого Claude Code, сделанный %s"
    usage_window_has_reset "окно с тех пор обнулилось — сохранённая цифра от прошлого"
    usage_missing_dep   "claude-acc usage требует '%s' в PATH."
    update_fetching     "Скачиваю свежий claude-switch.sh..."
    update_download_failed "Не удалось скачать."
    update_script_unknown  "Не удалось найти установленный claude-switch.sh."
    update_done         "Обновлено: %s. Перезагрузите: source %s"
    update_missing_dep  "claude-acc update требует '%s' в PATH."
    links_empty         "Нет привязок. Используйте: claude-acc link <name>"
    links_header        "Привязки:"
    links_active        "← активна"
    help_desktop        "Профили Claude Desktop"
    desktop_usage       "Использование: claude-acc desktop add|clone-config|clone-runtime|list|run|remove [<name>]"
    desktop_usage_rust  "claude-acc desktop usage есть только в Rust CLI — расшифровка токена профиля требует PBKDF2-SHA1 + AES, чего стоковый openssl macOS не умеет."
    desktop_app_not_found "Claude.app не найден в /Applications или ~/Applications. Укажите путь в CLAUDE_ACC_DESKTOP_APP."
    desktop_no_default  "'default' — не профиль десктопа: это собственный профиль приложения, откройте его как обычно."
    desktop_exists      "Профиль десктопа '%s' уже существует."
    desktop_not_found   "Профиль десктопа '%s' не найден. Создать: claude-acc desktop add %s"
    desktop_created     "Профиль десктопа '%s' создан. Открываю Claude на нём..."
    desktop_signin_hint "Оно откроется без входа — войдите там под аккаунтом для этого профиля."
    desktop_quit_first  "Закройте Claude перед входом. Вход завершается переходом по ссылке claude://, а её система отдаёт тому экземпляру, что зарегистрирован на неё, — при другом открытом окне новый профиль её просто не получит. Сейчас открыто:"
    desktop_running_instance "  pid %s  —  %s"
    desktop_quit_first_hint "Закройте их, войдите — после этого профили открываются одновременно как обычно. Всё равно продолжить: --force"
    desktop_signin_forced "Claude уже запущен; передан --force, так что вход может не дойти."
    desktop_disk_note   "Профиль полностью изолирован, поэтому приложение заново скачало бы в него весь рантайм — около 10.5 ГБ. Чтобы этого избежать, склонируйте его (на APFS это бесплатно):"
    desktop_disk_hint   "  claude-acc desktop clone-runtime %s"
    desktop_runtime_no_source "В %s нет скачанного рантайма — клонировать нечего."
    desktop_runtime_keep "У этого профиля уже есть скачанный рантайм. Заменить — с --force."
    desktop_runtime_would_copy "Профиль лежит на другой файловой системе, чем источник, поэтому вместо клонирования скопировался бы каждый байт — ровно наоборот от смысла. Не выполнено."
    desktop_runtime_cloned "Склонировано компонентов рантайма: %s, из %s."
    desktop_runtime_unverified "Примет ли приложение подложенный рантайм — не проверено: если профиль поведёт себя странно, удалите его vm_bundles/, claude-code/ и claude-code-vm/, и он скачает свои."
    desktop_runtime_failed "Не удалось склонировать рантайм."
    desktop_hint_run    "Открыть его позже:  claude-acc desktop run %s"
    desktop_list_empty  "Нет профилей десктопа. Добавьте: claude-acc desktop add <name>"
    desktop_list_header "Профили Claude Desktop:"
    desktop_signed_in   "(выполнен вход)"
    desktop_signed_out  "(вход не выполнен)"
    desktop_standard    "(собственный профиль приложения)"
    desktop_launching   "Открываю Claude на профиле '%s'..."
    desktop_launch_failed "Не удалось открыть Claude."
    desktop_remove_warn "Профиль '%s' будет удалён целиком — вход, настройки и MCP-серверы. Сначала закройте его окно."
    desktop_remove_confirm "Удалить профиль '%s'? [y/N] "
    desktop_remove_cancelled "Отменено."
    desktop_removed     "Профиль десктопа '%s' удалён."
    desktop_clone_no_source "В %s нет claude_desktop_config.json — копировать нечего."
    desktop_clone_keep  "У этого профиля уже есть claude_desktop_config.json. Заменить — с --force."
    desktop_clone_done  "MCP-серверы и настройки скопированы из %s."
    desktop_clone_auth_note "Скопированы только описания серверов — те, что логинятся отдельно, попросят вход и в новом профиле."
    desktop_clone_failed "Не удалось скопировать конфиг."
)

_msg() {
    local key="$1"
    shift
    local lang=$(_claude_acc_lang)
    local template

    if [[ "$lang" == "ru" ]]; then
        template="${_claude_msg_ru[$key]}"
    else
        template="${_claude_msg_en[$key]}"
    fi

    if [[ $# -gt 0 ]]; then
        printf "$template\n" "$@"
    else
        echo "$template"
    fi
}

# =============================================================
# Core
# =============================================================

# --- Account name validation ---
# Allowed: ASCII letters, digits, hyphens, underscores. Rejects path
# separators, regex metacharacters, whitespace, and unicode — anything
# that could be unsafe inside file paths or grep/sed patterns.
# The name rule itself, without prose: ASCII letters, digits, hyphen,
# underscore. Enumeration needs to apply it per directory, where a message
# would be wrong — so the rule lives here and `_claude_validate_name` is the
# speaking wrapper, and the two can never drift apart.
_claude_acc_name_ok() {
    [[ "$1" =~ ^[a-zA-Z0-9_-]+$ ]]
}

_claude_validate_name() {
    local name="$1"
    if ! _claude_acc_name_ok "$name"; then
        _msg name_invalid
        return 1
    fi
}

# --- Init ---
_claude_switch_init() {
    mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR"
    mkdir -p "$CLAUDE_SWITCH_BIN"
    [[ -f "$CLAUDE_SWITCH_CONFIG" ]] || echo "default=" > "$CLAUDE_SWITCH_CONFIG"
    [[ -f "$CLAUDE_SWITCH_LINKS" ]]  || touch "$CLAUDE_SWITCH_LINKS"
    # Migration: rename repos → links
    if [[ -f "$CLAUDE_SWITCH_DIR/repos" && ! -s "$CLAUDE_SWITCH_LINKS" ]]; then
        mv "$CLAUDE_SWITCH_DIR/repos" "$CLAUDE_SWITCH_LINKS"
    fi
    # Set up ide/ symlinks and the IDE-integration wrapper
    _claude_ensure_ide_symlinks
    _claude_ensure_wrapper
}

# --- What accounts/ holds, split in two ---
# No command here can create an entry whose name `_claude_acc_name_ok`
# rejects. Enumerating them anyway made a stray `accounts/work.lock` a row of
# `list`, a line of `usage`, a completion candidate and a finding of
# `doctor`, which then advised `claude-acc login work.lock` — a name `login`
# refuses — and an account `_claude_ensure_ide_symlinks` then wrote a symlink
# into. Same rule as `validate_name` in src/config.rs: ASCII letters,
# digits, hyphen, underscore.
#
# `(N/)` does not match a symlink, which matches the Rust side:
# `list_accounts` never listed one either, and `gui::account_dir` refuses
# account storage reached through a symlink outright. So a symlinked
# directory is not an account here — it is reported separately instead, by
# `_claude_acc_linked_entries` below.
_claude_acc_account_names() {
    local name
    for name in "$CLAUDE_SWITCH_ACCOUNTS_DIR"/*(N/:t); do
        _claude_acc_name_ok "$name" && print -r -- "$name"
    done
}

# What else is under accounts/, in two lists, split by what a command would
# do with the entry and in the order it does it: the name first, which every
# command checks before looking at anything, then `[[ -d ]]`, which every
# command reaches next and which follows a symlink. Whatever fails either is
# beyond all of them and only the user's `rm` can clear it; what passes both
# through a symlink is the half-working case, which `run` and `remove` reach
# while `list` and the GUI do not count it as an account.
#
# Dotfiles match neither glob without GLOB_DOTS, and that is deliberate on
# both sides: `.DS_Store` reappears the moment anyone opens the directory in
# Finder, and a line naming it on every run is worse than silence.
_claude_acc_unnamed_entries() {
    local name entry
    for name in "$CLAUDE_SWITCH_ACCOUNTS_DIR"/*(N:t); do
        entry="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
        # The name first, as every command checks it first: a name no
        # command takes is untouchable whatever the entry turns out to be.
        if ! _claude_acc_name_ok "$name"; then
            print -r -- "$name"
            continue
        fi
        # Then `-d`, which follows a symlink — so a link to a file and a
        # dangling link land here with the plain files, because `run` and
        # `remove` stop at the same test and cannot reach any of them.
        [[ -d "$entry" ]] && continue
        print -r -- "$name"
    done
}

# `@` is the symlink itself, `-/` the ones whose target is a directory: both
# qualifiers, so a link to a file or a dangling one is not here — it is in
# the list above, with everything else no command can reach.
_claude_acc_linked_entries() {
    local name
    for name in "$CLAUDE_SWITCH_ACCOUNTS_DIR"/*(N@-/:t); do
        _claude_acc_name_ok "$name" && print -r -- "$name"
    done
}

# --- Create ide/ symlinks for every account ---
# Every account points at ~/.claude/ide/ so IDE plugins (PhpStorm, VSCode)
# always find Claude Code's lock files in the canonical location.
_claude_ensure_ide_symlinks() {
    local ide_dir="$HOME/.claude/ide"
    mkdir -p "$ide_dir"
    local name acc_dir
    for name in ${(f)"$(_claude_acc_account_names)"}; do
        acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
        local acc_ide="$acc_dir/ide"
        if [[ ! -L "$acc_ide" ]]; then
            rm -rf "$acc_ide"
            ln -s "$ide_dir" "$acc_ide"
        fi
    done
}

# --- Create wrapper script ~/.claude-switch/bin/claude ---
# IDEs (PhpStorm etc.) launch claude directly without sourcing .zshrc, so
# CLAUDE_CONFIG_DIR wouldn't be set. The wrapper sources claude-switch.sh
# itself — that reuses the same lookup logic as the terminal chpwd hook
# (no code duplication) — and then activates for $PWD *itself*, rather than
# letting the source do it: `claude-acc run <name>` has already picked an
# account, and re-deriving one from the directory would silently undo it.
# Body of a POSIX single-quoted string holding $1.
#
# The generated wrapper wraps this script's path in '...', and
# /Users/O'Brien is an ordinary home directory — an apostrophe closed the
# string early and left a wrapper zsh could not parse, while nothing
# reported a problem until the next `claude` launch (#101). Mirrors
# sh_single_quoted() in src/quoting.rs: end the quoted run, emit an escaped
# quote, start a new one.
_claude_acc_sh_quote() {
    # The pattern and replacement go through variables on purpose: written
    # inline, the backslashes needed to express '\'' inside a zsh
    # substitution are easy to miscount, and the result still parses — it
    # just produces the wrong path.
    local s="$1" q="'" esc
    esc="'\\''"
    print -rn -- "${s//$q/$esc}"
}

_claude_ensure_wrapper() {
    local wrapper="$CLAUDE_SWITCH_BIN/claude"
    local script_q
    script_q=$(_claude_acc_sh_quote "$CLAUDE_SWITCH_SCRIPT")

    # Regenerate only if wrapper is missing or older than the main script
    if [[ -x "$wrapper" && "$wrapper" -nt "$CLAUDE_SWITCH_SCRIPT" ]]; then
        return
    fi

    cat > "$wrapper" <<WRAPPER_EOF
#!/usr/bin/env zsh
# Auto-generated by claude-switch — do not edit manually.
emulate -L zsh

# Suppress the activation the sourced script does on load, so an account
# chosen by the caller survives it.
CLAUDE_ACC_NO_AUTOACTIVATE=1
[[ -r '$script_q' ]] && source '$script_q' >/dev/null 2>&1
unset CLAUDE_ACC_NO_AUTOACTIVATE

# Derive the account from \$PWD only when the caller named none:
# CLAUDE_CONFIG_DIR set means \`run <name>\`, and CLAUDE_ACC_RUN_DEFAULT
# means \`run default\`, where an empty CLAUDE_CONFIG_DIR is the answer
# rather than the absence of one.
if [[ -z "\${CLAUDE_CONFIG_DIR:-}" && -z "\${CLAUDE_ACC_RUN_DEFAULT:-}" ]]; then
    _claude_activate 2>/dev/null
fi
unset CLAUDE_ACC_RUN_DEFAULT

_cs_self="\${0:A}"
_cs_self_dir="\${_cs_self:h}"
for _cs_dir in \${(s/:/)PATH}; do
    [[ "\$_cs_dir" == "\$_cs_self_dir" ]] && continue
    _cs_target="\$_cs_dir/claude"
    [[ -x "\$_cs_target" ]] || continue
    [[ "\${_cs_target:A}" == "\$_cs_self" ]] && continue
    exec "\$_cs_target" "\$@"
done
print -u2 "claude-switch: real 'claude' binary not found in PATH"
exit 127
WRAPPER_EOF
    chmod +x "$wrapper"
}
_claude_switch_init

# --- Safe operations on the links file ---
# Pure-shell processing instead of grep/sed for two reasons:
# 1. Paths can contain regex metacharacters (`.`, `[`, `+` etc. — common
#    on macOS) which break anchored-grep with over-matching.
# 2. `sed -i ''` for line deletion also treats the pattern as regex.
# `[[ "$line" == "${dir}="* ]]` uses a glob pattern with a literal prefix
# and a single trailing `*` — no surprises with metacharacters in `$dir`.

_claude_links_has_dir() {
    local dir="$1"
    [[ -z "$dir" || ! -f "$CLAUDE_SWITCH_LINKS" ]] && return 1
    local line
    while IFS= read -r line; do
        [[ "$line" == "${dir}="* ]] && return 0
    done < "$CLAUDE_SWITCH_LINKS"
    return 1
}

_claude_links_remove_dir() {
    local dir="$1"
    [[ -z "$dir" || ! -f "$CLAUDE_SWITCH_LINKS" ]] && return 0
    local tmpfile line
    # Staged beside the target rather than in $TMPDIR, so the `mv` below is a
    # rename and therefore atomic: a reader sees the old file or the new one,
    # never a half-written one. On a default macOS both live on the same
    # volume and this already held, but only by coincidence — a TMPDIR moved
    # to another volume turns the rename into a copy. Matches the guarantee
    # `replace_file` makes in src/config.rs.
    tmpfile=$(mktemp "$CLAUDE_SWITCH_DIR/.links.XXXXXX") || return 1
    while IFS= read -r line; do
        [[ "$line" == "${dir}="* ]] || printf '%s\n' "$line"
    done < "$CLAUDE_SWITCH_LINKS" > "$tmpfile"
    mv "$tmpfile" "$CLAUDE_SWITCH_LINKS"
}

# Run "$@" holding the lock `claude-acc` takes around its edits of `config`
# and `links`, so this script and the binary saving at the same moment
# cannot drop each other's change. zsystem's fcntl lock and Rust's
# File::lock exclude each other on macOS. If the lock is unavailable the
# edit runs unlocked, exactly as it always did.
_claude_config_locked() {
    local lock="$CLAUDE_SWITCH_DIR/.config.lock" fd
    if zmodload -F zsh/system b:zsystem 2>/dev/null \
        && { [[ -e "$lock" ]] || : >> "$lock"; } 2>/dev/null \
        && zsystem flock -t 5 -f fd "$lock" 2>/dev/null; then
        "$@"
        local rc=$?
        zsystem flock -u "$fd"
        return $rc
    fi
    "$@"
}

# Replace any link for $1 with $1=$2, as one locked edit.
_claude_links_set() {
    _claude_links_remove_dir "$1" && echo "${1}=${2}" >> "$CLAUDE_SWITCH_LINKS"
}

# Add $2 to $1's accounts, keeping the ones already there and their order —
# order decides ties in `_claude_acc_pick_account`. Returns 2 when it was
# bound already, so the caller can say so instead of claiming a change, and
# 1 when the write itself failed.
_claude_links_add() {
    local dir="$1" name="$2"
    local -a names
    names=("${(@f)$(_claude_dir_accounts "$dir")}")
    [[ -z "${names[1]-}" ]] && names=()
    # 2 means "already there", 1 means the write failed — reporting a failed
    # mktemp as "nothing to add" would claim the binding was already right.
    if (( ${names[(Ie)$name]} )); then
        return 2
    fi
    names+=("$name")
    _claude_links_remove_dir "$dir" &&
        echo "${dir}=${(j:,:)names}" >> "$CLAUDE_SWITCH_LINKS"
}

# Drop $1 from every binding, keeping the other accounts of a directory that
# names several. A directory left with none loses its line: the file never
# holds a directory bound to nothing.
_claude_links_forget_account() {
    local name="$1" tmpfile line dir raw rest
    [[ -z "$name" || ! -f "$CLAUDE_SWITCH_LINKS" ]] && return 0
    local -a names
    tmpfile=$(mktemp "$CLAUDE_SWITCH_DIR/.links.XXXXXX") || return 1
    while IFS= read -r line; do
        dir="${line%%=*}"
        raw="${line#*=}"
        if [[ "$line" != *=* || -z "$dir" ]]; then
            printf '%s\n' "$line"
            continue
        fi
        names=()
        for rest in ${(s:,:)raw}; do
            rest=$(_claude_acc_trim "$rest")
            [[ -z "$rest" || "$rest" == "$name" ]] && continue
            names+=("$rest")
        done
        (( ${#names} )) && printf '%s\n' "${dir}=${(j:,:)names}"
    done < "$CLAUDE_SWITCH_LINKS" > "$tmpfile"
    mv "$tmpfile" "$CLAUDE_SWITCH_LINKS"
}

# --- Read configured default account ---
_claude_default_account() {
    grep '^default=' "$CLAUDE_SWITCH_CONFIG" 2>/dev/null | cut -d= -f2
}

# Strip leading and trailing whitespace. `${v## }` removes a single space,
# which left `dir=work,  work-2` dropping work-2 as an invalid name while the
# Rust side kept it.
_claude_acc_trim() {
    local v="$1"
    v="${v#"${v%%[![:space:]]*}"}"
    v="${v%"${v##*[![:space:]]}"}"
    print -r -- "$v"
}

# --- Look up the accounts bound to a directory (exact match) ---
#
# A line is `dir=account` or `dir=account,account,…`. The comma is safe as
# the separator because `_claude_validate_name` admits only [A-Za-z0-9_-],
# so no account name can hold one; a name that somehow does is dropped here
# rather than silently becoming two. Prints one name per line.
_claude_dir_accounts() {
    local dir="$1"
    [[ -z "$dir" || ! -f "$CLAUDE_SWITCH_LINKS" ]] && return 1
    local line raw name
    local -a names
    while IFS= read -r line; do
        if [[ "$line" == "${dir}="* ]]; then
            raw="${line#*=}"
            names=()
            for name in ${(s:,:)raw}; do
                name=$(_claude_acc_trim "$name")
                [[ -z "$name" ]] && continue
                [[ "$name" == "default" ]] || _claude_acc_name_ok "$name" || continue
                (( ${names[(Ie)$name]} )) && continue
                names+=("$name")
            done
            (( ${#names} )) || return 1
            print -rl -- "${names[@]}"
            return 0
        fi
    done < "$CLAUDE_SWITCH_LINKS"
    return 1
}

# How much of one account's 5-hour window is spent, as far as anything can be
# known without the network: "<used> <known>", where known is 0 when there is
# no usable reading. Mirrors resolve::remaining in the Rust CLI.
#
# `_claude_acc_usage_cached` is the reader, and it already refuses a reading
# whose `accountUuid` does not match the account signed in there. Its 5h line
# carries the percentage and the seconds until reset; a reset that has already
# passed means the figure describes a window that is over, so the truthful
# reading is "empty" rather than whatever was recorded.
_claude_acc_account_used() {
    local name="$1" cj out line key pct remain
    if [[ "$name" == "default" ]]; then
        cj=$(_claude_acc_config_json_for "$(_claude_acc_default_token_dir)")
    else
        cj=$(_claude_acc_config_json_for "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name")
    fi
    out=$(_claude_acc_usage_cached "$cj" 2>/dev/null) || { print -r -- "0 0"; return }
    # First line is the age; the window lines follow.
    while IFS=$'\t' read -r key pct remain; do
        [[ "$key" == "5h" ]] || continue
        if [[ -n "$remain" ]] && (( remain <= 0 )); then
            print -r -- "0 1"
        else
            print -r -- "${pct:-0} 1"
        fi
        return
    done <<< "$out"
    print -r -- "0 0"
}

# Pick one of several accounts bound to the same directory: least used wins,
# an account nothing is known about counts as empty but loses every tie, and
# an exact tie goes to the one bound first. Mirrors resolve::pick — see its
# doc comment for why unknown counts as free rather than as full.
_claude_acc_pick_account() {
    (( $# )) || return 1
    if (( $# == 1 )); then
        print -r -- "$1"
        return 0
    fi
    local name info used known rank
    local -a considered
    # An account whose directory was deleted by hand would otherwise win
    # every time: nothing is known about it, and unknown counts as free.
    for name in "$@"; do
        [[ "$name" == "default" || -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name" ]] &&
            considered+=("$name")
    done
    (( ${#considered} )) || considered=("$@")
    local best="" best_used=1000 best_rank=2
    for name in "${considered[@]}"; do
        info=$(_claude_acc_account_used "$name")
        used="${info%% *}"
        known="${info##* }"
        [[ "$used" == <-> ]] || used=0
        (( used > 100 )) && used=100
        (( used < 0 )) && used=0
        rank=1
        (( known )) && rank=0
        if (( used < best_used || ( used == best_used && rank < best_rank ) )); then
            best="$name"
            best_used=$used
            best_rank=$rank
        fi
    done
    print -r -- "$best"
}

# The one account a launch in this directory should use. With several bound,
# that is whichever has the most of its 5-hour window left — see
# `_claude_acc_pick_account`.
_claude_dir_account() {
    local -a names
    names=("${(@f)$(_claude_dir_accounts "$1")}")
    (( ${#names} )) || return 1
    [[ -n "${names[1]}" ]] || return 1
    _claude_acc_pick_account "${names[@]}"
}

# --- Resolve account by walking up the directory tree ---
_claude_find_account() {
    local dir="${1:-$PWD}"
    local account

    while [[ "$dir" != "/" && -n "$dir" ]]; do
        account=$(_claude_dir_account "$dir")
        if [[ -n "$account" ]]; then
            echo "$account"
            return 0
        fi
        dir="${dir:h}"
    done

    return 1
}

# --- Find the directory that owns the active link (for status) ---
_claude_find_linked_dir() {
    local dir="${1:-$PWD}"

    while [[ "$dir" != "/" && -n "$dir" ]]; do
        # Not `_claude_links_has_dir`: that matches the line by prefix, so a
        # hand-written `dir=a b` would report the directory as linked and
        # then resolve to the default account. `resolve::find_linked_dir`
        # requires a usable name, and so does this.
        if _claude_dir_accounts "$dir" >/dev/null 2>&1; then
            echo "$dir"
            return 0
        fi
        dir="${dir:h}"
    done

    return 1
}

# --- Set CLAUDE_CONFIG_DIR for the current context ---
_claude_activate() {
    local account
    account=$(_claude_find_account)

    if [[ -z "$account" ]]; then
        account=$(_claude_default_account)
    fi

    if [[ "$account" == "default" ]]; then
        unset CLAUDE_CONFIG_DIR
    elif [[ -n "$account" && -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$account" ]]; then
        export CLAUDE_CONFIG_DIR="$CLAUDE_SWITCH_ACCOUNTS_DIR/$account"
    else
        unset CLAUDE_CONFIG_DIR
    fi
}

# --- chpwd hook: auto-switch account on cd ---
_claude_chpwd_hook() {
    _claude_activate
}

# Register the hook (zsh calls chpwd on every directory change)
autoload -Uz add-zsh-hook
add-zsh-hook chpwd _claude_chpwd_hook

# Activate immediately for the current directory — unless the caller asked
# not to. The generated `claude` wrapper sources this script to reuse its
# lookup, but has an account of its own to honour (see _claude_ensure_wrapper).
[[ -n "${CLAUDE_ACC_NO_AUTOACTIVATE:-}" ]] || _claude_activate

# =============================================================
# Subcommands
# =============================================================

_claude_acc_help() {
    _msg help_title
    echo ""
    _msg help_commands
    echo "  claude-acc list              $(_msg help_list)"
    echo "  claude-acc add <name>        $(_msg help_add)"
    echo "  claude-acc login <name>      $(_msg help_login)"
    echo "  claude-acc remove <name>     $(_msg help_remove)"
    echo "  claude-acc default [name]    $(_msg help_default)"
    echo "  claude-acc reset             $(_msg help_reset)"
    echo "  claude-acc link [--add] <n>  $(_msg help_link)"
    echo "  claude-acc unlink            $(_msg help_unlink)"
    echo "  claude-acc links             $(_msg help_links)"
    echo "  claude-acc status            $(_msg help_status)"
    echo "  claude-acc usage             $(_msg help_usage)"
    echo "  claude-acc update            $(_msg help_update)"
    echo "  claude-acc run <name> [...]  $(_msg help_run)"
    echo "  claude-acc doctor [--json]   $(_msg help_doctor)"
    echo "  claude-acc whoami            $(_msg help_whoami)"
    echo "  claude-acc add -s <name>     $(_msg help_add) (seeded from ~/.claude/)"
    echo "  claude-acc chrome [<account>] [--on|--off]  $(_msg help_chrome)"
    echo "  claude-acc clone-settings <name> [--from <account>]  $(_msg help_clone_settings)"
    echo "  claude-acc import <name> <path>   $(_msg help_import)"
    echo "  claude-acc desktop add|clone-config|clone-runtime|list|run|remove [<name>]  $(_msg help_desktop)"
}

_claude_acc_list() {
    local default_acc
    default_acc=$(_claude_default_account)

    local accounts=(${(f)"$(_claude_acc_account_names)"})
    if [[ ${#accounts} -eq 0 ]]; then
        _msg list_empty
        return
    fi

    _msg list_header
    local suffix
    for acc in "${accounts[@]}"; do
        suffix=$(_claude_acc_identity_suffix "$acc")
        if [[ "$acc" == "$default_acc" ]]; then
            echo "  ★ $acc  $(_msg list_default)$suffix"
        else
            echo "    $acc$suffix"
        fi
    done

    # Unmanaged ~/.claude/ — show row only if there's a real keychain login
    # there OR an existing default cache (i.e. doctor has audited it before).
    local std_token std_cache
    std_token=$(_claude_acc_token "$(_claude_acc_default_token_dir)")
    std_cache=$(_claude_acc_default_cache_path)
    if [[ -n "$std_token" || -f "$std_cache" ]]; then
        suffix=$(_claude_acc_default_suffix)
        echo "    ~/.claude/$suffix  $(_msg list_standard)"
    fi
}

_claude_acc_add() {
    local seed_flag=0 name=""
    while (( $# > 0 )); do
        case "$1" in
            -s|--seed) seed_flag=1; shift ;;
            *)         name="$1"; shift ;;
        esac
    done

    if [[ -z "$name" ]]; then
        _msg add_usage
        _msg add_example
        return 1
    fi

    if [[ "$name" == "default" ]]; then
        _msg reserved_name "$name"
        return 1
    fi

    _claude_validate_name "$name" || return 1

    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ -d "$acc_dir" ]]; then
        _msg add_exists "$name"
        return 1
    fi

    mkdir -p "$acc_dir"
    mkdir -p "$HOME/.claude/ide"
    ln -sfn "$HOME/.claude/ide" "$acc_dir/ide"
    (( seed_flag )) && _claude_acc_seed_from_default "$acc_dir"
    _msg add_created "$name"
    # A leaked ANTHROPIC_API_KEY etc. can make `claude auth login` skip the
    # OAuth flow entirely, or auth a different identity than acc_dir intends.
    _claude_acc_keychain_snapshot
    _claude_acc_keychain_warn_unguarded
    (
        unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN \
            CLAUDE_CODE_OAUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK
        CLAUDE_CONFIG_DIR="$acc_dir" claude auth login
    )
    _claude_acc_keychain_restore
    # Record which account this directory now belongs to, so a later
    # re-login as somebody else is reported rather than silently
    # accepted. Only writes when there is no pin yet.
    _claude_acc_lock_after_login "$name"
    echo ""
    _msg add_done
    _msg add_hint_default "$name"
    _msg add_hint_link "$name"
}

_claude_acc_login() {
    local name="${1:-}"
    if [[ -z "$name" ]]; then
        _msg login_usage
        return 1
    fi

    if [[ "$name" == "default" ]]; then
        _msg login_start "$name"
        # Clear any inherited CLAUDE_CONFIG_DIR and tell claude-acc's IDE
        # wrapper not to re-derive one from $PWD — same reasoning as `run
        # default`. No keychain snapshot/restore: unlike logging into a
        # *different* account, this login is meant to change the standard
        # account's own credentials.
        (
            unset CLAUDE_CONFIG_DIR ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN \
                CLAUDE_CODE_OAUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK
            CLAUDE_ACC_RUN_DEFAULT=1 claude auth login
        )
        _claude_acc_lock_after_login "default"
        _msg login_done
        return
    fi

    _claude_validate_name "$name" || return 1

    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ ! -d "$acc_dir" ]]; then
        _msg login_not_found "$name"
        return 1
    fi

    _msg login_start "$name"
    # A leaked ANTHROPIC_API_KEY etc. can make `claude auth login` skip the
    # OAuth flow entirely, or auth a different identity than acc_dir intends.
    _claude_acc_keychain_snapshot
    _claude_acc_keychain_warn_unguarded
    (
        unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN \
            CLAUDE_CODE_OAUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK
        CLAUDE_CONFIG_DIR="$acc_dir" claude auth login
    )
    _claude_acc_keychain_restore
    # Pins only if this account has none yet: re-logging in to a pinned
    # account must not move the pin, since that swap is the drift it reports.
    _claude_acc_lock_after_login "$name"
    _msg login_done
}

_claude_acc_remove() {
    local force=false purge=false
    while [[ "${1:-}" == -* ]]; do
        case "$1" in
            -f|--force) force=true ;;
            # An explicit request for the directory to be gone: the Trash
            # keeps holding the disk space, and an account dir is the kind
            # of thing someone may want off the machine rather than in a bin.
            --purge)    purge=true ;;
            *) break ;;
        esac
        shift
    done

    local name="${1:-}"
    if [[ -z "$name" ]]; then
        _msg remove_usage
        return 1
    fi

    if [[ "$name" == "default" ]]; then
        _msg reserved_name "$name"
        return 1
    fi

    _claude_validate_name "$name" || return 1

    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ ! -d "$acc_dir" ]]; then
        _msg remove_not_found "$name"
        return 1
    fi

    if [[ "$force" != true ]]; then
        # The question names the outcome: the two are not equally
        # recoverable, and that difference is the whole point of the flag.
        if [[ "$purge" == true ]]; then
            printf "$(_msg remove_purge_confirm "$name")"
        else
            printf "$(_msg remove_confirm "$name")"
        fi
        local reply
        read -r reply
        if [[ "$reply" != [yYдД]* ]]; then
            _msg remove_cancelled
            return 1
        fi
    fi

    # Clear default if it was this account
    local default_acc
    default_acc=$(_claude_default_account)
    if [[ "$default_acc" == "$name" ]]; then
        _claude_config_locked sed -i '' "s/^default=.*/default=/" "$CLAUDE_SWITCH_CONFIG"
    fi

    # Drop this account from every binding. Not `sed "/=$name$/d"`: that
    # matches only a line whose single account is this one, so for a
    # directory naming several it removed nothing and left the account bound
    # after its directory was gone.
    _claude_config_locked _claude_links_forget_account "$name"

    # To the Trash rather than gone: an account dir holds transcripts,
    # settings and plugins that exist nowhere else, so getting this wrong
    # should cost a drag back out, not a restore from backup. Mirrors
    # src/trash.rs — this script is macOS-only, so ~/.Trash is the whole
    # story here.
    #
    # `rm -rf` stays the fallback (a Trash on another filesystem, say),
    # because the user asked for the account to go and a half-removal is
    # worse than either outcome. Which of the two happened is said out loud.
    local dest
    if [[ "$purge" == true ]]; then
        rm -rf "$acc_dir"
        _msg remove_deleted "$name"
    elif dest=$(_claude_acc_to_trash "$acc_dir"); then
        _msg remove_trashed "$name" "$dest"
    else
        rm -rf "$acc_dir"
        _msg remove_deleted "$name"
    fi
    _claude_activate
}

# Move a directory into ~/.Trash, printing where it landed. Exit 1 if it
# could not be moved — a rename across filesystems, most likely.
#
# A move, never a copy: duplicating the directory to "save" it would leave
# two of them and free nothing.
#
# The Trash is flat and shared with everything else the user has thrown
# away, so a name collision is ordinary — removing an account called `work`
# twice is exactly the case. Numbered the way the Finder numbers them.
_claude_acc_to_trash() {
    local src="$1" trash="$HOME/.Trash" stem dest n
    stem="${src:t}"
    [[ -n "$stem" ]] || return 1
    mkdir -p "$trash" 2>/dev/null || return 1

    dest="$trash/$stem"
    n=1
    while [[ -e "$dest" ]]; do
        (( n++ ))
        dest="$trash/$stem $n"
    done

    mv "$src" "$dest" 2>/dev/null || return 1
    print -r -- "$dest"
}

_claude_acc_default() {
    local name="${1:-}"
    if [[ -z "$name" ]]; then
        local current email label
        current=$(_claude_default_account)
        if [[ -n "$current" ]]; then
            label="$current"
            email=$(_claude_acc_cache_email "$current")
            [[ -n "$email" ]] && label="$current <$email>"
            _msg default_current "$label"
        else
            _msg default_standard
        fi
        return
    fi

    if [[ "$name" == "default" ]]; then
        _claude_config_locked sed -i '' "s/^default=.*/default=/" "$CLAUDE_SWITCH_CONFIG"
        _msg reset_done
        _claude_activate
        return
    fi

    _claude_validate_name "$name" || return 1

    if [[ ! -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name" ]]; then
        _msg default_not_found "$name"
        _claude_acc_list
        return 1
    fi

    _claude_config_locked sed -i '' "s/^default=.*/default=$name/" "$CLAUDE_SWITCH_CONFIG"
    _msg default_set "$name"
    _claude_activate
}

_claude_acc_link() {
    local add=0 a
    local -a pos
    for a in "$@"; do
        if [[ "$a" == "--add" ]]; then add=1; else pos+=("$a"); fi
    done
    local name="${pos[1]:-}"
    if [[ -z "$name" ]]; then
        _msg link_usage
        _msg link_desc
        return 1
    fi

    if [[ "$name" != "default" ]]; then
        _claude_validate_name "$name" || return 1
    fi

    if [[ "$name" != "default" && ! -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name" ]]; then
        _msg link_not_found "$name"
        _claude_acc_list
        return 1
    fi

    local dir="$PWD"

    if (( add )); then
        _claude_config_locked _claude_links_add "$dir" "$name"
        local add_rc=$?
        if (( add_rc == 2 )); then
            _msg link_already_added "$name"
            return 0
        elif (( add_rc != 0 )); then
            _msg link_write_failed
            return 1
        fi
    else
        _claude_config_locked _claude_links_set "$dir" "$name"
    fi
    if (( add )); then
        # Not link_done: `dir → account` reads as "this is the account now",
        # which is what a plain `link` means and an `--add` does not.
        _msg link_added "$(basename "$dir")" "$name"
    elif [[ "$name" == "default" ]]; then
        _msg link_done_default "$(basename "$dir")"
    else
        _msg link_done "$(basename "$dir")" "$name"
    fi
    # A directory bound to several accounts behaves differently from one
    # bound to one, in a way nobody would guess from the command: a
    # conversation's history lives in the account it was started under.
    local -a bound
    bound=("${(@f)$(_claude_dir_accounts "$dir")}")
    if (( ${#bound} > 1 )); then
        _msg link_rotation_warning "${(j:, :)bound}"
    fi
    _claude_activate
}

_claude_acc_unlink() {
    local dir="$PWD"

    if ! _claude_links_has_dir "$dir"; then
        _msg unlink_none
        return 1
    fi

    _claude_config_locked _claude_links_remove_dir "$dir"
    _msg unlink_done "$(basename "$dir")"
    _claude_activate
}

_claude_acc_links() {
    if [[ ! -s "$CLAUDE_SWITCH_LINKS" ]]; then
        _msg links_empty
        return
    fi

    _msg links_header

    local active_dir
    active_dir=$(_claude_find_linked_dir)

    local dir raw line chosen
    local -a bound
    sort "$CLAUDE_SWITCH_LINKS" | while IFS='=' read -r dir raw; do
        [[ -z "$dir" || -z "$raw" ]] && continue
        bound=("${(@f)$(_claude_dir_accounts "$dir")}")
        [[ -z "${bound[1]-}" ]] && continue
        local display_dir="${dir/#$HOME/~}"
        line="  $display_dir → ${(j:, :)bound}"
        # With several bound, the list alone does not say which one a launch
        # would take — that depends on how much quota each has left now.
        if (( ${#bound} > 1 )); then
            chosen=$(_claude_acc_pick_account "${bound[@]}")
            [[ -n "$chosen" ]] && line+="  $(_msg links_chosen "$chosen")"
        fi
        [[ "$dir" == "$active_dir" ]] && line+="  $(_msg links_active)"
        echo "$line"
    done
}

_claude_acc_status() {
    local account source_info linked_dir

    linked_dir=$(_claude_find_linked_dir)
    if [[ -n "$linked_dir" ]]; then
        account=$(_claude_dir_account "$linked_dir")
        source_info=$(_msg status_linked "$(basename "$linked_dir")")
    fi

    if [[ -z "$account" ]]; then
        account=$(_claude_default_account)
        if [[ -n "$account" ]]; then
            source_info=$(_msg status_default)
        fi
    fi

    if [[ -n "$account" ]]; then
        local label="$account" email drift
        email=$(_claude_acc_cache_email "$account")
        if [[ -n "$email" ]]; then
            drift=$(_claude_acc_cache_drift_marker "$account")
            label="$account <${email}${drift}>"
        fi
        _msg status_active "$label" "$source_info"
    else
        # Standard ~/.claude/ — surface email if `doctor` has cached one.
        local std_email std_drift
        std_email=$(_claude_acc_default_email)
        if [[ -n "$std_email" ]]; then
            std_drift=$(_claude_acc_default_drift_marker)
            _msg status_active "~/.claude/ <${std_email}${std_drift}>" "$(_msg list_standard)"
        else
            _msg status_standard
        fi
    fi
}

_claude_acc_reset() {
    _claude_config_locked sed -i '' "s/^default=.*/default=/" "$CLAUDE_SWITCH_CONFIG"
    _msg reset_done
    _claude_activate
}

# Seed an account dir with the user's standard ~/.claude/ config (curated set).
# Skips files that already exist. Mirrors `seed::copy_user_config` in the
# Rust binary — see src/seed.rs for the rationale on what's copied / not.
_claude_acc_seed_from_default() {
    _claude_acc_seed_from "$HOME/.claude" "$1"
}

_claude_acc_seed_from() {
    local source="$1" target="$2"
    [[ ! -d "$source" ]] && return 0

    local files=(settings.json CLAUDE.md)
    local dirs=(agents commands output-styles skills)
    local any=0 f d count

    for f in "${files[@]}"; do
        if [[ -f "$source/$f" && ! -e "$target/$f" ]]; then
            cp "$source/$f" "$target/$f"
            _msg seed_copied "$f"
            any=1
        fi
    done

    for d in "${dirs[@]}"; do
        if [[ -d "$source/$d" && ! -e "$target/$d" ]]; then
            # Skip empty source dirs. Symlinks count as entries: a
            # directory holding only a symlinked skill is not empty, and
            # `cp -R` carries the link over as a link.
            count=$(find "$source/$d" \( -type f -o -type l \) 2>/dev/null | wc -l | tr -d ' ')
            (( count == 0 )) && continue
            cp -R "$source/$d" "$target/$d"
            local plural=""
            (( count != 1 )) && plural="s"
            _msg seed_copied "$d/ ($count file$plural)"
            any=1
        fi
    done

    local plugin_count
    if plugin_count=$(_claude_acc_seed_plugins "$source" "$target"); then
        local plural=""
        (( plugin_count != 1 )) && plural="s"
        _msg seed_copied "plugins/ ($plugin_count file$plural)"
        any=1
    fi

    (( any == 0 )) && _msg seed_nothing "${source/#$HOME/~}"
    return 0
}

# Whether a plugins/ dir has anything installed. An unparseable registry
# counts as "yes" so we leave it alone rather than copying over something we
# could not read.
_claude_acc_registry_has_plugins() {
    local f="$1/installed_plugins.json"
    [[ -f "$f" ]] || return 1
    local n
    n=$(jq -r 'if (.plugins? | type) == "object" then (.plugins | length) else 0 end' "$f" 2>/dev/null) \
        || return 0
    [[ -z "$n" ]] && return 0
    (( n > 0 ))
}

# Copy ~/.claude/plugins into the account and repoint the registry at it.
#
# Claude Code keeps a plugin registry per config dir, so a fresh account
# starts with none — and the registry records absolute paths into the config
# dir it was written for. Copying without rewriting them would leave the new
# account loading the old one's cache: working by accident, and broken the
# moment that account is removed.
#
# The rewrite is keyed on the two path fields and prefix-matched, not a text
# substitution: a marketplace can be sourced from a directory outside the
# config dir — one checked into a project, say — and those paths must survive
# verbatim. Prints the file count and returns 0 when something was copied.
_claude_acc_seed_plugins() {
    local source="$1" target="$2"
    local src="$source/plugins" dst="$target/plugins"

    [[ -d "$src" ]] || return 1
    _claude_acc_registry_has_plugins "$src" || return 1
    # Seeding is not a merge: an account that has installed plugins keeps
    # exactly what it installed.
    _claude_acc_registry_has_plugins "$dst" && return 1

    local count
    count=$(find "$src" \( -type f -o -type l \) 2>/dev/null | wc -l | tr -d ' ')
    cp -R "$src" "$dst" || return 1

    local f tmp
    for f in installed_plugins.json known_marketplaces.json; do
        [[ -f "$dst/$f" ]] || continue
        tmp="$dst/$f.claude-acc-tmp"
        if jq --arg old "$src" --arg new "$dst" '
                walk(if type == "object"
                     then with_entries(
                         if (.key == "installPath" or .key == "installLocation")
                            and (.value | type == "string")
                            and (.value | startswith($old))
                         then .value = $new + (.value | ltrimstr($old))
                         else . end)
                     else . end)' "$dst/$f" > "$tmp" 2>/dev/null; then
            mv "$tmp" "$dst/$f"
        else
            rm -f "$tmp"
        fi
    done

    echo "$count"
    return 0
}

_claude_acc_clone_settings() {
    local name="" from="" from_given=0
    local -a rest
    while (( $# > 0 )); do
        case "$1" in
            # Shift the flag, then its value only if there is one. A bare
            # `shift 2` cannot shift at all when the value is missing, and
            # `while (( $# > 0 ))` then spins for ever — the same trap
            # `_claude_acc_desktop_clone_config` carries a comment about.
            --from)   from="${2:-}"; from_given=1; shift; (( $# )) && shift ;;
            --from=*) from="${1#--from=}"; from_given=1; shift ;;
            *)        rest+=("$1"); shift ;;
        esac
    done
    name="${rest[1]:-}"
    # One account, not two: a second name used to replace the first in
    # silence, so `clone-settings a b` seeded `b`.
    if [[ -z "$name" || ${#rest} -gt 1 ]]; then
        _msg clone_settings_usage
        return 1
    fi
    # `--from` with nothing after it is a mistake, not a request for the
    # standard account. The Rust side refuses both forms too: clap rejects a
    # bare `--from`, and `--from=` reaches `validate_name("")`, which says
    # no.
    if (( from_given )) && [[ -z "$from" ]]; then
        _msg name_invalid
        return 1
    fi
    if [[ "$name" == "default" ]]; then
        _msg reserved_name "$name"
        return 1
    fi
    _claude_validate_name "$name" || return 1
    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ ! -d "$acc_dir" ]]; then
        _msg login_not_found "$name"
        return 1
    fi

    # Where to copy from. No --from, or `default`, is the standard account —
    # which lives at ~/.claude, outside the switch dir, so it is never
    # `accounts/default`. Any other name is a managed account, checked the
    # way every other account argument is, plus one check of its own:
    # seeding an account from itself is a typo, not a no-op worth running.
    local source
    if [[ -z "$from" || "$from" == "default" ]]; then
        source="$HOME/.claude"
    else
        _claude_validate_name "$from" || return 1
        if [[ "$from" == "$name" ]]; then
            _msg clone_settings_same_account "$name"
            return 1
        fi
        source="$CLAUDE_SWITCH_ACCOUNTS_DIR/$from"
        if [[ ! -d "$source" ]]; then
            _msg login_not_found "$from"
            return 1
        fi
    fi

    _claude_acc_seed_from "$source" "$acc_dir"
}

# Run claude under a specific account — one-shot, doesn't change links or
# the current shell's active account. `default` runs without
# CLAUDE_CONFIG_DIR (standard ~/.claude/).
_claude_acc_run() {
    local name="${1:-}"
    if [[ -z "$name" ]]; then
        _msg run_usage
        return 1
    fi
    shift

    # Any of these can override which identity claude actually uses
    # regardless of CLAUDE_CONFIG_DIR, if they leaked in from the parent
    # shell — strip them so `run <name>` can't be silently overridden.
    if [[ "$name" == "default" ]]; then
        # CLAUDE_ACC_RUN_DEFAULT tells claude-acc's own IDE wrapper (which
        # `claude` usually resolves to on PATH) not to re-derive
        # CLAUDE_CONFIG_DIR from $PWD — otherwise it would silently undo
        # this explicit default run inside a linked directory.
        (
            unset CLAUDE_CONFIG_DIR ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN \
                CLAUDE_CODE_OAUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK
            CLAUDE_ACC_RUN_DEFAULT=1 command claude "$@"
        )
        return $?
    fi

    _claude_validate_name "$name" || return 1

    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ ! -d "$acc_dir" ]]; then
        _msg run_not_found "$name"
        return 1
    fi

    # Forwarding an auth flow to another account must not take the standard
    # account's credentials with it — see _claude_acc_keychain_snapshot.
    # `rc`, not `status`: `status` is a read-only alias for `$?` in zsh.
    local guarded=0 rc=0
    _claude_acc_run_is_auth_flow "${1-}" "${2-}" && guarded=1
    if (( guarded )); then
        _claude_acc_keychain_snapshot
        _claude_acc_keychain_warn_unguarded
    fi

    (
        unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN \
            CLAUDE_CODE_OAUTH_TOKEN AWS_BEARER_TOKEN_BEDROCK
        CLAUDE_CONFIG_DIR="$acc_dir" command claude "$@"
    )
    rc=$?

    (( guarded )) && _claude_acc_keychain_restore
    return $rc
}

# Whether the arguments `run` forwards start one of Claude Code's own
# authentication flows — the ones that write or delete Keychain entries.
# `auth` takes login, logout, status and help (`claude auth --help`, 2.1.346);
# only the first two write, and `setup-token` is a top-level command.
#
# Matched against the first argument only, exactly as the Rust
# `starts_an_auth_flow` is, and for the same reason: options may precede the
# subcommand, and a scan of the whole list would fire on a prompt that merely
# mentions the word — whose restore, at the end of a long session, would roll
# back a default login made meanwhile in another terminal.
_claude_acc_run_is_auth_flow() {
    case "${1-}" in
        setup-token) return 0 ;;
        auth) [[ "${2-}" == "login" || "${2-}" == "logout" ]] && return 0 ;;
    esac
    return 1
}

# =============================================================
# Claude Desktop profiles
# =============================================================
# The desktop app is Electron, so it honours Chromium's --user-data-dir.
# Pointing it at a directory of our own gives a fully isolated app profile —
# the same move this tool makes for the CLI with CLAUDE_CONFIG_DIR. Unlike CLI
# accounts these run side by side: the app takes no single-instance lock.

_claude_acc_desktop_app() {
    if [[ -n "${CLAUDE_ACC_DESKTOP_APP:-}" ]]; then
        # A set-but-wrong override resolves to nothing rather than falling
        # back, so a typo is visible instead of silently opening the app the
        # override meant to replace.
        [[ -e "${CLAUDE_ACC_DESKTOP_APP}" ]] && echo "${CLAUDE_ACC_DESKTOP_APP}"
        return
    fi
    local candidate
    for candidate in "/Applications/Claude.app" "$HOME/Applications/Claude.app"; do
        if [[ -e "$candidate" ]]; then
            echo "$candidate"
            return
        fi
    done
}

_claude_acc_desktop_launch() {
    local app="$1" profile="$2"
    # -n starts a new process instead of activating the running one;
    # everything after --args is handed to the app itself.
    open -n -a "$app" --args "--user-data-dir=$profile" || {
        _msg desktop_launch_failed
        return 1
    }
}

# Only the presence of a credential is checked, not its validity. The pre-V2
# key survives the migration as an empty string, hence the non-empty match.
_claude_acc_desktop_signed_in() {
    local profile="$1"
    # Claude Desktop pretty-prints config.json, so the value sits a space
    # away from its key — `"oauth:tokenCacheV2": "djEw…"`. The pattern used
    # to demand a quote immediately after the colon and so matched nothing
    # on any real profile (#118). `"[^"]` still keeps the empty placeholder
    # the V2 migration leaves behind from counting as a token, matching what
    # `desktop::is_signed_in` decides on the Rust side.
    grep -qE '"oauth:tokenCache(V2)?"[[:space:]]*:[[:space:]]*"[^"]' \
        "$profile/config.json" 2>/dev/null
}

# The account uuid sits in plaintext in config.json — enough to tell two
# profiles apart without touching the keychain. The email needs the token
# decrypted, which is Rust-only; see desktop_usage_rust.
# accountUuid<TAB>email for every account this tool manages, from each config
# dir's own .claude.json. A Desktop profile records the uuid it signed in as
# but not the email; the CLI side has both, so matching them names the
# profile without a keychain prompt or a network call.
_claude_acc_cli_identities() {
    local acc line
    for acc in ${(f)"$(_claude_acc_account_names)"} default; do
        line=$(_claude_acc_local_identity "$(_claude_acc_lock_paths "$acc" | tail -1)") || continue
        [[ "${line#*$'\t'}" == "" ]] || print -r -- "$line"
    done
}

# "  <email>" when the profile's account is one of ours, "  uuid…" when it is
# not, empty when the profile records no account at all. Compared
# case-insensitively: two programs write those two files, and nothing
# promises they agree on case.
_claude_acc_desktop_uuid() {
    local profile="$1" uuid line
    [[ -f "$profile/config.json" ]] || return
    command -v jq >/dev/null 2>&1 || return
    uuid=$(jq -r '.lastKnownAccountUuid // empty' "$profile/config.json" 2>/dev/null)
    [[ -n "$uuid" ]] || return
    for line in ${(f)"$(_claude_acc_cli_identities)"}; do
        if [[ "${(L)line%%$'\t'*}" == "${(L)uuid}" ]]; then
            echo "  <${line#*$'\t'}>"
            return
        fi
    done
    echo "  ${uuid:0:8}…"
}

# Signing in only works with no other Claude open: the claude:// callback
# that finishes it goes to whichever instance is registered for the scheme.
# Every Chromium child carries --type=, which is what separates the app from
# its helpers — the executable paths don't.
_claude_acc_desktop_signin_possible() {
    local force="$1" line pid rest exe profile
    local -a running lines
    lines=(${(f)"$(ps -ax -o pid=,command=)"})
    for line in "${lines[@]}"; do
        # `read` does the leading-whitespace trimming, so nothing here needs
        # extended glob — which is off in a bare shell and can't be relied on.
        read -r pid rest <<< "$line"
        # The first token must be the app's executable: matching the line
        # anywhere would count any process that merely names the path. The
        # helpers live at ".../Frameworks/Claude Helper.app/...", whose first
        # token stops at that space, and every one of them carries --type=.
        exe="${rest%% *}"
        [[ "$exe" == */Contents/MacOS/Claude ]] || continue
        [[ "$rest" == *--type=* ]] && continue
        running+=("$pid $rest")
    done
    (( ${#running} == 0 )) && return 0
    if [[ "$force" == true ]]; then
        _msg desktop_signin_forced
        return 0
    fi
    _msg desktop_quit_first
    for line in "${running[@]}"; do
        read -r pid rest <<< "$line"
        if [[ "$rest" == *--user-data-dir=* ]]; then
            profile="${rest##*--user-data-dir=}"
            profile="${${profile%% *}:t}"
        else
            profile="$CLAUDE_DESKTOP_STANDARD_LABEL"
        fi
        _msg desktop_running_instance "$pid" "$profile"
    done
    _msg desktop_quit_first_hint
    return 1
}

_claude_acc_desktop_name_ok() {
    local name="$1"
    if [[ -z "$name" ]]; then
        _msg desktop_usage
        return 1
    fi
    if [[ "$name" == "default" ]]; then
        _msg desktop_no_default
        return 1
    fi
    _claude_validate_name "$name"
}

_claude_acc_desktop_add() {
    local seed_flag=0 force=false name=""
    while (( $# > 0 )); do
        case "$1" in
            -s|--seed) seed_flag=1; shift ;;
            --force)   force=true; shift ;;
            *)         name="$1"; shift ;;
        esac
    done
    _claude_acc_desktop_name_ok "$name" || return 1

    local profile="$CLAUDE_SWITCH_DESKTOP_DIR/$name"
    if [[ -d "$profile" ]]; then
        _msg desktop_exists "$name"
        return 1
    fi

    # Checked before the directory is created, so a refusal leaves nothing
    # half-made behind.
    _claude_acc_desktop_signin_possible "$force" || return 1

    local app
    app=$(_claude_acc_desktop_app)
    if [[ -z "$app" ]]; then
        _msg desktop_app_not_found
        return 1
    fi

    mkdir -p "$profile" || return 1
    _msg desktop_created "$name"
    # A fresh profile has no config, so nothing can be overwritten — and a
    # failed seed is not a reason to withhold the profile itself.
    (( seed_flag )) && _claude_acc_desktop_seed "$profile" "" false
    _msg desktop_signin_hint
    _msg desktop_disk_note
    _msg desktop_disk_hint "$name"
    _claude_acc_desktop_launch "$app" "$profile" || return 1
    echo ""
    _msg desktop_hint_run "$name"
}

_claude_acc_desktop_list() {
    local profiles=("$CLAUDE_SWITCH_DESKTOP_DIR"/*(N/:t))
    if [[ ${#profiles} -eq 0 ]]; then
        _msg desktop_list_empty
        return
    fi

    _msg desktop_list_header
    local name state
    for name in "${profiles[@]}"; do
        if _claude_acc_desktop_signed_in "$CLAUDE_SWITCH_DESKTOP_DIR/$name"; then
            state=$(_msg desktop_signed_in)
        else
            state=$(_msg desktop_signed_out)
        fi
        echo "    $name$(_claude_acc_desktop_uuid "$CLAUDE_SWITCH_DESKTOP_DIR/$name")  $state"
    done

    # The app's own profile, so the list reads as the full picture rather
    # than only the part this tool created.
    if [[ -d "$HOME/Library/Application Support/Claude" ]]; then
        echo "    ~/Library/…/Claude/  $(_msg desktop_standard)"
    fi
}

_claude_acc_desktop_run() {
    local force=false name=""
    while (( $# > 0 )); do
        case "$1" in
            --force) force=true; shift ;;
            *)       name="$1"; shift ;;
        esac
    done
    _claude_acc_desktop_name_ok "$name" || return 1

    local profile="$CLAUDE_SWITCH_DESKTOP_DIR/$name"
    if [[ ! -d "$profile" ]]; then
        _msg desktop_not_found "$name" "$name"
        return 1
    fi

    # A profile with no credential is about to be signed in, whether or not
    # the user thinks of it that way. One already signed in needs no clear
    # field — instances coexist fine after that.
    if ! _claude_acc_desktop_signed_in "$profile"; then
        _claude_acc_desktop_signin_possible "$force" || return 1
    fi

    local app
    app=$(_claude_acc_desktop_app)
    if [[ -z "$app" ]]; then
        _msg desktop_app_not_found
        return 1
    fi

    _msg desktop_launching "$name"
    _claude_acc_desktop_launch "$app" "$profile"
}

_claude_acc_desktop_remove() {
    local force=false
    if [[ "${1:-}" == "-f" || "${1:-}" == "--force" ]]; then
        force=true
        shift
    fi

    local name="$1"
    _claude_acc_desktop_name_ok "$name" || return 1

    local profile="$CLAUDE_SWITCH_DESKTOP_DIR/$name"
    if [[ ! -d "$profile" ]]; then
        _msg desktop_not_found "$name" "$name"
        return 1
    fi

    if [[ "$force" != true ]]; then
        _msg desktop_remove_warn "$name"
        printf "$(_msg desktop_remove_confirm "$name")"
        local reply
        read -r reply
        if [[ "$reply" != [yYдД]* ]]; then
            _msg desktop_remove_cancelled
            return 1
        fi
    fi

    rm -rf "$profile"
    _msg desktop_removed "$name"
}

# --- Seed a profile's MCP servers / preferences ---
# The file lives inside the user-data dir, so a new profile starts without
# one. Copying is via a staging file so an interrupted copy can't leave the
# destination holding half a config; cp preserves the source mode, which
# matters because the file can hold MCP credentials and is 0600.
CLAUDE_DESKTOP_CONFIG_FILE="claude_desktop_config.json"
CLAUDE_DESKTOP_STANDARD_LABEL="~/Library/…/Claude/"

_claude_acc_desktop_seed() {
    local profile="$1" from="$2" force="$3"
    local source label

    if [[ -n "$from" ]]; then
        _claude_acc_desktop_name_ok "$from" || return 1
        source="$CLAUDE_SWITCH_DESKTOP_DIR/$from"
        if [[ ! -d "$source" ]]; then
            _msg desktop_not_found "$from" "$from"
            return 1
        fi
        label="$from"
    else
        source="$HOME/Library/Application Support/Claude"
        label="$CLAUDE_DESKTOP_STANDARD_LABEL"
    fi

    if [[ ! -f "$source/$CLAUDE_DESKTOP_CONFIG_FILE" ]]; then
        _msg desktop_clone_no_source "$label"
        return 1
    fi
    if [[ -f "$profile/$CLAUDE_DESKTOP_CONFIG_FILE" && "$force" != true ]]; then
        _msg desktop_clone_keep
        return 1
    fi

    local staged="$profile/$CLAUDE_DESKTOP_CONFIG_FILE.part"
    rm -f "$staged"
    if ! cp -p "$source/$CLAUDE_DESKTOP_CONFIG_FILE" "$staged"; then
        _msg desktop_clone_failed
        return 1
    fi
    mv -f "$staged" "$profile/$CLAUDE_DESKTOP_CONFIG_FILE" || {
        _msg desktop_clone_failed
        return 1
    }
    _msg desktop_clone_done "$label"
    _msg desktop_clone_auth_note
}

_claude_acc_desktop_clone_config() {
    local from="" force=false
    local -a rest
    while (( $# > 0 )); do
        case "$1" in
            # Shift the flag, then its value only if there is one. A bare
            # `shift 2` here could not shift at all when the value was
            # missing, so `while (( $# > 0 ))` span forever eating memory.
            --from)        from="${2:-}"; shift; (( $# )) && shift ;;
            -f|--force)    force=true; shift ;;
            *)             rest+=("$1"); shift ;;
        esac
    done

    local name="${rest[1]:-}"
    _claude_acc_desktop_name_ok "$name" || return 1

    local profile="$CLAUDE_SWITCH_DESKTOP_DIR/$name"
    if [[ ! -d "$profile" ]]; then
        _msg desktop_not_found "$name" "$name"
        return 1
    fi
    _claude_acc_desktop_seed "$profile" "$from" "$force"
}

# --- Share the downloaded runtime between profiles ---
# Most of a profile's weight is components the app downloads and then only
# reads: ~10 GB of Cowork sandbox images plus the embedded Claude Code and its
# VM. APFS clones them copy-on-write, so a second profile's copy costs nothing
# until it diverges — safer than sharing one file between two live VMs.
# Per-VM identity (macAddress, machineIdentifier, sessiondata) is deliberately
# left behind; the app makes its own. Live caches are never cloned.
CLAUDE_DESKTOP_BUNDLE="vm_bundles/claudevm.bundle"
typeset -ga CLAUDE_DESKTOP_BUNDLE_FILES CLAUDE_DESKTOP_VERSIONED_ROOTS
CLAUDE_DESKTOP_BUNDLE_FILES=(
    rootfs.img vmlinuz initrd initrd-micro initrd-micro.zst
    .rootfs.img.origin .vmlinuz.origin .initrd.origin
    .initrd-micro.origin .initrd-micro.zst.origin
)
CLAUDE_DESKTOP_VERSIONED_ROOTS=(claude-code claude-code-vm)

# Paths, relative to a profile, that are worth cloning.
_claude_acc_desktop_runtime_items() {
    local profile="$1" f root entry
    for f in "${CLAUDE_DESKTOP_BUNDLE_FILES[@]}"; do
        [[ -f "$profile/$CLAUDE_DESKTOP_BUNDLE/$f" ]] && echo "$CLAUDE_DESKTOP_BUNDLE/$f"
    done
    for root in "${CLAUDE_DESKTOP_VERSIONED_ROOTS[@]}"; do
        [[ -d "$profile/$root" ]] || continue
        for entry in "$profile/$root"/*(ND); do
            [[ "${entry:t}" == ".DS_Store" ]] && continue
            echo "$root/${entry:t}"
        done
    done
}

_claude_acc_desktop_clone_runtime() {
    local from="" force=false
    local -a rest
    while (( $# > 0 )); do
        case "$1" in
            --from)     from="${2:-}"; shift; (( $# )) && shift ;;
            -f|--force) force=true; shift ;;
            *)          rest+=("$1"); shift ;;
        esac
    done

    local name="${rest[1]:-}"
    _claude_acc_desktop_name_ok "$name" || return 1

    local profile="$CLAUDE_SWITCH_DESKTOP_DIR/$name"
    if [[ ! -d "$profile" ]]; then
        _msg desktop_not_found "$name" "$name"
        return 1
    fi

    local source label
    if [[ -n "$from" ]]; then
        _claude_acc_desktop_name_ok "$from" || return 1
        source="$CLAUDE_SWITCH_DESKTOP_DIR/$from"
        if [[ ! -d "$source" ]]; then
            _msg desktop_not_found "$from" "$from"
            return 1
        fi
        label="$from"
    else
        source="$HOME/Library/Application Support/Claude"
        label="$CLAUDE_DESKTOP_STANDARD_LABEL"
    fi

    local -a items dest_items
    items=(${(f)"$(_claude_acc_desktop_runtime_items "$source")"})
    dest_items=(${(f)"$(_claude_acc_desktop_runtime_items "$profile")"})
    if (( ${#items} == 0 )); then
        _msg desktop_runtime_no_source "$label"
        return 1
    fi
    if (( ${#dest_items} > 0 )) && [[ "$force" != true ]]; then
        _msg desktop_runtime_keep
        return 1
    fi
    # clonefile can't cross filesystems, and cp -c silently falls back to a
    # real copy there — 10 GB spent to save 10 GB.
    local src_dev dst_dev probe="$profile"
    while [[ ! -e "$probe" && -n "$probe" ]]; do probe="${probe:h}"; done
    src_dev=$(stat -f '%d' "$source" 2>/dev/null)
    dst_dev=$(stat -f '%d' "$probe" 2>/dev/null)
    if [[ -z "$src_dev" || -z "$dst_dev" || "$src_dev" != "$dst_dev" ]]; then
        _msg desktop_runtime_would_copy
        return 1
    fi

    local rel dest n=0
    for rel in "${items[@]}"; do
        dest="$profile/$rel"
        mkdir -p "${dest:h}" || return 1
        # cp -R copies *into* an existing directory, which on a re-clone
        # would nest one version inside another.
        [[ -d "$dest" ]] && rm -rf "$dest"
        if ! /bin/cp -cR "$source/$rel" "$dest" 2>/dev/null; then
            rm -rf "$dest"
            _msg desktop_runtime_failed
            return 1
        fi
        (( n++ ))
    done
    _msg desktop_runtime_cloned "$n" "$label"
    _msg desktop_runtime_unverified
}

_claude_acc_desktop() {
    local action="${1:-}"
    shift 2>/dev/null

    case "$action" in
        add)          _claude_acc_desktop_add "$@" ;;
        usage)        _msg desktop_usage_rust; return 1 ;;
        clone-config) _claude_acc_desktop_clone_config "$@" ;;
        clone-runtime) _claude_acc_desktop_clone_runtime "$@" ;;
        list)         _claude_acc_desktop_list ;;
        run)          _claude_acc_desktop_run "$@" ;;
        remove)       _claude_acc_desktop_remove "$@" ;;
        *)            _msg desktop_usage; return 1 ;;
    esac
}

# --- Identity audit (Phase 1: passive, read-only) ---
# Reads each account's OAuth token from macOS Keychain (with .credentials.json
# fallback), calls /api/oauth/profile, prints email + UUID. Doesn't change
# anything. Requires: security, curl, jq, shasum.

# The pre-2.1 unscoped Keychain service name. Claude Code 2.1+ scopes
# credentials per config dir, but keeps this bare entry for the standard
# ~/.claude account, which runs with no CLAUDE_CONFIG_DIR and therefore has
# no hash to scope by. Mirrors LEGACY_KEYCHAIN_SERVICE in src/identity.rs.
CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE="Claude Code-credentials"

# Whether a missed scoped lookup for this dir should retry the bare service.
# Only the standard account: a managed account falling back to the shared
# entry could report *another* account's identity as its own, which is worse
# than reporting no token at all.
_claude_acc_legacy_keychain_ok() {
    [[ "$1" == "$(_claude_acc_default_token_dir)" ]]
}

# NFC-normalise a path, the way Claude Code does before hashing it.
#
# ASCII is already NFC — overwhelmingly the common case — so it is echoed
# untouched and perl is never started. Beyond ASCII we need real NFC:
# /usr/bin/perl ships with macOS and Unicode::Normalize is a core module, so
# this costs nothing to depend on. If it is somehow unavailable the raw path
# is used, which is what this did everywhere before.
_claude_acc_nfc() {
    local s="$1"
    # Plain `[[ $s == [[:ascii:]]## ]]` needs EXTENDED_GLOB, which this script
    # does not set and must not turn on for its callers.
    if [[ -z "${s//[[:ascii:]]/}" ]]; then
        printf '%s' "$s"
        return 0
    fi
    # The argument arrives as bytes, so it must be decoded before NFC and
    # re-encoded after. Without that, perl treats UTF-8 as Latin-1, NFC does
    # nothing, and the output is double-encoded — a hash that matches neither
    # spelling of the path.
    perl -MEncode -MUnicode::Normalize \
        -e 'print Encode::encode_utf8(NFC(Encode::decode_utf8($ARGV[0])))' \
        -- "$s" 2>/dev/null || printf '%s' "$s"
}

# The macOS Keychain service name Claude Code stores the token under for a
# config dir. Mirrors keychain_service() in src/identity.rs, including both
# rules that are easy to miss:
#
#   - CLAUDE_SECURESTORAGE_CONFIG_DIR relocates credential storage
#     independently of CLAUDE_CONFIG_DIR, and when set it is what gets hashed.
#     Set to the empty string it drops the suffix entirely, so credentials go
#     to the bare legacy name whatever config dir is in play.
#   - the path is NFC-normalised before hashing, so a decomposed and a
#     composed spelling of one directory give one name rather than two.
_claude_acc_keychain_service() {
    local dir="$1" hash
    if [[ -n "${CLAUDE_SECURESTORAGE_CONFIG_DIR+set}" ]]; then
        [[ -z "$CLAUDE_SECURESTORAGE_CONFIG_DIR" ]] && {
            printf '%s' "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE"
            return 0
        }
        dir="$CLAUDE_SECURESTORAGE_CONFIG_DIR"
    fi
    hash=$(_claude_acc_nfc "$dir" | shasum -a 256 2>/dev/null | cut -c1-8)
    [[ -z "$hash" ]] && return 1
    printf '%s-%s' "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE" "$hash"
}

_claude_acc_keychain_token() {
    local service="$1" blob
    blob=$(security find-generic-password -s "$service" -a "$(id -un)" -w 2>/dev/null)
    [[ -z "$blob" ]] && return 1
    printf '%s' "$blob" | jq -r '.claudeAiOauth.accessToken // empty' 2>/dev/null
}

_claude_acc_token() {
    local acc_dir="$1" service token
    service=$(_claude_acc_keychain_service "$acc_dir") || return 1

    token=$(_claude_acc_keychain_token "$service")
    if [[ -n "$token" ]]; then
        printf '%s' "$token"
        return 0
    fi

    if _claude_acc_legacy_keychain_ok "$acc_dir"; then
        token=$(_claude_acc_keychain_token "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE")
        if [[ -n "$token" ]]; then
            printf '%s' "$token"
            return 0
        fi
    fi

    jq -r '.claudeAiOauth.accessToken // empty' "$acc_dir/.credentials.json" 2>/dev/null
}

# Echoes "<email>\t<uuid>\t<org>\t<plan>" or empty on failure. `plan` is a
# friendly tier label ("Max 20x" / "Pro" / "") derived from the boolean flags
# plus the multiplier in organization.rate_limit_tier — mirrors derive_plan()
# in the Rust src/identity.rs.
_claude_acc_identity() {
    local token="$1"
    [[ -z "$token" ]] && return 1
    curl -sf --max-time 5 \
        -H "Authorization: Bearer $token" \
        -H "anthropic-beta: oauth-2025-04-20" \
        https://api.anthropic.com/api/oauth/profile 2>/dev/null \
        | jq -r '
            (.account.has_claude_max // false) as $max
            | (.account.has_claude_pro // false) as $pro
            | (.organization.rate_limit_tier // "") as $tier
            | (($tier | [scan("[0-9]+x")][0]) // "") as $mult
            | (if $max then ("Max" + (if $mult != "" then " " + $mult else "" end))
               elif $pro then "Pro" else "" end) as $plan
            | "\(.account.email // "<unknown>")\t\(.account.uuid // "<unknown>")\t\(.organization.name // "")\t\($plan)"
          ' 2>/dev/null
}

# sha256(token)[0:16] — used as cache invalidation signal.
_claude_acc_token_hash() {
    local token="$1"
    [[ -z "$token" ]] && return 1
    printf '%s' "$token" | shasum -a 256 2>/dev/null | cut -c1-16
}

_claude_acc_cache_path() {
    echo "$1/.account-info.json"
}

# Cache for the unmanaged ~/.claude/ ("standard / default") config dir.
# Lives in our switch dir, never inside ~/.claude/ itself.
_claude_acc_default_cache_path() {
    echo "$CLAUDE_SWITCH_DIR/default.account-info.json"
}

_claude_acc_default_token_dir() {
    echo "$HOME/.claude"
}

_claude_acc_write_cache() {
    local cache="$1" email="$2" uuid="$3" org="$4" token="$5" plan="$6"
    local now hash
    now=$(date +%s)
    hash=$(_claude_acc_token_hash "$token")
    jq -n \
        --arg email "$email" \
        --arg uuid "$uuid" \
        --arg org "$org" \
        --argjson fetched_at "$now" \
        --arg token_hash "$hash" \
        --arg plan "$plan" \
        '{email:$email, uuid:$uuid, org:$org, fetched_at:$fetched_at, token_hash:$token_hash, plan:$plan}' \
        > "$cache" 2>/dev/null
}

_claude_acc_cache_plan() {
    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$1"
    jq -r '.plan // empty' "$(_claude_acc_cache_path "$acc_dir")" 2>/dev/null
}

_claude_acc_cache_email() {
    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$1"
    jq -r '.email // empty' "$(_claude_acc_cache_path "$acc_dir")" 2>/dev/null
}

# Echoes seconds elapsed since cache write, or empty if no/invalid cache.
_claude_acc_cache_age() {
    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$1"
    local fetched now
    fetched=$(jq -r '.fetched_at // empty' "$(_claude_acc_cache_path "$acc_dir")" 2>/dev/null)
    [[ -z "$fetched" || "$fetched" == "null" ]] && return 1
    now=$(date +%s)
    (( fetched > now )) && return 1
    echo $(( now - fetched ))
}

# Prints " *" when current keychain token differs from the one cached at
# last `doctor` run. Empty otherwise (including: no cache, no current
# token, no token_hash field — i.e. when we can't compare safely).
_claude_acc_cache_drift_marker() {
    local acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$1"
    local cached current
    cached=$(jq -r '.token_hash // empty' "$(_claude_acc_cache_path "$acc_dir")" 2>/dev/null)
    [[ -z "$cached" || "$cached" == "null" ]] && return 0
    current=$(_claude_acc_token_hash "$(_claude_acc_token "$acc_dir")")
    [[ -z "$current" ]] && return 0
    [[ "$cached" != "$current" ]] && printf ' *'
}

# Format a seconds count like 0/45/3600/86400 → "just now"/"45m ago"/"1h ago"/"1d ago".
# Locale follows _claude_acc_lang.
_claude_acc_relative_time() {
    local secs="$1" lang n unit
    lang=$(_claude_acc_lang)
    if (( secs < 60 )); then
        [[ "$lang" == "ru" ]] && echo "только что" || echo "just now"
        return
    fi
    if   (( secs < 3600 ));     then n=$(( secs / 60 ));      [[ "$lang" == "ru" ]] && unit="м"   || unit="m"
    elif (( secs < 86400 ));    then n=$(( secs / 3600 ));    [[ "$lang" == "ru" ]] && unit="ч"   || unit="h"
    elif (( secs < 604800 ));   then n=$(( secs / 86400 ));   [[ "$lang" == "ru" ]] && unit="д"   || unit="d"
    elif (( secs < 2592000 ));  then n=$(( secs / 604800 ));  [[ "$lang" == "ru" ]] && unit="н"   || unit="w"
    elif (( secs < 31536000 )); then n=$(( secs / 2592000 )); [[ "$lang" == "ru" ]] && unit="мес" || unit="mo"
    else                             n=$(( secs / 31536000 ));[[ "$lang" == "ru" ]] && unit="г"   || unit="y"
    fi
    if [[ "$lang" == "ru" ]]; then echo "${n}${unit} назад"; else echo "${n}${unit} ago"; fi
}

_claude_acc_default_email() {
    jq -r '.email // empty' "$(_claude_acc_default_cache_path)" 2>/dev/null
}

_claude_acc_default_plan() {
    jq -r '.plan // empty' "$(_claude_acc_default_cache_path)" 2>/dev/null
}

_claude_acc_default_drift_marker() {
    local cached current
    cached=$(jq -r '.token_hash // empty' "$(_claude_acc_default_cache_path)" 2>/dev/null)
    [[ -z "$cached" || "$cached" == "null" ]] && return 0
    current=$(_claude_acc_token_hash "$(_claude_acc_token "$(_claude_acc_default_token_dir)")")
    [[ -z "$current" ]] && return 0
    [[ "$cached" != "$current" ]] && printf ' *'
}

# Suffix for the unmanaged ~/.claude/ row in `list`. Empty if no cache or
# no email; otherwise "  email  Max 20x  3d ago" with optional ` *` drift marker.
_claude_acc_default_suffix() {
    local cache email fetched now secs when drift plan plan_seg
    cache=$(_claude_acc_default_cache_path)
    [[ ! -f "$cache" ]] && return 0
    email=$(jq -r '.email // empty' "$cache" 2>/dev/null)
    [[ -z "$email" ]] && return 0
    fetched=$(jq -r '.fetched_at // empty' "$cache" 2>/dev/null)
    when=""
    if [[ -n "$fetched" && "$fetched" != "null" ]]; then
        now=$(date +%s)
        if (( fetched <= now )); then
            secs=$(( now - fetched ))
            when=$(_claude_acc_relative_time "$secs")
        fi
    fi
    plan=$(_claude_acc_default_plan)
    plan_seg=""
    [[ -n "$plan" ]] && plan_seg="  $plan"
    drift=$(_claude_acc_default_drift_marker)
    if [[ -n "$when" ]]; then
        printf '  %s%s  %s%s' "$email" "$plan_seg" "$when" "$drift"
    else
        printf '  %s%s%s' "$email" "$plan_seg" "$drift"
    fi
}

# Rendered "  email  Max 20x  3d ago" / "… *" / "" suffix for list/status.
_claude_acc_identity_suffix() {
    local name="$1" email when secs drift plan plan_seg
    email=$(_claude_acc_cache_email "$name")
    [[ -z "$email" ]] && return 0
    secs=$(_claude_acc_cache_age "$name")
    if [[ -n "$secs" ]]; then
        when=$(_claude_acc_relative_time "$secs")
    fi
    plan=$(_claude_acc_cache_plan "$name")
    plan_seg=""
    [[ -n "$plan" ]] && plan_seg="  $plan"
    drift=$(_claude_acc_cache_drift_marker "$name")
    if [[ -n "$when" ]]; then
        printf '  %s%s  %s%s' "$email" "$plan_seg" "$when" "$drift"
    else
        printf '  %s%s%s' "$email" "$plan_seg" "$drift"
    fi
}

# --- Usage (5-hour / 7-day rate-limit windows) ---
# Queries /api/oauth/usage per account and renders a bar + reset countdown for
# the five_hour and seven_day windows. Live-only (no cache) — usage is volatile.

# Format positive seconds as a short forward duration: "45m" / "2h 14m" /
# "5d 17h" / "<1m". Locale follows _claude_acc_lang. Mirror of the Rust
# forward_duration() in src/i18n.rs.
_claude_acc_forward_duration() {
    local secs="$1" lang n h m d
    lang=$(_claude_acc_lang)
    if (( secs < 60 )); then
        [[ "$lang" == "ru" ]] && echo "<1м" || echo "<1m"
        return
    fi
    if (( secs < 3600 )); then
        n=$(( secs / 60 ))
        [[ "$lang" == "ru" ]] && echo "${n}м" || echo "${n}m"
        return
    fi
    if (( secs < 86400 )); then
        h=$(( secs / 3600 )); m=$(( (secs % 3600) / 60 ))
        [[ "$lang" == "ru" ]] && echo "${h}ч ${m}м" || echo "${h}h ${m}m"
        return
    fi
    d=$(( secs / 86400 )); h=$(( (secs % 86400) / 3600 ))
    [[ "$lang" == "ru" ]] && echo "${d}д ${h}ч" || echo "${d}d ${h}h"
}

# Render a 20-cell "[████░░░░…]" bar for an integer 0–100 percentage.
_claude_acc_usage_bar() {
    local pct="$1" width=20 filled empty bar="" i
    (( pct < 0 )) && pct=0
    (( pct > 100 )) && pct=100
    filled=$(( (pct * width + 50) / 100 ))   # round(pct/100 * width)
    (( filled > width )) && filled=width
    empty=$(( width - filled ))
    for (( i = 0; i < filled; i++ )); do bar+="█"; done
    for (( i = 0; i < empty; i++ )); do bar+="░"; done
    printf '[%s]' "$bar"
}

# Fetch + parse usage for a token. Emits one TAB-separated line per non-null
# window: "<label>\t<pct>\t<remaining_secs>". remaining_secs is empty when the
# window has no scheduled reset. Empty output (rc 1) means offline / bad token.
_claude_acc_usage_fetch() {
    local token="$1" json now
    [[ -z "$token" ]] && return 1
    json=$(curl -sf --max-time 5 \
        -H "Authorization: Bearer $token" \
        -H "anthropic-beta: oauth-2025-04-20" \
        https://api.anthropic.com/api/oauth/usage 2>/dev/null) || return 1
    [[ -z "$json" ]] && return 1
    now=$(date +%s)
    printf '%s' "$json" | jq -r --argjson now "$now" '
        def remain(w):
            if (w == null) or (w.resets_at == null) then ""
            else ((w.resets_at
                   | sub("\\.[0-9]+"; "")
                   | sub("Z$"; "")
                   | sub("[+-][0-9]{2}:[0-9]{2}$"; "")
                   | strptime("%Y-%m-%dT%H:%M:%S") | mktime) - $now)
            end;
        def util(w): (w.utilization // 0 | round);
        def line(name; w):
            if w == null then empty
            else "\(name)\t\(util(w))\t\(remain(w))" end;
        line("5h"; .five_hour), line("7d"; .seven_day)
    ' 2>/dev/null
}

# Claude Code's own last usage reading for a config dir, and its age. Mirrors
# identity::cached_usage.
#
# Claude Code caches what it fetched in `cachedUsageUtilization` — the same body
# the API returns, under `utilization`, plus the moment it was taken. Reading it
# costs a local JSON parse: no token, no keychain, no network. That is the
# point, since this is reached only once the network has already failed.
#
# Prints the age in seconds on the first line, then one "key<TAB>pct<TAB>remain"
# line per window — the same shape `_claude_acc_usage_fetch` prints, so the
# renderer treats both alike. Exit 1 when there is nothing usable.
#
# The reading is refused unless it belongs to the account signed in there.
# Claude Code stamps it with `accountUuid` and discards it itself on a
# mismatch; a config dir since logged in as someone else would otherwise
# report another identity's spend as its own.
_claude_acc_usage_cached() {
    local f="$1" now out
    [[ -f "$f" ]] || return 1
    now=$(date +%s)
    out=$(jq -r --argjson now "$now" '
        def remain(w):
            if (w == null) or (w.resets_at == null) then ""
            else ((w.resets_at
                   | sub("\\.[0-9]+"; "")
                   | sub("Z$"; "")
                   | sub("[+-][0-9]{2}:[0-9]{2}$"; "")
                   | strptime("%Y-%m-%dT%H:%M:%S") | mktime) - $now)
            end;
        def util(w): (w.utilization // 0 | round);
        def line(name; w):
            if w == null then empty
            else "\(name)\t\(util(w))\t\(remain(w))" end;

        .cachedUsageUtilization as $c
        | select($c != null)
        | select(($c.accountUuid // null) == (.oauthAccount.accountUuid // null))
        | select(($c.fetchedAtMs // null) != null)
        | $c.utilization as $u
        | select(($u.five_hour // null) != null or ($u.seven_day // null) != null)
        | ((($now - ($c.fetchedAtMs / 1000)) | if . < 0 then 0 else . end | floor) | tostring),
          line("5h"; $u.five_hour),
          line("7d"; $u.seven_day)
    ' "$f" 2>/dev/null) || return 1
    [[ -z "$out" ]] && return 1
    print -r -- "$out"
}

# Print the per-window lines for one token dir (managed account or ~/.claude/).
# `acc_name` is the name `_claude_acc_config_json` takes — "default" for the
# standard account, whose config file sits beside ~/.claude/ rather than in it.
_claude_acc_usage_render() {
    local token_dir="$1" name="$2" acc_name="$3"
    local token out key pct remain reset bar cached age
    token=$(_claude_acc_token "$token_dir")
    if [[ -z "$token" ]]; then
        printf "      %s\n" "$(_msg doctor_no_token "$name")"
        return
    fi
    out=$(_claude_acc_usage_fetch "$token")
    if [[ -z "$out" ]]; then
        # Live figures are what this command is for, so the cache is a last
        # resort and never a shortcut: only once the request has failed.
        cached=$(_claude_acc_usage_cached "$(_claude_acc_config_json "$acc_name")")
        if [[ -z "$cached" ]]; then
            printf "      %s\n" "$(_msg doctor_offline)"
            return
        fi
        age="${cached%%$'\n'*}"
        out="${cached#*$'\n'}"
        printf "      %s\n" \
            "$(_msg usage_from_cache "$(_claude_acc_relative_time "$age")")"
        _claude_acc_usage_lines "$out" 1
        return
    fi
    _claude_acc_usage_lines "$out" 0
}

# Render "key<TAB>pct<TAB>remain" lines. With `stale` set, a window whose reset
# has already gone by gets no bar at all: Claude Code only measures while a
# session is running, so the figure it last wrote sits there unchanged across
# the reset — which is how a limit that has actually started over comes to look
# like one that is still full. A bar is read before any caveat beside it, so
# the honest thing is not to draw one.
_claude_acc_usage_lines() {
    local out="$1" stale="$2" key pct remain reset bar
    while IFS=$'\t' read -r key pct remain; do
        [[ -z "$key" ]] && continue
        if (( stale )) && [[ -n "$remain" ]] && (( remain <= 0 )); then
            printf "      %s  %s\n" "$key" "$(_msg usage_window_has_reset)"
            continue
        fi
        bar=$(_claude_acc_usage_bar "$pct")
        if [[ -z "$remain" ]]; then
            reset=""
        elif (( remain > 0 )); then
            reset=$(_msg usage_resets_in "$(_claude_acc_forward_duration "$remain")")
        else
            reset=$(_msg usage_available_now)
        fi
        printf "      %s  %s  %3d%%  %s\n" "$key" "$bar" "$pct" "$reset"
    done <<< "$out"
}

_claude_acc_usage() {
    local dep
    for dep in security curl jq shasum; do
        if ! command -v "$dep" >/dev/null 2>&1; then
            _msg usage_missing_dep "$dep"
            return 1
        fi
    done

    local default_acc
    default_acc=$(_claude_default_account)
    local accounts=(${(f)"$(_claude_acc_account_names)"})
    local standard_dir standard_present=0
    standard_dir=$(_claude_acc_default_token_dir)
    [[ -n "$(_claude_acc_token "$standard_dir")" ]] && standard_present=1

    if (( ${#accounts} == 0 && standard_present == 0 )); then
        _msg list_empty
        return 0
    fi

    _msg usage_header

    local acc marker email plan plan_seg
    for acc in "${accounts[@]}"; do
        marker=" "
        [[ "$acc" == "$default_acc" ]] && marker="★"
        email=$(_claude_acc_cache_email "$acc")
        plan=$(_claude_acc_cache_plan "$acc")
        plan_seg=""; [[ -n "$plan" ]] && plan_seg="  $plan"
        if [[ -n "$email" ]]; then
            printf "  %s %s  <%s>%s\n" "$marker" "$acc" "$email" "$plan_seg"
        else
            printf "  %s %s\n" "$marker" "$acc"
        fi
        _claude_acc_usage_render "$CLAUDE_SWITCH_ACCOUNTS_DIR/$acc" "$acc" "$acc"
    done

    if (( standard_present )); then
        email=$(_claude_acc_default_email)
        plan=$(_claude_acc_default_plan)
        plan_seg=""; [[ -n "$plan" ]] && plan_seg="  $plan"
        if [[ -n "$email" ]]; then
            printf "    ~/.claude/  <%s>%s  %s\n" "$email" "$plan_seg" "$(_msg list_standard)"
        else
            printf "    ~/.claude/  %s\n" "$(_msg list_standard)"
        fi
        _claude_acc_usage_render "$standard_dir" "~/.claude/" default
    fi
}

# Update the sourced claude-switch.sh in place from GitHub (master). The Rust
# CLI updates a versioned binary; the shell distribution is a single sourced
# file, so "update" just re-fetches the latest script and asks you to re-source.
_claude_acc_update() {
    command -v curl >/dev/null 2>&1 || { _msg update_missing_dep curl; return 1; }

    local script="$CLAUDE_SWITCH_SCRIPT"
    if [[ -z "$script" || ! -f "$script" ]]; then
        _msg update_script_unknown
        return 1
    fi

    local raw="https://raw.githubusercontent.com/Nemo-Illusionist/claude-code-account-switcher/master/claude-switch.sh"
    local tmp="${script}.new"

    _msg update_fetching
    if ! curl -fsSL --max-time 60 -H "User-Agent: claude-acc" -o "$tmp" "$raw"; then
        rm -f "$tmp"
        _msg update_download_failed
        return 1
    fi
    # Sanity-check the payload before overwriting the live script.
    if ! grep -q "Claude Code Account Switcher" "$tmp" 2>/dev/null; then
        rm -f "$tmp"
        _msg update_download_failed
        return 1
    fi

    mv "$tmp" "$script"
    _msg update_done "$script" "$script"
}

# Re-key the macOS Keychain OAuth entry from one config-dir path to another.
# Claude Code keys the token by the absolute config-dir path, so a copied/moved
# dir would otherwise lose its token. No-op (returns non-zero) off macOS or when
# there's no source entry — the plaintext .credentials.json fallback covers it.
_claude_acc_rekey_keychain() {
    local from="$1" to="$2" user fromservice toservice blob
    [[ "$(uname -s)" == "Darwin" ]] || return 1
    command -v security >/dev/null 2>&1 || return 1
    command -v shasum >/dev/null 2>&1 || return 1
    user=$(id -un)
    fromservice=$(_claude_acc_keychain_service "$from") || return 1
    toservice=$(_claude_acc_keychain_service "$to") || return 1
    blob=$(security find-generic-password -s "$fromservice" -a "$user" -w 2>/dev/null)
    # Importing ~/.claude is the case the scoped name alone can't serve: that
    # account runs with no CLAUDE_CONFIG_DIR, so its token lives under the bare
    # service and there may be no scoped entry at all. Same guard as
    # _claude_acc_token — a managed dir must never read the bare entry, which
    # belongs to whoever logged in last.
    if [[ -z "$blob" ]] && _claude_acc_legacy_keychain_ok "$from"; then
        blob=$(security find-generic-password -s "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE" -a "$user" -w 2>/dev/null)
    fi
    [[ -z "$blob" ]] && return 1
    security add-generic-password -U -s "$toservice" -a "$user" -w "$blob" 2>/dev/null
}

# Keychain entries an auth flow can write to whatever CLAUDE_CONFIG_DIR it was
# scoped to: the bare pre-2.1 service, and the standard ~/.claude account's own
# scoped entry. Both have been seen holding *different* tokens at once, so some
# login/refresh path writes one without the other following. Mirrors
# identity::side_effect_keychain_services in the Rust CLI.
_claude_acc_side_effect_services() {
    print -r -- "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE"
    local scoped
    scoped=$(_claude_acc_keychain_service "$(_claude_acc_default_token_dir)") || return 0
    [[ -n "$scoped" && "$scoped" != "$CLAUDE_ACC_LEGACY_KEYCHAIN_SERVICE" ]] &&
        print -r -- "$scoped"
    return 0
}

# Capture those entries before running an auth flow for a *different* account,
# so the collateral write can be undone. An entry that does not exist is
# recorded as such and deleted on restore rather than left alone — otherwise
# the flow's own new entry would survive as the standard account's.
#
# Empty counts as absent, matching identity::read_keychain_blob. No-op off
# macOS and without `security`, which leaves the restore a no-op too.
# Set when the snapshot could not be taken, so the caller can say the flow is
# running unprotected rather than leave the user to discover it.
#
# Ctrl-C between the snapshot and the restore leaves the captured blob in
# the interactive shell's memory until the next snapshot clears it. Not
# exported, and never restored once stale — every snapshot empties the array
# first — but worth knowing it is there.
typeset -g __claude_acc_keychain_unreadable=0
typeset -gA __claude_acc_keychain_snapshot
_claude_acc_keychain_snapshot() {
    __claude_acc_keychain_snapshot=()
    __claude_acc_keychain_unreadable=0
    [[ "$(uname -s)" == "Darwin" ]] || return 0
    # On macOS `security` missing is not "nothing to protect" but "cannot
    # protect", which is what the Rust side reports too.
    if ! command -v security >/dev/null 2>&1; then
        __claude_acc_keychain_unreadable=1
        return 0
    fi
    # CLAUDE_SECURESTORAGE_CONFIG_DIR points every config dir at a single
    # Keychain item (see _claude_acc_keychain_service), so the entry this
    # login is meant to write *is* the standard account's — restoring it
    # would throw the new credentials away. Leave the Keychain alone.
    [[ -n "${CLAUDE_SECURESTORAGE_CONFIG_DIR+set}" ]] && return 0
    local user service blob rc
    user=$(id -un)
    for service in ${(f)"$(_claude_acc_side_effect_services)"}; do
        [[ -n "$service" ]] || continue
        blob=$(security find-generic-password -s "$service" -a "$user" -w 2>/dev/null)
        rc=$?
        # 44 is errSecItemNotFound — the entry is genuinely not there. Any
        # other failure means the Keychain would not answer (locked, or the
        # access prompt denied), and recording that as "absent" would make
        # the restore *delete* a credential it never read.
        if (( rc != 0 && rc != 44 )); then
            __claude_acc_keychain_snapshot=()
            __claude_acc_keychain_unreadable=1
            return 0
        fi
        if [[ -n "$blob" ]]; then
            __claude_acc_keychain_snapshot[$service]="present:$blob"
        else
            __claude_acc_keychain_snapshot[$service]="absent:"
        fi
    done
}

# Warn once if the snapshot just taken is not one. Returns non-zero when
# there was nothing to warn about, so callers can use it as a condition.
_claude_acc_keychain_warn_unguarded() {
    (( __claude_acc_keychain_unreadable )) || return 1
    _msg keychain_guard_unreadable
    return 0
}

# Put the captured entries back, and say so if one of them would not go: the
# standard account is then holding whatever the auth flow wrote, and finding
# that out at the next `claude` start is worse than being told now.
_claude_acc_keychain_restore() {
    (( ${#__claude_acc_keychain_snapshot} )) || return 0
    local user service entry rc ok=1
    user=$(id -un)
    for service in ${(k)__claude_acc_keychain_snapshot}; do
        entry="${__claude_acc_keychain_snapshot[$service]}"
        if [[ "$entry" == present:* ]]; then
            # `-U`, or the real `security` exits 45 ("The specified item
            # already exists") and keeps the clobbered value.
            security add-generic-password -U -s "$service" -a "$user" \
                -w "${entry#present:}" 2>/dev/null || ok=0
        else
            security delete-generic-password -s "$service" -a "$user" >/dev/null 2>&1
            rc=$?
            # 44 is errSecItemNotFound: nothing to delete is the outcome
            # asked for, not a failure.
            (( rc == 0 || rc == 44 )) || ok=0
        fi
    done
    __claude_acc_keychain_snapshot=()
    (( ok )) || _msg keychain_restore_failed
    return 0
}

# Adopt an existing Claude config dir as a managed account without re-login.
_claude_acc_import() {
    local move=0 a
    local -a pos
    for a in "$@"; do
        if [[ "$a" == "--move" ]]; then move=1; else pos+=("$a"); fi
    done
    local name="${pos[1]:-}" source="${pos[2]:-}"
    if [[ -z "$name" || -z "$source" ]]; then _msg import_usage; return 1; fi
    if [[ "$name" == "default" ]]; then _msg reserved_name "$name"; return 1; fi
    _claude_validate_name "$name" || return 1

    # `:a` makes the path absolute WITHOUT resolving symlinks — Claude Code
    # keyed the Keychain token by the config-dir path as given (e.g. it never
    # resolves /tmp -> /private/tmp), so `:A` would compute a non-matching hash.
    local src="${source:a}"
    if [[ ! -d "$src" ]]; then _msg import_source_not_dir "$source"; return 1; fi
    local target="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name"
    if [[ -e "$target" ]]; then _msg add_exists "$name"; return 1; fi
    if [[ "$src" == "$CLAUDE_SWITCH_ACCOUNTS_DIR"/* ]]; then _msg import_source_managed; return 1; fi
    # Containment is compared on physical paths (`:A`), so another spelling of
    # the same directory cannot slip past. Holding the accounts dir means a
    # copy would land inside itself; moving a dir that holds ~/.claude takes
    # the standard account away from Claude Code.
    local real_src="${src:A}" real_accounts="${CLAUDE_SWITCH_ACCOUNTS_DIR:A}" real_standard="${HOME}/.claude"
    real_standard="${real_standard:A}"
    if [[ "$real_accounts" == "$real_src" || "$real_accounts" == "${real_src%/}"/* ]]; then
        _msg import_source_holds_accounts; return 1
    fi
    if (( move )) && [[ "$real_standard" == "$real_src" || "$real_standard" == "${real_src%/}"/* ]]; then
        _msg import_move_standard; return 1
    fi

    if (( move )); then
        mv "$src" "$target" 2>/dev/null || { _msg import_failed "mv"; return 1; }
    else
        cp -R "$src" "$target" 2>/dev/null || { rm -rf "$target"; _msg import_failed "cp"; return 1; }
    fi

    local rekeyed=0
    _claude_acc_rekey_keychain "$src" "$target" && rekeyed=1

    _msg import_done "$name" "$target"
    (( rekeyed )) && _msg import_rekeyed

    # Audit: confirm the imported dir resolves, and seed the doctor cache.
    local token identity email uuid org plan
    token=$(_claude_acc_token "$target")
    if [[ -z "$token" ]]; then _msg doctor_no_token "$name"; return 0; fi
    identity=$(_claude_acc_identity "$token")
    if [[ -z "$identity" ]]; then _msg doctor_offline; return 0; fi
    IFS=$'\t' read -r email uuid org plan <<< "$identity"
    _claude_acc_write_cache "$(_claude_acc_cache_path "$target")" "$email" "$uuid" "$org" "$token" "$plan"
    _msg import_verified "$email"
}

# Where an account's pin lives, and the config dir it describes.
#
# The standard account is the odd one out on both counts: its config dir is
# ~/.claude/, which belongs to Claude Code and which we only read, so its pin
# goes beside our own state instead — the same rule the doctor cache follows.
# And Claude Code writes its own record at `CLAUDE_CONFIG_DIR ?? $HOME`, so
# for the standard account that file sits next to ~/.claude/, not inside it.
_claude_acc_lock_paths() {
    local name="$1"
    if [[ "$name" == "default" ]]; then
        print -r -- "$CLAUDE_SWITCH_DIR/default.identity-lock.json"
        print -r -- "$HOME/.claude.json"
    else
        print -r -- "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name/.identity-lock.json"
        print -r -- "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name/.claude.json"
    fi
}

# The account Claude Code last signed a config dir in as, from its own file:
# a local JSON read, no keychain prompt and no network. Prints "uuid<TAB>email".
_claude_acc_local_identity() {
    local f="$1"
    [[ -f "$f" ]] || return 1
    local out
    out=$(jq -r '
        if (.oauthAccount.accountUuid // "") == "" then empty
        else "\(.oauthAccount.accountUuid)\t\(.oauthAccount.emailAddress // "")" end' \
        "$f" 2>/dev/null) || return 1
    [[ -z "$out" ]] && return 1
    print -r -- "$out"
}

# --- claude-acc chrome [<account>] [--on|--off] ---
# Claude Code keeps the Claude in Chrome switch per config dir, so a new
# account has the browser tools missing with nothing on screen to say why.
# Setting it used to need an interactive session — `/chrome` inside that
# account — which is the only thing in this tool's reach that did.
#
# The write is not ours: the flag lives in `.claude.json`, the file that also
# holds `oauthAccount`, so it goes through Claude Code's own hidden
# `edit-chrome-settings --json`, the way the VS Code extension does it —
# `{"enabledByDefault": <bool>}` on stdin, `CLAUDE_CONFIG_DIR` read as
# usual. Transcribed from Claude Code 2.1.332; `claude --help` does not list
# it, so a failure is passed through verbatim rather than interpreted.
#
# It refuses to run from inside a Claude Code session. That guard is Claude
# Code's own, keyed on CLAUDE_CODE_CHILD_SESSION, and is left alone.
# $1 is the config dir, or empty for the standard account — and for that one
# the variable is *removed*, not set to ~/.claude. Claude Code writes the
# file at `join(CLAUDE_CONFIG_DIR ?? homedir(), ".claude.json")`, so pointing
# it at the directory writes ~/.claude/.claude.json, which nothing reads,
# and the command would have reported success. Checked by running the
# subcommand both ways under a scratch HOME. `run default` and `login
# default` unset it for the same reason.
_claude_acc_chrome_set() {
    # `rc`, not `status`: in zsh `status` is a read-only alias for `$?`, and
    # assigning to it is an error that leaves the exit code unread.
    local dir="$1" on="$2" out rc
    if [[ -n "$dir" ]]; then
        out=$(printf '{"enabledByDefault":%s}\n' "$on" |
            CLAUDE_CONFIG_DIR="$dir" command claude edit-chrome-settings --json 2>&1)
    else
        # `unset` inside the command substitution, not `env -u`: `env` looks
        # up a *program* called `command`, which macOS happens to ship as a
        # /bin/sh wrapper and Linux does not — so `env -u … command claude`
        # would have failed with "No such file or directory" there, and the
        # standard account would never be written. The subshell the
        # substitution already creates is all the isolation needed.
        out=$(
            unset CLAUDE_CONFIG_DIR
            printf '{"enabledByDefault":%s}\n' "$on" |
                command claude edit-chrome-settings --json 2>&1
        )
    fi
    rc=$?
    if (( rc == 0 )); then
        print -r -- ""
        return 0
    fi
    print -r -- "$out"
    return 1
}

_claude_acc_chrome() {
    local name="" want=""
    local -a rest
    while (( $# > 0 )); do
        case "$1" in
            # Both at once is a mistake, not the last one winning — clap
            # refuses the combination on the Rust side.
            --on)  [[ "$want" == false ]] && { _msg chrome_usage; return 1 }
                   want=true; shift ;;
            --off) [[ "$want" == true ]] && { _msg chrome_usage; return 1 }
                   want=false; shift ;;
            *)     rest+=("$1"); shift ;;
        esac
    done
    if (( ${#rest} > 1 )); then
        _msg chrome_usage
        return 1
    fi
    name="${rest[1]:-}"

    if ! command -v claude >/dev/null 2>&1 && [[ -n "$want" ]]; then
        _msg chrome_claude_missing "not found in PATH"
        return 1
    fi

    # `write_dirs` is what the write is aimed at: the same directory for a
    # managed account, and empty for the standard one.
    local -a labels dirs write_dirs
    if [[ -n "$name" ]]; then
        if [[ "$name" == "default" ]]; then
            local std
            std=$(_claude_acc_default_token_dir)
            if [[ -z "$std" || ! -d "$std" ]]; then
                _msg chrome_no_standard
                return 1
            fi
            labels=("~/.claude/"); dirs=("$std"); write_dirs=("")
        else
            _claude_validate_name "$name" || return 1
            if [[ ! -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name" ]]; then
                _msg login_not_found "$name"
                return 1
            fi
            labels=("$name"); dirs=("$CLAUDE_SWITCH_ACCOUNTS_DIR/$name")
            write_dirs=("$CLAUDE_SWITCH_ACCOUNTS_DIR/$name")
        fi
    else
        local acc std
        for acc in ${(f)"$(_claude_acc_account_names)"}; do
            labels+=("$acc"); dirs+=("$CLAUDE_SWITCH_ACCOUNTS_DIR/$acc")
            write_dirs+=("$CLAUDE_SWITCH_ACCOUNTS_DIR/$acc")
        done
        std=$(_claude_acc_default_token_dir)
        [[ -n "$std" && -d "$std" ]] && {
            labels+=("~/.claude/"); dirs+=("$std"); write_dirs+=("")
        }
    fi

    if (( ${#labels} == 0 )); then
        _msg list_empty
        return 0
    fi

    local i cj state failed=0
    for (( i = 1; i <= ${#labels}; i++ )); do
        if [[ -z "$want" ]]; then
            # The same reader `doctor` reports from, and the same three
            # answers: a config dir Claude Code has never written is a new
            # account, not an account that said no.
            cj=$(_claude_acc_config_json_for "${dirs[$i]}")
            _claude_acc_chrome_enabled "$cj"
            case $? in
                0) state="on" ;;
                1) state="off" ;;
                *) state="unknown" ;;
            esac
            _msg chrome_state "${labels[$i]}" "$state"
        else
            local said
            if said=$(_claude_acc_chrome_set "${write_dirs[$i]}" "$want"); then
                _msg chrome_set "${labels[$i]}" "$([[ "$want" == true ]] && print -r -- on || print -r -- off)"
            else
                _msg chrome_refused "${labels[$i]}" "$said"
                failed=1
            fi
        fi
    done
    return $failed
}

# `.claude.json` for a config dir. The standard account's record sits beside
# ~/.claude rather than inside it, which is what `_claude_acc_config_json`
# knows by account name; this one answers for a directory.
_claude_acc_config_json_for() {
    local dir="$1"
    if [[ "$dir" == "$(_claude_acc_default_token_dir)" ]]; then
        print -r -- "$HOME/.claude.json"
    else
        print -r -- "$dir/.claude.json"
    fi
}

# Where Claude Code keeps its own config for an account — the second path
# `_claude_acc_lock_paths` reports, kept in one place so the standard
# account's odd location is decided once.
_claude_acc_config_json() {
    local paths
    paths=("${(@f)$(_claude_acc_lock_paths "$1")}")
    print -r -- "${paths[2]}"
}

# Whether Claude in Chrome is switched on for a config dir. Mirrors
# src/chrome.rs.
#
# Claude Code wires the claude-in-chrome MCP server per config dir, from
# `claudeInChromeDefaultEnabled` in that dir's own .claude.json. A value that
# is present but not `true` also takes the account off Claude Code's
# auto-enable path, which only fires when the key is absent — so such an
# account never offers to turn it on by itself, and the browser tools are
# just missing with nothing to say why.
#
# Exit 0 = on, 1 = off, 2 = no answer (no file yet, or it does not parse).
# A config dir Claude Code has never written is a brand-new account, not an
# account that said no, so it must not be reported as off.
_claude_acc_chrome_enabled() {
    local f="$1"
    [[ -f "$f" ]] || return 2
    local out
    out=$(jq -r 'if .claudeInChromeDefaultEnabled == true then "on" else "off" end' \
        "$f" 2>/dev/null) || return 2
    [[ -z "$out" ]] && return 2
    [[ "$out" == "on" ]] && return 0
    return 1
}

# Whether a config dir has ever met the Chrome extension: Claude Code caches
# that it found one installed, and records a device once one pairs. Either is
# evidence the feature is in use, which is what separates "off because you
# don't use this" from "off although you do". Exit 0 = seen.
_claude_acc_chrome_seen() {
    local f="$1"
    [[ -f "$f" ]] || return 1
    local out
    out=$(jq -r '
        if .cachedChromeExtensionInstalled == true then "yes"
        elif (.chromeExtension.pairedDeviceId // "") != "" then "yes"
        else "no" end' "$f" 2>/dev/null) || return 1
    [[ "$out" == "yes" ]]
}

# Reads a pin. Exit 0 = pinned (prints "uuid<TAB>email"), 1 = no pin at all,
# 2 = there is a pin and it cannot be read.
#
# The third case has to stay separate: a corrupted pin that reads as "no pin"
# silently switches the drift check off for that account, and lets `lock`
# overwrite it without --force. It is the one artefact the feature rests on.
_claude_acc_read_lock() {
    local f="$1"
    [[ -e "$f" ]] || return 1
    local out
    out=$(jq -r 'if (.uuid | type) != "string" or .uuid == "" then empty
                 else "\(.uuid)\t\(.email // "")" end' "$f" 2>/dev/null) || return 2
    [[ -z "$out" ]] && return 2
    print -r -- "$out"
    return 0
}

# "email (uuid)", or the bare uuid when no email was recorded.
_claude_acc_describe_identity() {
    local uuid="$1" email="$2"
    if [[ -n "$email" ]]; then print -r -- "$email ($uuid)"; else print -r -- "$uuid"; fi
}

_claude_acc_lock() {
    local force=0 name=""
    while (( $# )); do
        case "$1" in
            -f|--force) force=1; shift ;;
            *) name="$1"; shift ;;
        esac
    done
    if [[ -z "$name" ]]; then
        _msg lock_usage
        return 1
    fi
    if [[ "$name" != "default" && ! -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/$name" ]]; then
        _msg login_not_found "$name"
        return 1
    fi

    local lock_file id_file cur_line
    { read -r lock_file; read -r id_file } < <(_claude_acc_lock_paths "$name")

    if ! cur_line=$(_claude_acc_local_identity "$id_file"); then
        _msg lock_no_identity "$name" "$name"
        return 1
    fi
    local cur_uuid="${cur_line%%$'\t'*}" cur_email="${cur_line#*$'\t'}"
    local cur_desc; cur_desc=$(_claude_acc_describe_identity "$cur_uuid" "$cur_email")

    # An existing pin is never replaced silently: re-pinning is how a drift
    # warning gets switched off, and doing that by accident is the one outcome
    # this command must not produce.
    local old_line rc
    old_line=$(_claude_acc_read_lock "$lock_file"); rc=$?
    if (( rc == 2 && ! force )); then
        _msg lock_corrupt "$name" "$lock_file" "$name"
        return 1
    fi
    if (( rc == 0 && ! force )); then
        local old_uuid="${old_line%%$'\t'*}" old_email="${old_line#*$'\t'}"
        local old_desc; old_desc=$(_claude_acc_describe_identity "$old_uuid" "$old_email")
        if [[ "$old_uuid" == "$cur_uuid" ]]; then
            _msg lock_already "$name" "$old_desc"
            return 0
        fi
        _msg lock_would_replace "$name" "$old_desc" "$cur_desc" "$name"
        return 1
    fi

    local now; now=$(date +%s)
    if ! jq -n --arg uuid "$cur_uuid" --arg email "$cur_email" --argjson at "$now" \
        '{uuid: $uuid, email: (if $email == "" then null else $email end), locked_at: $at}' \
        > "$lock_file.tmp" 2>/dev/null && mv "$lock_file.tmp" "$lock_file"; then
        rm -f "$lock_file.tmp"
        _msg lock_write_failed "$lock_file"
        return 1
    fi
    _msg lock_done "$name" "$cur_desc"
    return 0
}

# Pin after a login, best-effort, and only when there is no pin yet:
# re-logging in to a pinned account must not move the pin, since that swap is
# exactly the drift the pin exists to report.
_claude_acc_lock_after_login() {
    local name="$1" lock_file id_file cur_line now
    { read -r lock_file; read -r id_file } < <(_claude_acc_lock_paths "$name")
    # Anything other than "no pin at all" is left alone, a corrupt one
    # included: this runs unattended after a login and must never be the thing
    # that quietly replaces a pin.
    _claude_acc_read_lock "$lock_file" >/dev/null; (( $? != 1 )) && return 0
    cur_line=$(_claude_acc_local_identity "$id_file") || return 0
    now=$(date +%s)
    jq -n --arg uuid "${cur_line%%$'\t'*}" --arg email "${cur_line#*$'\t'}" --argjson at "$now" \
        '{uuid: $uuid, email: (if $email == "" then null else $email end), locked_at: $at}' \
        > "$lock_file.tmp" 2>/dev/null && mv "$lock_file.tmp" "$lock_file" || rm -f "$lock_file.tmp"
    return 0
}

# The pin state as a stable word — never the translated marker text.
#
# doctor used to decide "is this drift?" by substring-matching the localized
# tag, so changing a translation would have silently switched drift detection
# off in this implementation while leaving it on in the Rust one.
_claude_acc_lock_state() {
    local name="$1" lock_file id_file lock_line cur_line rc
    { read -r lock_file; read -r id_file } < <(_claude_acc_lock_paths "$name")
    lock_line=$(_claude_acc_read_lock "$lock_file"); rc=$?
    (( rc == 1 )) && { print -r -- "none"; return 0 }
    (( rc == 2 )) && { print -r -- "corrupt"; return 0 }
    if ! cur_line=$(_claude_acc_local_identity "$id_file"); then
        print -r -- "unknown"
        return 0
    fi
    if [[ "${lock_line%%$'\t'*}" == "${cur_line%%$'\t'*}" ]]; then
        print -r -- "ok"
    else
        print -r -- "drift"
    fi
}

# The marker doctor appends to a row: empty unless something needs attention.
_claude_acc_lock_marker() {
    local name="$1" lock_file id_file lock_line cur_line
    { read -r lock_file; read -r id_file } < <(_claude_acc_lock_paths "$name")
    local rc
    lock_line=$(_claude_acc_read_lock "$lock_file"); rc=$?
    (( rc == 1 )) && return 0
    if (( rc == 2 )); then
        print -r -- "  $(_msg doctor_lock_corrupt)"
        return 0
    fi
    if ! cur_line=$(_claude_acc_local_identity "$id_file"); then
        print -r -- "  $(_msg doctor_lock_unknown)"
        return 0
    fi
    local lu="${lock_line%%$'\t'*}" cu="${cur_line%%$'\t'*}"
    [[ "$lu" == "$cu" ]] && return 0
    print -r -- "  $(_msg doctor_lock_drift \
        "$(_claude_acc_describe_identity "$lu" "${lock_line#*$'\t'}")" \
        "$(_claude_acc_describe_identity "$cu" "${cur_line#*$'\t'}")")"
}

_claude_acc_doctor() {
    local json=0
    if [[ "${1:-}" == "--json" ]]; then
        json=1
        shift
    fi

    local dep
    for dep in security curl jq shasum; do
        if ! command -v "$dep" >/dev/null 2>&1; then
            _msg doctor_missing_dep "$dep"
            return 1
        fi
    done

    local accounts=(${(f)"$(_claude_acc_account_names)"})
    local standard_label="~/.claude/"
    local standard_dir
    standard_dir=$(_claude_acc_default_token_dir)
    local standard_present=0
    [[ -n "$(_claude_acc_token "$standard_dir")" ]] && standard_present=1

    if (( json )); then
        _claude_acc_doctor_json "${accounts[@]}" "$standard_present"
        return $?
    fi

    if (( ${#accounts} == 0 && standard_present == 0 )); then
        _msg list_empty
        return 0
    fi

    local total=$(( ${#accounts} + standard_present ))
    _msg doctor_header "$total"

    # Compute label width for aligned output.
    local width=0 acc
    for acc in "${accounts[@]}"; do
        (( ${#acc} > width )) && width=${#acc}
    done
    if (( standard_present )); then
        (( ${#standard_label} > width )) && width=${#standard_label}
    fi

    # Pass 1 — audit everything and collect rows. We print only after building
    # the UUID cross-reference, so the shared-identity note can list siblings.
    local -a r_label r_kind r_status r_email r_uuid r_plan
    local -A uuid_names
    # `acc` is already declared above (width loop); re-`local`-ing it here would
    # make zsh's typeset echo "acc=<value>" to stdout.
    local acc_dir token identity email uuid org plan
    for acc in "${accounts[@]}"; do
        acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$acc"
        token=$(_claude_acc_token "$acc_dir")
        if [[ -z "$token" ]]; then
            r_label+=("$acc"); r_kind+=("managed"); r_status+=("no_token")
            r_email+=(""); r_uuid+=(""); r_plan+=("")
            continue
        fi
        identity=$(_claude_acc_identity "$token")
        if [[ -z "$identity" ]]; then
            r_label+=("$acc"); r_kind+=("managed"); r_status+=("offline")
            r_email+=(""); r_uuid+=(""); r_plan+=("")
            continue
        fi
        IFS=$'\t' read -r email uuid org plan <<< "$identity"
        _claude_acc_write_cache "$(_claude_acc_cache_path "$acc_dir")" \
            "$email" "$uuid" "$org" "$token" "$plan"
        r_label+=("$acc"); r_kind+=("managed"); r_status+=("ok")
        r_email+=("$email"); r_uuid+=("$uuid"); r_plan+=("$plan")
        if [[ -n "$uuid" && "$uuid" != "<unknown>" ]]; then
            [[ -n "${uuid_names[$uuid]}" ]] && uuid_names[$uuid]+=$'\n'
            uuid_names[$uuid]+="$acc"
        fi
    done

    if (( standard_present )); then
        token=$(_claude_acc_token "$standard_dir")
        identity=$(_claude_acc_identity "$token")
        if [[ -z "$identity" ]]; then
            r_label+=("$standard_label"); r_kind+=("standard"); r_status+=("offline")
            r_email+=(""); r_uuid+=(""); r_plan+=("")
        else
            IFS=$'\t' read -r email uuid org plan <<< "$identity"
            _claude_acc_write_cache "$(_claude_acc_default_cache_path)" \
                "$email" "$uuid" "$org" "$token" "$plan"
            r_label+=("$standard_label"); r_kind+=("standard"); r_status+=("ok")
            r_email+=("$email"); r_uuid+=("$uuid"); r_plan+=("$plan")
            if [[ -n "$uuid" && "$uuid" != "<unknown>" ]]; then
                [[ -n "${uuid_names[$uuid]}" ]] && uuid_names[$uuid]+=$'\n'
                uuid_names[$uuid]+="$standard_label"
            fi
        fi
    fi

    # Pass 2 — render, annotating accounts that share a UUID. ('status' is a
    # read-only special parameter in zsh, so the row state lives in `st`.)
    # `lock_seg` belongs here, not inside the loop: zsh's `typeset` echoes
    # "name=value" to stdout when a `local` re-declares a name that already
    # exists in the same scope — the same trap the comment above records for
    # `acc`, and it only shows up with two or more rows.
    local healthy=0 drift=0 i label kind st plan_seg others nm lock_seg acc_name
    local -a sib keep
    for (( i = 1; i <= ${#r_label}; i++ )); do
        label="${r_label[$i]}"; kind="${r_kind[$i]}"; st="${r_status[$i]}"
        email="${r_email[$i]}"; uuid="${r_uuid[$i]}"; plan="${r_plan[$i]}"
        # The pin comparison reads a local file, so unlike the rest of this
        # audit it still works with no token and no network — compute it for
        # every row, not just the healthy ones, and take drift from what was
        # actually printed so the hint can never appear without its row.
        acc_name="$label"; [[ "$kind" == "standard" ]] && acc_name="default"
        lock_seg=$(_claude_acc_lock_marker "$acc_name")
        [[ "$(_claude_acc_lock_state "$acc_name")" == "drift" ]] && drift=1
        case "$st" in
            no_token)
                printf "  ? %-${width}s  %s%s\n" "$label" \
                    "$(_msg doctor_no_token "$acc_name")" "$lock_seg"
                ;;
            offline)
                printf "  ? %-${width}s  %s%s\n" "$label" "$(_msg doctor_offline)" "$lock_seg"
                ;;
            ok)
                (( healthy++ ))
                plan_seg=""; [[ -n "$plan" ]] && plan_seg="  $plan"
                others=""
                if [[ -n "$uuid" && "$uuid" != "<unknown>" ]]; then
                    sib=("${(@f)uuid_names[$uuid]}"); keep=()
                    for nm in "${sib[@]}"; do
                        [[ "$nm" != "$label" ]] && keep+=("$nm")
                    done
                    (( ${#keep} > 0 )) && others="  $(_msg doctor_shared_identity "${(j:, :)keep}")"
                fi
                if [[ "$kind" == "standard" ]]; then
                    printf "  ✓ %-${width}s  %s%s  uuid=%s  %s%s%s\n" \
                        "$label" "$email" "$plan_seg" "$uuid" "$(_msg list_standard)" "$others" "$lock_seg"
                else
                    printf "  ✓ %-${width}s  %s%s  uuid=%s%s%s\n" \
                        "$label" "$email" "$plan_seg" "$uuid" "$others" "$lock_seg"
                fi
                ;;
        esac
    done

    echo ""
    # Drift is the one thing here that means "you are about to do work under
    # the wrong account", so it decides the exit code even when every account
    # audited fine.
    (( drift )) && _msg doctor_drift_hint
    # A hint, never a failure: it stays out of the exit code below. Nothing
    # here is a wrong identity, which is the one thing that exit code means.
    local -a chrome_off
    local chrome_seen=0 cj
    for (( i = 1; i <= ${#r_label}; i++ )); do
        if [[ "${r_kind[$i]}" == "standard" ]]; then
            acc_name="default"
        else
            acc_name="${r_label[$i]}"
        fi
        cj=$(_claude_acc_config_json "$acc_name")
        _claude_acc_chrome_seen "$cj" && chrome_seen=1
        _claude_acc_chrome_enabled "$cj"
        case $? in
            1) chrome_off+=("$acc_name") ;;
        esac
    done
    (( chrome_seen && ${#chrome_off} > 0 )) && \
        _msg doctor_chrome_off "${(j:, :)chrome_off}"
    # Everything accounts/ holds that is not an account. Nothing else names
    # these — keeping them out of `list`, `usage` and completion is the point
    # — so without these lines such an entry just disappears.
    local -a stray_entries linked_entries
    local accounts_where="${CLAUDE_SWITCH_ACCOUNTS_DIR/#$HOME/~}"
    stray_entries=(${(f)"$(_claude_acc_unnamed_entries)"})
    (( ${#stray_entries} > 0 )) && \
        _msg doctor_stray_entries "$accounts_where" "${(j:, :)stray_entries}"
    linked_entries=(${(f)"$(_claude_acc_linked_entries)"})
    (( ${#linked_entries} > 0 )) && \
        _msg doctor_linked_entries "$accounts_where" "${(j:, :)linked_entries}"
    # Informational, like the Chrome hint: it must not reach the exit code
    # below, which means "wrong identity" and nothing else.
    # Names chosen not to collide with this function's existing locals: a
    # bare `local` on a name already local here makes zsh *print* it, which
    # leaked a stray `kind=managed` line into doctor's output.
    local cred_notice="$(_claude_acc_cred_store_notice)"
    if [[ -n "$cred_notice" ]]; then
        if [[ "${cred_notice%%$'\t'*}" == "legacy" ]]; then
            _msg doctor_cred_legacy
        else
            _msg doctor_cred_shared "${cred_notice#*$'\t'}"
        fi
    fi
    # Exactly one summary line, always — see the Rust side.
    if (( healthy == total )); then
        _msg doctor_all_ok
    else
        _msg doctor_partial "$healthy" "$total"
    fi
    (( healthy == total && drift == 0 )) && return 0
    return 1
}

# Which credential-store notice `doctor` should print, if any.
#
# Echoes "shared\t<dir>", "legacy", or nothing. Mirrors
# shared_credential_store() in src/commands/doctor.rs: an unset variable is
# silence, an empty one means Claude Code drops the per-directory suffix
# altogether, and anything else — whitespace included — is a path it hashes.
_claude_acc_cred_store_notice() {
    [[ -n "${CLAUDE_SECURESTORAGE_CONFIG_DIR+set}" ]] || return 0
    if [[ -z "$CLAUDE_SECURESTORAGE_CONFIG_DIR" ]]; then
        print -r -- "legacy"
    else
        print -r -- "shared"$'\t'"$CLAUDE_SECURESTORAGE_CONFIG_DIR"
    fi
}

# JSON form of `doctor`. Last positional arg is the standard_present flag (0/1);
# preceding args are managed-account names. Schema matches the Rust binary —
# see src/commands/doctor.rs.
_claude_acc_doctor_json() {
    local args=("$@")
    local n=${#args[@]}
    local standard_present="${args[$n]}"
    local accounts=("${(@)args[1,$((n-1))]}")
    local default_acc
    default_acc=$(_claude_default_account)
    local any_problem=0

    local entries="[]"
    local acc acc_dir token identity audit_status email uuid org plan is_default entry
    for acc in "${accounts[@]}"; do
        acc_dir="$CLAUDE_SWITCH_ACCOUNTS_DIR/$acc"
        token=$(_claude_acc_token "$acc_dir")
        if [[ -z "$token" ]]; then
            audit_status="no_token"; email=""; uuid=""; plan=""
        else
            identity=$(_claude_acc_identity "$token")
            if [[ -z "$identity" ]]; then
                audit_status="offline"; email=""; uuid=""; plan=""
                any_problem=1
            else
                audit_status="ok"
                IFS=$'\t' read -r email uuid org plan <<< "$identity"
                _claude_acc_write_cache "$(_claude_acc_cache_path "$acc_dir")" \
                    "$email" "$uuid" "$org" "$token" "$plan"
            fi
        fi
        is_default=false
        [[ "$acc" == "$default_acc" ]] && is_default=true
        entry=$(jq -n \
            --arg name "$acc" --arg status "$audit_status" \
            --arg email "$email" --arg uuid "$uuid" --arg plan "$plan" \
            --argjson is_default "$is_default" \
            '{name:$name, status:$status,
              email:(if $email == "" then null else $email end),
              uuid:(if $uuid == "" then null else $uuid end),
              plan:(if $plan == "" then null else $plan end),
              default:$is_default}')
        entries=$(jq --argjson e "$entry" '. + [$e]' <<< "$entries")
    done

    local standard="null"
    if (( standard_present )); then
        token=$(_claude_acc_token "$standard_dir" 2>/dev/null) || \
            token=$(_claude_acc_token "$(_claude_acc_default_token_dir)")
        identity=$(_claude_acc_identity "$token")
        if [[ -z "$identity" ]]; then
            audit_status="offline"; email=""; uuid=""; plan=""
            any_problem=1
        else
            audit_status="ok"
            IFS=$'\t' read -r email uuid org plan <<< "$identity"
            _claude_acc_write_cache "$(_claude_acc_default_cache_path)" \
                "$email" "$uuid" "$org" "$token" "$plan"
        fi
        standard=$(jq -n \
            --arg name "~/.claude/" --arg status "$audit_status" \
            --arg email "$email" --arg uuid "$uuid" --arg plan "$plan" \
            '{name:$name, status:$status,
              email:(if $email == "" then null else $email end),
              uuid:(if $uuid == "" then null else $uuid end),
              plan:(if $plan == "" then null else $plan end)}')
    fi

    jq -n --argjson accounts "$entries" --argjson standard "$standard" \
        '{accounts:$accounts, standard:$standard}'
    return $any_problem
}

# `whoami` — emit the most-identifying string for the active account.
# Order: cached email > account name > literal "default" for standard.
_claude_acc_whoami() {
    local linked_dir account email
    linked_dir=$(_claude_find_linked_dir)
    if [[ -n "$linked_dir" ]]; then
        account=$(_claude_dir_account "$linked_dir")
    fi
    [[ -z "$account" ]] && account=$(_claude_default_account)

    if [[ -n "$account" && "$account" != "default" ]]; then
        email=$(_claude_acc_cache_email "$account")
        echo "${email:-$account}"
        return 0
    fi

    # Standard ~/.claude/.
    email=$(_claude_acc_default_email)
    echo "${email:-default}"
}

# =============================================================
# Single entry point
# =============================================================

claude-acc() {
    local cmd="$1"
    shift 2>/dev/null

    case "$cmd" in
        list)    _claude_acc_list "$@" ;;
        add)     _claude_acc_add "$@" ;;
        login)   _claude_acc_login "$@" ;;
        remove)  _claude_acc_remove "$@" ;;
        default) _claude_acc_default "$@" ;;
        reset)   _claude_acc_reset ;;
        lock)    _claude_acc_lock "$@" ;;
        link)    _claude_acc_link "$@" ;;
        unlink)  _claude_acc_unlink "$@" ;;
        links)   _claude_acc_links ;;
        status)  _claude_acc_status "$@" ;;
        usage)   _claude_acc_usage "$@" ;;
        update)  _claude_acc_update "$@" ;;
        run)     _claude_acc_run "$@" ;;
        doctor)  _claude_acc_doctor "$@" ;;
        whoami)  _claude_acc_whoami ;;
        chrome) _claude_acc_chrome "$@" ;;
        clone-settings) _claude_acc_clone_settings "$@" ;;
        import)  _claude_acc_import "$@" ;;
        desktop) _claude_acc_desktop "$@" ;;
        help)    _claude_acc_help ;;
        *)       _claude_acc_help ;;
    esac
}

# =============================================================
# Tab completion (zsh)
# =============================================================

_claude_acc_completion() {
    local -a subcmds accounts
    subcmds=(
        "list:$(_msg help_list)"
        "add:$(_msg help_add)"
        "login:$(_msg help_login)"
        "remove:$(_msg help_remove)"
        "default:$(_msg help_default)"
        "reset:$(_msg help_reset)"
        "link:$(_msg help_link)"
        "unlink:$(_msg help_unlink)"
        "links:$(_msg help_links)"
        "status:$(_msg help_status)"
        "usage:$(_msg help_usage)"
        "update:$(_msg help_update)"
        "run:$(_msg help_run)"
        "lock:$(_msg help_lock)"
        "doctor:$(_msg help_doctor)"
        "whoami:$(_msg help_whoami)"
        "clone-settings:$(_msg help_clone_settings)"
        "import:$(_msg help_import)"
        "desktop:$(_msg help_desktop)"
        "help:$(_msg help_help)"
    )

    if (( CURRENT == 2 )); then
        _describe 'command' subcmds
    elif (( CURRENT == 3 )); then
        case "${words[2]}" in
            remove|clone-settings)
                accounts=(${(f)"$(_claude_acc_account_names)"})
                _describe 'account' accounts
                ;;
            default|link|login|run)
                accounts=("default" ${(f)"$(_claude_acc_account_names)"})
                _describe 'account' accounts
                ;;
            desktop)
                local -a desktop_actions
                desktop_actions=(add clone-config clone-runtime list run remove)
                _describe 'action' desktop_actions
                ;;
        esac
    elif (( CURRENT == 4 )) && [[ "${words[2]}" == "import" ]]; then
        # import <name> <path> — complete a directory for the source path.
        _path_files -/
    elif (( CURRENT == 4 )) && [[ "${words[2]}" == "desktop" ]]; then
        # desktop add <name> is a new name; run/remove take an existing one.
        case "${words[3]}" in
            run|remove|clone-config|clone-runtime)
                local -a profiles
                profiles=("$CLAUDE_SWITCH_DESKTOP_DIR"/*(N/:t))
                _describe 'profile' profiles
                ;;
        esac
    fi
}

compdef _claude_acc_completion claude-acc

# =============================================================
# PATH: put the wrapper ahead of the real claude
# =============================================================
# Only prepend if not already in PATH, to avoid duplication on re-source.
if [[ ":$PATH:" != *":$CLAUDE_SWITCH_BIN:"* ]]; then
    export PATH="$CLAUDE_SWITCH_BIN:$PATH"
fi
