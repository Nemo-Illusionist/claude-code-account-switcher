#[derive(Clone, Copy, PartialEq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn detect() -> Self {
        if let Ok(v) = std::env::var("CLAUDE_ACC_LANG") {
            return match v.as_str() {
                "ru" => Lang::Ru,
                _ => Lang::En,
            };
        }
        if let Ok(v) = std::env::var("LANG")
            && v.starts_with("ru")
        {
            return Lang::Ru;
        }
        Lang::En
    }
}

pub struct I18n {
    pub lang: Lang,
}

impl I18n {
    pub fn new() -> Self {
        Self {
            lang: Lang::detect(),
        }
    }

    pub fn msg(&self, key: Msg) -> String {
        match (key, self.lang) {
            // help
            (Msg::HelpTitle, _) => s("Claude Code Account Switcher"),
            (Msg::HelpCommands, Lang::En) => s("Commands:"),
            (Msg::HelpCommands, Lang::Ru) => s("Команды:"),

            // list
            (Msg::ListEmpty, Lang::En) => s("No accounts. Add one: claude-acc add <name>"),
            (Msg::ListEmpty, Lang::Ru) => s("Нет аккаунтов. Добавьте: claude-acc add <name>"),
            (Msg::ListHeader, Lang::En) => s("Claude Code accounts:"),
            (Msg::ListHeader, Lang::Ru) => s("Аккаунты Claude Code:"),
            (Msg::ListDefault, Lang::En) => s("(default)"),
            (Msg::ListDefault, Lang::Ru) => s("(по умолчанию)"),
            (Msg::ListStandard, Lang::En) => s("(standard)"),
            (Msg::ListStandard, Lang::Ru) => s("(стандартный)"),

            // add
            (Msg::AddExists(ref n), Lang::En) => format!("Account '{}' already exists.", n),
            (Msg::AddExists(ref n), Lang::Ru) => format!("Аккаунт '{}' уже существует.", n),
            (Msg::AddCreated(ref n), Lang::En) => {
                format!("Account '{}' created. Starting login...", n)
            }
            (Msg::AddCreated(ref n), Lang::Ru) => {
                format!("Аккаунт '{}' создан. Запускаю логин...", n)
            }
            (Msg::AddLoginFailed(ref n), Lang::En) => format!(
                "Login didn't complete, so account '{}' exists but isn't \
                 signed in. Retry with:  claude-acc login {}",
                n, n
            ),
            (Msg::AddLoginFailed(ref n), Lang::Ru) => format!(
                "Вход не завершился, поэтому аккаунт '{}' создан, но не \
                 залогинен. Повторить:  claude-acc login {}",
                n, n
            ),
            (Msg::AddDone, Lang::En) => s("Done. Use:"),
            (Msg::AddDone, Lang::Ru) => s("Готово. Используйте:"),
            (Msg::AddHintDefault(ref n), Lang::En) => {
                format!("  claude-acc default {}   — set as default", n)
            }
            (Msg::AddHintDefault(ref n), Lang::Ru) => {
                format!("  claude-acc default {}   — сделать дефолтным", n)
            }
            (Msg::AddHintLink(ref n), Lang::En) => {
                format!("  claude-acc link {}      — link to current directory", n)
            }
            (Msg::AddHintLink(ref n), Lang::Ru) => format!(
                "  claude-acc link {}      — привязать к текущей директории",
                n
            ),

            // login
            (Msg::LoginNotFound(ref n), Lang::En) => format!("Account '{}' not found.", n),
            (Msg::LoginNotFound(ref n), Lang::Ru) => format!("Аккаунт '{}' не найден.", n),
            (Msg::LoginStart(ref n), Lang::En) => format!("Logging in to '{}'...", n),
            (Msg::LoginStart(ref n), Lang::Ru) => format!("Вхожу в '{}'...", n),
            (Msg::KeychainGuardUnreadable, Lang::En) => {
                "Warning: could not read the standard account's Keychain entries, so this \
                 command runs unprotected and may overwrite them. Unlock the Keychain \
                 (security unlock-keychain) to get the protection back; if the standard \
                 account stops resolving afterwards, run: claude-acc login default"
                    .to_string()
            }
            (Msg::KeychainGuardUnreadable, Lang::Ru) => {
                "Внимание: не удалось прочитать записи Keychain стандартного аккаунта, \
                 поэтому эта команда выполняется без защиты и может их перезаписать. \
                 Разблокируйте Keychain (security unlock-keychain), чтобы защита \
                 вернулась; если после этого стандартный аккаунт перестанет \
                 определяться — запустите: claude-acc login default"
                    .to_string()
            }
            (Msg::KeychainRestoreFailed, Lang::En) => {
                "Warning: could not restore the standard account's Keychain entries, so \
                 they may now hold this login's credentials. Run: claude-acc login default"
                    .to_string()
            }
            (Msg::KeychainRestoreFailed, Lang::Ru) => {
                "Внимание: не удалось вернуть записи Keychain стандартного аккаунта — \
                 возможно, в них теперь лежат учётные данные этого логина. Запустите: \
                 claude-acc login default"
                    .to_string()
            }
            (Msg::ClaudeNotFound, Lang::En) => s(
                "Couldn't find `claude` on PATH. Install Claude Code, or open \
                 a new shell if you just did.",
            ),
            (Msg::ClaudeNotFound, Lang::Ru) => {
                s("Не нашёл `claude` в PATH. Установите Claude Code — или \
                 откройте новую оболочку, если только что установили.")
            }
            (Msg::ClaudeLaunchFailed(ref e), Lang::En) => format!("Could not run claude: {}", e),
            (Msg::ClaudeLaunchFailed(ref e), Lang::Ru) => {
                format!("Не удалось запустить claude: {}", e)
            }
            (Msg::ClaudeArgUnsupported(ref token), Lang::En) => format!(
                "This argument can't be passed to claude on Windows — a \
                 command line there cannot carry a quote or a line break: {:?}",
                token
            ),
            (Msg::ClaudeArgUnsupported(ref token), Lang::Ru) => format!(
                "Этот аргумент нельзя передать claude на Windows — в командной \
                 строке там не может быть кавычки или перевода строки: {:?}",
                token
            ),
            (Msg::SpawnProgramNotFound(ref program), Lang::En) => {
                format!(
                    "Couldn't start `{}` — it isn't where it was expected.",
                    program
                )
            }
            (Msg::SpawnProgramNotFound(ref program), Lang::Ru) => {
                format!(
                    "Не удалось запустить `{}` — его нет там, где ожидалось.",
                    program
                )
            }
            (Msg::LoginDone, Lang::En) => s("Done."),
            (Msg::LoginDone, Lang::Ru) => s("Готово."),

            // remove
            (Msg::RemoveNotFound(ref n), Lang::En) => format!("Account '{}' not found.", n),
            (Msg::RemoveNotFound(ref n), Lang::Ru) => format!("Аккаунт '{}' не найден.", n),
            (Msg::RemoveConfirm(ref n), Lang::En) => format!(
                "Remove account '{}'? It goes to the Trash, so this is undoable. [y/N] ",
                n
            ),
            (Msg::RemoveConfirm(ref n), Lang::Ru) => format!(
                "Удалить аккаунт '{}'? Он уйдёт в Корзину, это обратимо. [y/N] ",
                n
            ),
            (Msg::RemovePurgeConfirm(ref n), Lang::En) => format!(
                "Remove account '{}' permanently? This cannot be undone. [y/N] ",
                n
            ),
            (Msg::RemovePurgeConfirm(ref n), Lang::Ru) => {
                format!("Удалить аккаунт '{}' навсегда? Это необратимо. [y/N] ", n)
            }
            (Msg::RemoveCancelled, Lang::En) => s("Cancelled."),
            (Msg::RemoveCancelled, Lang::Ru) => s("Отменено."),
            (Msg::RemoveDeleted(ref n), Lang::En) => format!("Account '{}' deleted.", n),
            (Msg::RemoveDeleted(ref n), Lang::Ru) => format!("Аккаунт '{}' удалён.", n),
            (Msg::RemoveTrashed(ref n, ref dest), Lang::En) => format!(
                "Account '{}' moved to the Trash: {}\n  Nothing is gone yet — drag it back out to undo this.",
                n, dest
            ),
            (Msg::RemoveTrashed(ref n, ref dest), Lang::Ru) => format!(
                "Аккаунт '{}' перемещён в Корзину: {}\n  Пока ничего не пропало — чтобы отменить, достаньте его обратно.",
                n, dest
            ),

            // default
            (Msg::DefaultCurrent(ref n), Lang::En) => format!("Default: {}", n),
            (Msg::DefaultCurrent(ref n), Lang::Ru) => format!("По умолчанию: {}", n),
            (Msg::DefaultStandard, Lang::En) => s("Default: ~/.claude/"),
            (Msg::DefaultStandard, Lang::Ru) => s("По умолчанию: ~/.claude/"),
            (Msg::DefaultNotFound(ref n), Lang::En) => {
                format!("Account '{}' not found. Available:", n)
            }
            (Msg::DefaultNotFound(ref n), Lang::Ru) => {
                format!("Аккаунт '{}' не найден. Доступные:", n)
            }
            (Msg::DefaultSet(ref n), Lang::En) => format!("Default account: {}", n),
            (Msg::DefaultSet(ref n), Lang::Ru) => format!("Аккаунт по умолчанию: {}", n),
            (Msg::ResetDone, Lang::En) => s("Reset to ~/.claude/"),
            (Msg::ResetDone, Lang::Ru) => s("Сброшено на ~/.claude/"),

            // link
            (Msg::LinkNotFound(ref n), Lang::En) => {
                format!("Account '{}' not found. Available:", n)
            }
            (Msg::LinkNotFound(ref n), Lang::Ru) => {
                format!("Аккаунт '{}' не найден. Доступные:", n)
            }
            (Msg::LinkDone(ref dir, ref n), Lang::En) => format!("{} → account '{}'", dir, n),
            (Msg::LinkDone(ref dir, ref n), Lang::Ru) => format!("{} → аккаунт '{}'", dir, n),
            (Msg::LinkDoneDefault(ref dir), Lang::En) => format!("{} → ~/.claude/ (default)", dir),
            (Msg::LinkDoneDefault(ref dir), Lang::Ru) => format!("{} → ~/.claude/ (default)", dir),
            (Msg::LinkRotationWarning(ref names), Lang::En) => format!(
                "This directory now rotates between {}: each launch takes whichever has \
                 the most of its 5-hour rate limit left.\n  Worth knowing: sessions, \
                 settings and MCP servers belong to the account they were made under, so \
                 `claude --continue` and `--resume` see only the history of the account \
                 chosen this time. `claude-acc sessions` lists them across accounts, and \
                 `claude-acc session copy <id> --to <account>` brings one over.",
                names
            ),
            (Msg::LinkRotationWarning(ref names), Lang::Ru) => format!(
                "Эта директория теперь чередует {}: каждый запуск берёт тот аккаунт, у \
                 которого больше осталось от 5-часового лимита.\n  Что стоит знать: \
                 сессии, настройки и MCP-серверы принадлежат тому аккаунту, под которым \
                 были созданы, поэтому `claude --continue` и `--resume` видят историю \
                 только выбранного в этот раз аккаунта. `claude-acc sessions` показывает \
                 их по всем аккаунтам, а `claude-acc session copy <id> --to <аккаунт>` \
                 переносит нужную.",
                names
            ),
            (Msg::LinkAlreadyAdded(ref n), Lang::En) => {
                format!("Already bound to '{}'; nothing to add.", n)
            }
            (Msg::LinkAlreadyAdded(ref n), Lang::Ru) => {
                format!("Уже привязана к '{}' — добавлять нечего.", n)
            }
            (Msg::LinkAdded(ref dir, ref n), Lang::En) => {
                format!("{} + account '{}'", dir, n)
            }
            (Msg::LinkAdded(ref dir, ref n), Lang::Ru) => {
                format!("{} + аккаунт '{}'", dir, n)
            }

            // unlink
            (Msg::UnlinkNone, Lang::En) => s("No link for the current directory."),
            (Msg::UnlinkNone, Lang::Ru) => s("Нет привязки для текущей директории."),
            (Msg::UnlinkDone(ref dir), Lang::En) => {
                format!("Unlinked {}. Default account will be used.", dir)
            }
            (Msg::UnlinkDone(ref dir), Lang::Ru) => format!(
                "Привязка убрана для {}. Будет использован дефолтный аккаунт.",
                dir
            ),

            // status
            (Msg::StatusActive(ref n, ref info), Lang::En) => {
                format!("Active account: {} {}", n, info)
            }
            (Msg::StatusActive(ref n, ref info), Lang::Ru) => {
                format!("Активный аккаунт: {} {}", n, info)
            }
            (Msg::StatusLinked(ref dir), Lang::En) => format!("(linked to {})", dir),
            (Msg::StatusLinked(ref dir), Lang::Ru) => format!("(привязан к {})", dir),
            (Msg::StatusDefault, Lang::En) => s("(default)"),
            (Msg::StatusDefault, Lang::Ru) => s("(по умолчанию)"),
            (Msg::StatusStandard, Lang::En) => s("Active account: ~/.claude/ (standard)"),
            (Msg::StatusStandard, Lang::Ru) => s("Активный аккаунт: ~/.claude/ (стандартный)"),

            // links
            (Msg::LinksEmpty, Lang::En) => s("No links. Use: claude-acc link <name>"),
            (Msg::LinksEmpty, Lang::Ru) => s("Нет привязок. Используйте: claude-acc link <name>"),
            (Msg::LinksHeader, Lang::En) => s("Links:"),
            (Msg::LinksHeader, Lang::Ru) => s("Привязки:"),
            (Msg::LinksActive, Lang::En) => s("← active"),
            (Msg::LinksActive, Lang::Ru) => s("← активна"),
            (Msg::LinksChosen(ref n), Lang::En) => format!("(now: {})", n),
            (Msg::LinksChosen(ref n), Lang::Ru) => format!("(сейчас: {})", n),

            // reserved
            (Msg::ReservedName(ref n), Lang::En) => format!("'{}' is a reserved name.", n),
            (Msg::ReservedName(ref n), Lang::Ru) => format!("'{}' — зарезервированное имя.", n),

            // name validation
            (Msg::NameInvalid, Lang::En) => {
                s("Account name must contain only letters, digits, hyphens, and underscores.")
            }
            (Msg::NameInvalid, Lang::Ru) => {
                s("Имя аккаунта может содержать только буквы, цифры, дефисы и подчёркивания.")
            }

            // install
            (Msg::InstallUpToDate(ref v), Lang::En) => format!("Already up to date (v{}).", v),
            (Msg::InstallUpToDate(ref v), Lang::Ru) => format!("Уже актуальная версия (v{}).", v),
            (Msg::InstallUpdating(ref old, ref new), Lang::En) => {
                format!("Updating v{} → v{}...", old, new)
            }
            (Msg::InstallUpdating(ref old, ref new), Lang::Ru) => {
                format!("Обновление v{} → v{}...", old, new)
            }
            (Msg::InstallCopying(ref v), Lang::En) => format!("Installing v{}...", v),
            (Msg::InstallCopying(ref v), Lang::Ru) => format!("Установка v{}...", v),
            (Msg::InstallDone(ref p), Lang::En) => format!("Binary installed: {}", p),
            (Msg::InstallDone(ref p), Lang::Ru) => format!("Бинарник установлен: {}", p),
            (Msg::InstallShellAlready(ref f), Lang::En) => {
                format!("Shell integration already in {}", f)
            }
            (Msg::InstallShellAlready(ref f), Lang::Ru) => format!("Shell-интеграция уже в {}", f),
            (Msg::InstallShellUpdated(ref f), Lang::En) => {
                format!("Shell integration updated in {}", f)
            }
            (Msg::InstallShellUpdated(ref f), Lang::Ru) => {
                format!("Shell-интеграция обновлена в {}", f)
            }
            (Msg::InstallShellAdded(ref f), Lang::En) => {
                format!("Shell integration added to {}", f)
            }
            (Msg::InstallShellAdded(ref f), Lang::Ru) => {
                format!("Shell-интеграция добавлена в {}", f)
            }
            (Msg::InstallShellManual(ref line), Lang::En) => {
                format!("Add this to your shell config:\n  {}", line)
            }
            (Msg::InstallShellManual(ref line), Lang::Ru) => {
                format!("Добавьте в конфиг шелла:\n  {}", line)
            }

            // seed / clone-settings
            (Msg::SeedCopied(ref s), Lang::En) => format!("  copied: {}", s),
            (Msg::SeedCopied(ref s), Lang::Ru) => format!("  скопировано: {}", s),
            (Msg::CloneSettingsNoHome, Lang::En) => s(
                "clone-settings: cannot determine the home directory, so there is no ~/.claude/ to copy from",
            ),
            (Msg::CloneSettingsNoHome, Lang::Ru) => s(
                "clone-settings: не удалось определить домашний каталог, поэтому копировать из ~/.claude/ нечего",
            ),
            (Msg::CloneSettingsSameAccount(ref name), Lang::En) => format!(
                "clone-settings: --from {} is the account being seeded. Name the account to copy from.",
                name
            ),
            (Msg::CloneSettingsSameAccount(ref name), Lang::Ru) => format!(
                "clone-settings: --from {} — это и есть аккаунт, который заполняем. Укажите, из какого аккаунта копировать.",
                name
            ),
            (Msg::SeedNothingToCopy(ref source), Lang::En) => {
                format!("  nothing to copy from {}", source)
            }
            (Msg::SeedNothingToCopy(ref source), Lang::Ru) => {
                format!("  нечего копировать из {}", source)
            }

            // doctor
            (Msg::RelativeTime(secs), lang) => relative_time(secs, lang),
            (Msg::DoctorHeader(n), Lang::En) => format!("Auditing {} account(s):", n),
            (Msg::DoctorHeader(n), Lang::Ru) => format!("Проверка {} аккаунт(ов):", n),
            (Msg::DoctorNoToken(ref name), Lang::En) => {
                format!("no token (run: claude-acc login {})", name)
            }
            (Msg::DoctorNoToken(ref name), Lang::Ru) => {
                format!("нет токена (запустите: claude-acc login {})", name)
            }
            (Msg::DoctorOffline, Lang::En) => s("token present, but API unreachable"),
            (Msg::DoctorOffline, Lang::Ru) => s("токен есть, API недоступен"),
            (Msg::DoctorAllOk, Lang::En) => s("All accounts healthy."),
            (Msg::DoctorAllOk, Lang::Ru) => s("Все аккаунты в порядке."),
            (Msg::DoctorPartial(ok, total), Lang::En) => {
                format!("{} of {} accounts healthy.", ok, total)
            }
            (Msg::DoctorPartial(ok, total), Lang::Ru) => {
                format!("{} из {} аккаунтов в порядке.", ok, total)
            }
            (Msg::DoctorSharedIdentity(ref names), Lang::En) => {
                format!("↔ same identity as {}", names)
            }
            (Msg::DoctorSharedIdentity(ref names), Lang::Ru) => {
                format!("↔ та же личность, что и {}", names)
            }
            (Msg::DuplicateAccountWarning(ref new_name, ref existing), Lang::En) => {
                format!(
                    "⚠ '{}' looks like the same account as '{}' (same email/uuid) — you now have two config dirs sharing one Claude subscription, not two separate identities.",
                    new_name, existing
                )
            }
            (Msg::DuplicateAccountWarning(ref new_name, ref existing), Lang::Ru) => {
                format!(
                    "⚠ '{}' похож на тот же аккаунт, что и '{}' (совпадают email/uuid) — теперь у вас два конфиг-каталога с одной подпиской Claude, а не два разных аккаунта.",
                    new_name, existing
                )
            }

            // import
            (Msg::ImportSourceNotDir(ref p), Lang::En) => {
                format!("Source '{}' is not a directory.", p)
            }
            (Msg::ImportSourceNotDir(ref p), Lang::Ru) => {
                format!("Источник '{}' не является директорией.", p)
            }
            (Msg::ImportSourceManaged, Lang::En) => {
                s("That path is already inside ~/.claude-switch/accounts/.")
            }
            (Msg::ImportSourceManaged, Lang::Ru) => {
                s("Этот путь уже внутри ~/.claude-switch/accounts/.")
            }
            (Msg::ImportSourceHoldsAccounts, Lang::En) => {
                s("That path holds ~/.claude-switch/accounts/, so it cannot be imported into it.")
            }
            (Msg::ImportSourceHoldsAccounts, Lang::Ru) => s(
                "Этот путь содержит ~/.claude-switch/accounts/, поэтому его нельзя импортировать туда.",
            ),
            (Msg::ImportMoveStandard, Lang::En) => s(
                "Not moving a directory that holds ~/.claude, the standard account. Import it without --move.",
            ),
            (Msg::ImportMoveStandard, Lang::Ru) => s(
                "Директория содержит ~/.claude, стандартный аккаунт, и не будет перемещена. Импортируйте её без --move.",
            ),
            (Msg::ImportFailed(ref e), Lang::En) => format!("Import failed: {}", e),
            (Msg::ImportFailed(ref e), Lang::Ru) => format!("Импорт не удался: {}", e),
            (Msg::ImportDone(ref n, ref p), Lang::En) => format!("Imported '{}' → {}", n, p),
            (Msg::ImportDone(ref n, ref p), Lang::Ru) => format!("Импортирован '{}' → {}", n, p),
            (Msg::ImportRekeyed, Lang::En) => s("Moved the Keychain token to the new location."),
            (Msg::ImportRekeyed, Lang::Ru) => s("Токен Keychain перенесён на новое место."),
            (Msg::ImportVerified(ref email), Lang::En) => format!("Verified identity: {}", email),
            (Msg::ImportVerified(ref email), Lang::Ru) => {
                format!("Личность подтверждена: {}", email)
            }

            // update
            (Msg::UpdateUpToDate(ref v), Lang::En) => {
                format!("Already on the latest version (v{}).", v)
            }
            (Msg::UpdateUpToDate(ref v), Lang::Ru) => format!("Уже последняя версия (v{}).", v),
            (Msg::UpdateAvailable(ref cur, ref new), Lang::En) => {
                format!("Update available: v{} → v{}", cur, new)
            }
            (Msg::UpdateAvailable(ref cur, ref new), Lang::Ru) => {
                format!("Доступно обновление: v{} → v{}", cur, new)
            }
            (Msg::UpdateDowngrading(ref cur, ref target), Lang::En) => {
                format!("Rolling back: v{} → v{}", cur, target)
            }
            (Msg::UpdateDowngrading(ref cur, ref target), Lang::Ru) => {
                format!("Откатываю: v{} → v{}", cur, target)
            }
            (Msg::UpdateInvalidVersion(ref v), Lang::En) => {
                format!(
                    "'{}' is not a valid version (expected X.Y.Z, e.g. 0.10.5).",
                    v
                )
            }
            (Msg::UpdateInvalidVersion(ref v), Lang::Ru) => format!(
                "'{}' — некорректная версия (ожидается X.Y.Z, например 0.10.5).",
                v
            ),
            (Msg::UpdateVersionNotFound(ref v), Lang::En) => {
                format!("No release v{} found on GitHub.", v)
            }
            (Msg::UpdateVersionNotFound(ref v), Lang::Ru) => {
                format!("Релиз v{} не найден на GitHub.", v)
            }
            (Msg::UpdateHintAvailable(ref cur, ref new), Lang::En) => format!(
                "\nA new version of claude-acc is available: v{} → v{}. Run 'claude-acc update' to update.",
                cur, new
            ),
            (Msg::UpdateHintAvailable(ref cur, ref new), Lang::Ru) => format!(
                "\nДоступна новая версия claude-acc: v{} → v{}. Обновитесь: claude-acc update.",
                cur, new
            ),
            (Msg::UpdateDownloading(ref v), Lang::En) => format!("Downloading v{}...", v),
            (Msg::UpdateDownloading(ref v), Lang::Ru) => format!("Скачиваю v{}...", v),
            (Msg::UpdateDone(ref v, ref p), Lang::En) => {
                format!("Updated to v{}: {}", v, p)
            }
            (Msg::UpdateDone(ref v, ref p), Lang::Ru) => format!("Обновлено до v{}: {}", v, p),
            (Msg::UpdateCheckFailed, Lang::En) => {
                s("Could not check for updates (network or API error).")
            }
            (Msg::UpdateCheckFailed, Lang::Ru) => {
                s("Не удалось проверить обновления (ошибка сети или API).")
            }
            (Msg::UpdateDownloadFailed, Lang::En) => s("Download failed."),
            (Msg::UpdateDownloadFailed, Lang::Ru) => s("Не удалось скачать."),
            (Msg::UpdateUnsupportedPlatform, Lang::En) => {
                s("No prebuilt binary for this platform. Build from source: cargo install --path .")
            }
            (Msg::UpdateUnsupportedPlatform, Lang::Ru) => s(
                "Нет готового бинарника для этой платформы. Соберите из исходников: cargo install --path .",
            ),
            (Msg::UpdateRepoUnknown, Lang::En) => {
                s("Update source unknown (no repository URL in the build).")
            }
            (Msg::UpdateRepoUnknown, Lang::Ru) => {
                s("Источник обновления неизвестен (нет URL репозитория в сборке).")
            }
            (Msg::UpdateReplaceFailed(ref e), Lang::En) => {
                format!("Could not replace the installed binary: {}", e)
            }
            (Msg::UpdateReplaceFailed(ref e), Lang::Ru) => {
                format!("Не удалось заменить установленный бинарник: {}", e)
            }
            (Msg::UpdateWrapperRefreshed, Lang::En) => s("Refreshed the claude wrapper."),
            (Msg::UpdateWrapperRefreshed, Lang::Ru) => s("Враппер claude обновлён."),
            (Msg::UpdateWrapperFailed(ref e), Lang::En) => format!(
                "The binary was updated, but the claude wrapper could not be refreshed: {}\nRun 'claude-acc install' to fix it.",
                e
            ),
            (Msg::UpdateWrapperFailed(ref e), Lang::Ru) => format!(
                "Бинарник обновлён, но враппер claude обновить не удалось: {}\nВыполните 'claude-acc install', чтобы починить.",
                e
            ),

            // statusline
            (Msg::StatuslineInstalled(ref acc, ref path), Lang::En) => format!(
                "Status line installed for account '{}': {}\n(Restart Claude Code to see it.)",
                acc, path
            ),
            (Msg::StatuslineInstalled(ref acc, ref path), Lang::Ru) => format!(
                "Панель установлена для аккаунта '{}': {}\n(Перезапустите Claude Code, чтобы увидеть.)",
                acc, path
            ),
            (Msg::StatuslineSettingsUnreadable(ref path), Lang::En) => format!(
                "Not changing {}: it could not be read as a JSON object, and rewriting it would lose what is in it. Fix it, then run this again.",
                path
            ),
            (Msg::StatuslineSettingsUnreadable(ref path), Lang::Ru) => format!(
                "{} не изменён: его не удалось прочитать как JSON-объект, а перезапись потеряла бы его содержимое. Исправьте файл и запустите команду снова.",
                path
            ),
            (Msg::StatuslineInstallFailed(ref e), Lang::En) => {
                format!("Could not install the status line: {}", e)
            }
            (Msg::StatuslineInstallFailed(ref e), Lang::Ru) => {
                format!("Не удалось установить панель: {}", e)
            }

            // usage
            (Msg::UsageHeader, Lang::En) => s("Claude Code usage:"),
            (Msg::UsageHeader, Lang::Ru) => s("Использование Claude Code:"),
            (Msg::UsageResetsIn(ref d), Lang::En) => format!("resets in {}", d),
            (Msg::UsageResetsIn(ref d), Lang::Ru) => format!("сброс через {}", d),
            (Msg::UsageAvailableNow, Lang::En) => s("available now"),
            (Msg::UsageAvailableNow, Lang::Ru) => s("доступно сейчас"),

            // sessions
            (Msg::SessionsHeader(ref dir), Lang::En) => format!("Sessions for {}:", dir),
            (Msg::SessionsHeader(ref dir), Lang::Ru) => format!("Сессии для {}:", dir),
            (Msg::SessionsHeaderAll, Lang::En) => s("Sessions across all projects:"),
            (Msg::SessionsHeaderAll, Lang::Ru) => s("Сессии по всем проектам:"),
            (Msg::SessionsEmpty, Lang::En) => s("No sessions found."),
            (Msg::SessionsEmpty, Lang::Ru) => s("Сессии не найдены."),
            (Msg::SessionsEmptyHere(ref dir), Lang::En) => format!(
                "No sessions for {}.\nUse 'claude-acc sessions --all' to list every project.",
                dir
            ),
            (Msg::SessionsEmptyHere(ref dir), Lang::Ru) => format!(
                "Нет сессий для {}.\nПосмотреть все проекты: 'claude-acc sessions --all'.",
                dir
            ),
            (Msg::SessionsNewestCopy, Lang::En) => s("← newest copy"),
            (Msg::SessionsNewestCopy, Lang::Ru) => s("← свежая копия"),
            (Msg::SessionsDuplicateNote, Lang::En) => s(
                "The same session id appears in more than one account — those are separate\ncopies that have drifted apart. 'claude --resume' only ever sees the copy in\nthe account it runs under.",
            ),
            (Msg::SessionsDuplicateNote, Lang::Ru) => s(
                "Один и тот же id сессии есть в нескольких аккаунтах — это отдельные копии,\nкоторые разошлись. 'claude --resume' видит только копию того аккаунта, под\nкоторым запущен.",
            ),
            (Msg::SessionsHintResume, Lang::En) => {
                s("Resume one:  claude-acc run <account> --resume <id>")
            }
            (Msg::SessionsHintResume, Lang::Ru) => {
                s("Продолжить:  claude-acc run <account> --resume <id>")
            }

            // session copy
            (Msg::SessionNotFound(ref id), Lang::En) => format!(
                "No session '{}' in any account.\nList them: claude-acc sessions --all",
                id
            ),
            (Msg::SessionNotFound(ref id), Lang::Ru) => format!(
                "Сессии '{}' нет ни в одном аккаунте.\nСписок: claude-acc sessions --all",
                id
            ),
            (Msg::SessionSourceUnknown(ref acc, ref id), Lang::En) => {
                format!("Account '{}' holds no copy of session '{}'.", acc, id)
            }
            (Msg::SessionSourceUnknown(ref acc, ref id), Lang::Ru) => {
                format!("В аккаунте '{}' нет копии сессии '{}'.", acc, id)
            }
            (Msg::SessionAlreadyThere(ref id, ref acc), Lang::En) => format!(
                "Session '{}' already lives in '{}' — nothing to copy.",
                id, acc
            ),
            (Msg::SessionAlreadyThere(ref id, ref acc), Lang::Ru) => {
                format!("Сессия '{}' и так в '{}' — копировать нечего.", id, acc)
            }
            (Msg::SessionAmbiguousNeedsFrom(ref id), Lang::En) => format!(
                "Several accounts hold session '{}'. Say which one with --from <account>\n(--force can't guess: the copies have drifted apart).",
                id
            ),
            (Msg::SessionAmbiguousNeedsFrom(ref id), Lang::Ru) => format!(
                "Сессия '{}' есть в нескольких аккаунтах. Укажите источник: --from <account>\n(--force не может выбрать сам: копии разошлись).",
                id
            ),
            (Msg::SessionPickSource, Lang::En) => {
                s("Several accounts hold this session. Which copy do you want to copy from?")
            }
            (Msg::SessionPickSource, Lang::Ru) => {
                s("Эта сессия есть в нескольких аккаунтах. Из какой копии копировать?")
            }
            (Msg::SessionPickPrompt, Lang::En) => s("Number (Enter to cancel): "),
            (Msg::SessionPickPrompt, Lang::Ru) => s("Номер (Enter — отмена): "),
            (Msg::SessionOverwriteWarn(ref acc), Lang::En) => format!(
                "'{}' already has a copy of this session — it will be overwritten:",
                acc
            ),
            (Msg::SessionOverwriteWarn(ref acc), Lang::Ru) => format!(
                "В '{}' уже есть копия этой сессии — она будет перезаписана:",
                acc
            ),
            (Msg::SessionLabelSource, Lang::En) => s("← copying this one"),
            (Msg::SessionLabelSource, Lang::Ru) => s("← копируем эту"),
            (Msg::SessionLabelReplaced, Lang::En) => s("← will be replaced"),
            (Msg::SessionLabelReplaced, Lang::Ru) => s("← будет заменена"),
            (Msg::SessionCostNote, Lang::En) => s(
                "Note: the prompt cache is per-account, so the first message after resuming\nunder another account re-sends the whole transcript — slower and more expensive\nthan a normal turn.",
            ),
            (Msg::SessionCostNote, Lang::Ru) => s(
                "Замечание: кэш промпта привязан к аккаунту, поэтому первое сообщение после\nпродолжения под другим аккаунтом отправит весь транскрипт заново — дольше и\nдороже обычного хода.",
            ),
            (Msg::SessionConfirmCopy(ref from, ref to), Lang::En) => {
                format!("Copy it from '{}' to '{}'? [y/N] ", from, to)
            }
            (Msg::SessionConfirmCopy(ref from, ref to), Lang::Ru) => {
                format!("Скопировать из '{}' в '{}'? [y/N] ", from, to)
            }
            (Msg::SessionConfirmOverwrite(ref from, ref to), Lang::En) => {
                format!(
                    "Overwrite the copy in '{}' with the one from '{}'? [y/N] ",
                    to, from
                )
            }
            (Msg::SessionConfirmOverwrite(ref from, ref to), Lang::Ru) => {
                format!("Перезаписать копию в '{}' копией из '{}'? [y/N] ", to, from)
            }
            (Msg::SessionCancelled, Lang::En) => s("Cancelled. Nothing was copied."),
            (Msg::SessionCancelled, Lang::Ru) => s("Отменено. Ничего не скопировано."),
            (Msg::SessionCopied(ref id, ref from, ref to, ref size), Lang::En) => format!(
                "Copied session {} from '{}' to '{}' ({}).",
                id, from, to, size
            ),
            (Msg::SessionCopied(ref id, ref from, ref to, ref size), Lang::Ru) => format!(
                "Сессия {} скопирована из '{}' в '{}' ({}).",
                id, from, to, size
            ),
            (Msg::SessionCopiedSubagents(n), Lang::En) => {
                format!("Also copied {} subagent transcript(s).", n)
            }
            (Msg::SessionCopiedSubagents(n), Lang::Ru) => {
                format!("Также скопировано транскриптов сабагентов: {}.", n)
            }
            (Msg::SessionResumeHint(ref acc, ref id), Lang::En) => {
                format!("Continue it:  claude-acc run {} --resume {}", acc, id)
            }
            (Msg::SessionResumeHint(ref acc, ref id), Lang::Ru) => {
                format!("Продолжить:  claude-acc run {} --resume {}", acc, id)
            }
            (Msg::SessionCopyFailed(ref e), Lang::En) => {
                format!("Could not copy the session: {}", e)
            }
            (Msg::SessionCopyFailed(ref e), Lang::Ru) => {
                format!("Не удалось скопировать сессию: {}", e)
            }

            // run --resume across accounts
            (Msg::ResumeNotHere(ref id, ref acc), Lang::En) => format!(
                "Session {} isn't in account '{}', but another account has it:",
                id, acc
            ),
            (Msg::ResumeNotHere(ref id, ref acc), Lang::Ru) => format!(
                "Сессии {} нет в аккаунте '{}', но она есть в другом:",
                id, acc
            ),
            (Msg::ResumeCopyConfirm(ref from, ref to), Lang::En) => {
                format!("Copy it from '{}' into '{}' and resume? [y/N] ", from, to)
            }
            (Msg::ResumeCopyConfirm(ref from, ref to), Lang::Ru) => {
                format!("Скопировать из '{}' в '{}' и продолжить? [y/N] ", from, to)
            }
            (Msg::ResumeContinuingWithout, Lang::En) => {
                s("Starting claude anyway — it won't find that session here.")
            }
            (Msg::ResumeContinuingWithout, Lang::Ru) => {
                s("Запускаю claude — эту сессию он здесь не найдёт.")
            }
            (Msg::ResumeContinuingLocal(ref acc), Lang::En) => {
                format!("Keeping the copy already in '{}'.", acc)
            }
            (Msg::ResumeContinuingLocal(ref acc), Lang::Ru) => {
                format!("Оставляю копию, которая уже есть в '{}'.", acc)
            }
            (Msg::ResumeCopied(ref from, ref to), Lang::En) => {
                format!("Copied from '{}' into '{}'. Starting claude...", from, to)
            }
            (Msg::ResumeCopied(ref from, ref to), Lang::Ru) => {
                format!("Скопировано из '{}' в '{}'. Запускаю claude...", from, to)
            }
            (Msg::ResumeSeveralCopies(ref id), Lang::En) => format!(
                "Session {} exists in more than one account. Which copy do you want to resume?",
                id
            ),
            (Msg::ResumeSeveralCopies(ref id), Lang::Ru) => format!(
                "Сессия {} есть в нескольких аккаунтах. Какую копию продолжить?",
                id
            ),
            (Msg::ResumePickThisAccount, Lang::En) => s("this account"),
            (Msg::ResumePickThisAccount, Lang::Ru) => s("этот аккаунт"),
            (Msg::ResumePickNoChoice(ref acc), Lang::En) => {
                format!("No choice made — keeping the copy in '{}'.", acc)
            }
            (Msg::ResumePickNoChoice(ref acc), Lang::Ru) => {
                format!("Выбор не сделан — оставляю копию в '{}'.", acc)
            }
            (Msg::ResumePickNewest, Lang::En) => s("newest"),
            (Msg::ResumePickNewest, Lang::Ru) => s("самая свежая"),

            // resume hook toggle
            (Msg::ResumeHookState(ref v), Lang::En) => {
                format!("Resume check in the claude wrapper: {}", v)
            }
            (Msg::ResumeHookState(ref v), Lang::Ru) => {
                format!("Проверка --resume во враппере claude: {}", v)
            }
            (Msg::ResumeHookSet(ref v), Lang::En) => {
                format!("Resume check in the claude wrapper: {}", v)
            }
            (Msg::ResumeHookSet(ref v), Lang::Ru) => {
                format!("Проверка --resume во враппере claude: {}", v)
            }
            (Msg::ResumeHookExplainOn, Lang::En) => {
                s("Plain 'claude --resume <id>' will now offer a session another account holds.")
            }
            (Msg::ResumeHookExplainOff, Lang::En) => s(
                "Plain 'claude --resume <id>' now goes straight through.\n'claude-acc run <account> --resume <id>' still checks.",
            ),
            (Msg::ResumeHookExplainOn, Lang::Ru) => s(
                "Обычный 'claude --resume <id>' теперь предложит сессию, лежащую в другом аккаунте.",
            ),
            (Msg::ResumeHookExplainOff, Lang::Ru) => s(
                "Обычный 'claude --resume <id>' теперь проходит без вопросов.\n'claude-acc run <account> --resume <id>' по-прежнему проверяет.",
            ),
            (Msg::ResumeHookEnvOverride, Lang::En) => {
                s("Currently off for this shell: CLAUDE_ACC_NO_RESUME_HOOK is set.")
            }
            (Msg::ResumeHookEnvOverride, Lang::Ru) => {
                s("Сейчас выключено для этой оболочки: задана CLAUDE_ACC_NO_RESUME_HOOK.")
            }
            (Msg::ResumeHookHint, Lang::En) => s("Change it:  claude-acc resume-hook on|off"),
            (Msg::ResumeHookHint, Lang::Ru) => s("Изменить:  claude-acc resume-hook on|off"),
            (Msg::ResumeHookInvalid(ref v), Lang::En) => {
                format!("Expected 'on' or 'off', got '{}'.", v)
            }
            (Msg::ResumeHookInvalid(ref v), Lang::Ru) => {
                format!("Ожидалось 'on' или 'off', получено '{}'.", v)
            }
            (Msg::ResumeHookWriteFailed(ref e), Lang::En) => {
                format!("Could not save the setting: {}", e)
            }
            (Msg::ResumeHookWriteFailed(ref e), Lang::Ru) => {
                format!("Не удалось сохранить настройку: {}", e)
            }

            // desktop
            (Msg::DesktopUnsupported, Lang::En) => {
                s("Desktop profiles are macOS-only for now. Windows and Linux: see issue #75.")
            }
            (Msg::DesktopUnsupported, Lang::Ru) => {
                s("Профили десктопа пока только для macOS. Windows и Linux — см. issue #75.")
            }
            (Msg::DesktopAppNotFound, Lang::En) => {
                s("Claude.app not found in /Applications or ~/Applications. \
                 Set CLAUDE_ACC_DESKTOP_APP to its path.")
            }
            (Msg::DesktopAppNotFound, Lang::Ru) => {
                s("Claude.app не найден в /Applications или ~/Applications. \
                 Укажите путь в CLAUDE_ACC_DESKTOP_APP.")
            }
            (Msg::DesktopNoDefault, Lang::En) => {
                s("'default' isn't a desktop profile — that's the app's own, \
                 which you open as usual.")
            }
            (Msg::DesktopNoDefault, Lang::Ru) => {
                s("'default' — не профиль десктопа: это собственный профиль \
                 приложения, откройте его как обычно.")
            }
            (Msg::DesktopExists(ref n), Lang::En) => {
                format!("Desktop profile '{}' already exists.", n)
            }
            (Msg::DesktopExists(ref n), Lang::Ru) => {
                format!("Профиль десктопа '{}' уже существует.", n)
            }
            (Msg::DesktopNotFound(ref n), Lang::En) => format!(
                "Desktop profile '{}' not found. Create it: claude-acc desktop add {}",
                n, n
            ),
            (Msg::DesktopNotFound(ref n), Lang::Ru) => format!(
                "Профиль десктопа '{}' не найден. Создать: claude-acc desktop add {}",
                n, n
            ),
            (Msg::DesktopCreateFailed(ref e), Lang::En) => {
                format!("Could not create the profile directory: {}", e)
            }
            (Msg::DesktopCreateFailed(ref e), Lang::Ru) => {
                format!("Не удалось создать директорию профиля: {}", e)
            }
            (Msg::DesktopCreated(ref n), Lang::En) => {
                format!("Desktop profile '{}' created. Opening Claude on it...", n)
            }
            (Msg::DesktopCreated(ref n), Lang::Ru) => {
                format!("Профиль десктопа '{}' создан. Открываю Claude на нём...", n)
            }
            (Msg::DesktopSignInHint, Lang::En) => {
                s("It opens signed out — sign in there with the account for this profile.")
            }
            (Msg::DesktopSignInHint, Lang::Ru) => {
                s("Оно откроется без входа — войдите там под аккаунтом для этого профиля.")
            }
            (Msg::DesktopDiskNote, Lang::En) => s(
                "The profile is fully isolated, so the app would re-download \
                 its whole runtime into it — about 10.5 GB. To skip that, \
                 clone it instead (free, on APFS):",
            ),
            (Msg::DesktopDiskNote, Lang::Ru) => {
                s("Профиль полностью изолирован, поэтому приложение заново \
                 скачало бы в него весь рантайм — около 10.5 ГБ. Чтобы этого \
                 избежать, склонируйте его (на APFS это бесплатно):")
            }
            (Msg::DesktopDiskHint(ref n), _) => {
                format!("  claude-acc desktop clone-runtime {}", n)
            }
            (Msg::DesktopHintRun(ref n), Lang::En) => {
                format!("Open it again later:  claude-acc desktop run {}", n)
            }
            (Msg::DesktopHintRun(ref n), Lang::Ru) => {
                format!("Открыть его позже:  claude-acc desktop run {}", n)
            }
            (Msg::DesktopListEmpty, Lang::En) => {
                s("No desktop profiles. Add one: claude-acc desktop add <name>")
            }
            (Msg::DesktopListEmpty, Lang::Ru) => {
                s("Нет профилей десктопа. Добавьте: claude-acc desktop add <name>")
            }
            (Msg::DesktopListHeader, Lang::En) => s("Claude Desktop profiles:"),
            (Msg::DesktopListHeader, Lang::Ru) => s("Профили Claude Desktop:"),
            (Msg::DesktopSignedIn, Lang::En) => s("(signed in)"),
            (Msg::DesktopSignedIn, Lang::Ru) => s("(выполнен вход)"),
            (Msg::DesktopSignedOut, Lang::En) => s("(signed out)"),
            (Msg::DesktopSignedOut, Lang::Ru) => s("(вход не выполнен)"),
            (Msg::DesktopStandard, Lang::En) => s("(the app's own profile)"),
            (Msg::DesktopStandard, Lang::Ru) => s("(собственный профиль приложения)"),
            (Msg::DesktopLaunching(ref n), Lang::En) => {
                format!("Opening Claude on profile '{}'...", n)
            }
            (Msg::DesktopLaunching(ref n), Lang::Ru) => {
                format!("Открываю Claude на профиле '{}'...", n)
            }
            (Msg::DesktopLaunchFailed(ref e), Lang::En) => format!("Could not open Claude: {}", e),
            (Msg::DesktopLaunchFailed(ref e), Lang::Ru) => {
                format!("Не удалось открыть Claude: {}", e)
            }
            (Msg::DesktopRemoveWarn(ref n), Lang::En) => format!(
                "This deletes the whole profile '{}' — its sign-in, its \
                 settings and its MCP servers. Quit that window first.",
                n
            ),
            (Msg::DesktopRemoveWarn(ref n), Lang::Ru) => format!(
                "Профиль '{}' будет удалён целиком — вход, настройки и \
                 MCP-серверы. Сначала закройте его окно.",
                n
            ),
            (Msg::DesktopRemoveConfirm(ref n), Lang::En) => {
                format!("Delete profile '{}'? [y/N] ", n)
            }
            (Msg::DesktopRemoveConfirm(ref n), Lang::Ru) => {
                format!("Удалить профиль '{}'? [y/N] ", n)
            }
            (Msg::DesktopRemoveCancelled, Lang::En) => s("Cancelled."),
            (Msg::DesktopRemoveCancelled, Lang::Ru) => s("Отменено."),
            (Msg::DesktopRemoveFailed(ref e), Lang::En) => {
                format!("Could not delete the profile: {}", e)
            }
            (Msg::DesktopRemoveFailed(ref e), Lang::Ru) => {
                format!("Не удалось удалить профиль: {}", e)
            }
            (Msg::DesktopRemoved(ref n), Lang::En) => format!("Desktop profile '{}' deleted.", n),
            (Msg::DesktopRemoved(ref n), Lang::Ru) => format!("Профиль десктопа '{}' удалён.", n),
            (Msg::DesktopCloneNoSource(ref n), Lang::En) => {
                format!("{} has no claude_desktop_config.json to copy.", n)
            }
            (Msg::DesktopCloneNoSource(ref n), Lang::Ru) => {
                format!(
                    "В {} нет claude_desktop_config.json — копировать нечего.",
                    n
                )
            }
            (Msg::DesktopCloneKeep, Lang::En) => {
                s("This profile already has a claude_desktop_config.json. \
                 Replace it with --force.")
            }
            (Msg::DesktopCloneKeep, Lang::Ru) => {
                s("У этого профиля уже есть claude_desktop_config.json. \
                 Заменить — с --force.")
            }
            (Msg::DesktopCloneDone(ref n), Lang::En) => {
                format!("MCP servers and preferences copied from {}.", n)
            }
            (Msg::DesktopCloneDone(ref n), Lang::Ru) => {
                format!("MCP-серверы и настройки скопированы из {}.", n)
            }
            (Msg::DesktopCloneAuthNote, Lang::En) => s(
                "Server definitions only — any that sign in separately will \
                 ask for that again in the new profile.",
            ),
            (Msg::DesktopCloneAuthNote, Lang::Ru) => {
                s("Скопированы только описания серверов — те, что логинятся \
                 отдельно, попросят вход и в новом профиле.")
            }
            (Msg::DesktopCloneFailed(ref e), Lang::En) => {
                format!("Could not copy the config: {}", e)
            }
            (Msg::DesktopCloneFailed(ref e), Lang::Ru) => {
                format!("Не удалось скопировать конфиг: {}", e)
            }
            (Msg::DesktopUsageHeader, Lang::En) => s("Claude Desktop usage:"),
            (Msg::DesktopUsageHeader, Lang::Ru) => s("Использование Claude Desktop:"),
            (Msg::DesktopKeychainNote, Lang::En) => s(
                "macOS will now ask for your login keychain password: reading a \
                 profile's account and usage means decrypting its token, and the \
                 key for that lives in the 'Claude Safe Storage' keychain entry. \
                 Declining only costs you this listing.",
            ),
            (Msg::DesktopKeychainNote, Lang::Ru) => s(
                "Сейчас macOS запросит пароль от связки ключей «Вход»: чтобы \
                 узнать аккаунт и расход профиля, нужно расшифровать его токен, \
                 а ключ для этого лежит в записи «Claude Safe Storage». Если \
                 отказать, не будет только этого списка.",
            ),
            (Msg::DesktopKeychainDenied, Lang::En) => {
                s("no keychain access — the account behind this profile stays unknown")
            }
            (Msg::DesktopKeychainDenied, Lang::Ru) => {
                s("нет доступа к связке ключей — аккаунт профиля остаётся неизвестен")
            }
            (Msg::DesktopTokenUnreadable, Lang::En) => {
                s("credentials could not be read — the app may have changed their format")
            }
            (Msg::DesktopTokenUnreadable, Lang::Ru) => {
                s("не удалось прочитать креды — приложение могло сменить их формат")
            }
            (Msg::DesktopTokenExpired, Lang::En) => {
                s("credentials have expired — open this profile to refresh them")
            }
            (Msg::DesktopTokenExpired, Lang::Ru) => {
                s("креды истекли — откройте этот профиль, чтобы обновить их")
            }
            (Msg::DesktopQuitFirst, Lang::En) => s(
                "Quit Claude before signing in. Signing in finishes through a \
                 claude:// link, and the system hands that to whichever \
                 instance is registered for it — with another one open, the \
                 new profile never receives it. Currently open:",
            ),
            (Msg::DesktopQuitFirst, Lang::Ru) => s(
                "Закройте Claude перед входом. Вход завершается переходом по \
                 ссылке claude://, а её система отдаёт тому экземпляру, что \
                 зарегистрирован на неё, — при другом открытом окне новый \
                 профиль её просто не получит. Сейчас открыто:",
            ),
            (Msg::DesktopRunningInstance(ref pid, ref what), Lang::En) => {
                format!("  pid {}  —  {}", pid, what)
            }
            (Msg::DesktopRunningInstance(ref pid, ref what), Lang::Ru) => {
                format!("  pid {}  —  {}", pid, what)
            }
            (Msg::DesktopQuitFirstHint, Lang::En) => s(
                "Quit them, sign in, and after that profiles open side by side \
                 as usual. To go ahead anyway: --force",
            ),
            (Msg::DesktopQuitFirstHint, Lang::Ru) => {
                s("Закройте их, войдите — после этого профили открываются \
                 одновременно как обычно. Всё равно продолжить: --force")
            }
            (Msg::DesktopSignInForced, Lang::En) => {
                s("Claude is already running; --force given, so the sign-in may not arrive.")
            }
            (Msg::DesktopSignInForced, Lang::Ru) => {
                s("Claude уже запущен; передан --force, так что вход может не дойти.")
            }
            (Msg::DesktopIdentityMacOnly, Lang::En) => s(
                "Reading a profile's account is macOS-only for now: the key to \
                 its token lives in the Keychain, and the Windows and Linux \
                 equivalents aren't implemented. See issue #75.",
            ),
            (Msg::DesktopIdentityMacOnly, Lang::Ru) => s(
                "Определение аккаунта профиля пока только для macOS: ключ к \
                 его токену лежит в связке ключей, а аналоги для Windows и \
                 Linux не реализованы. См. issue #75.",
            ),
            (Msg::DesktopStorePackage, Lang::En) => s(
                "Claude Desktop is installed from the Microsoft Store, which \
                 can't be opened on a separate profile: its executable can \
                 only be started through the Store's own activation, and the \
                 package redirects file paths. The installer from \
                 claude.com/download can. See issue #75.",
            ),
            (Msg::DesktopStorePackage, Lang::Ru) => {
                s("Claude Desktop установлен из Microsoft Store, а такую \
                 установку нельзя открыть на отдельном профиле: её \
                 исполняемый файл запускается только через активацию Store, \
                 а пакет подменяет пути к файлам. Установщик с \
                 claude.com/download — можно. См. issue #75.")
            }
            (Msg::DesktopRuntimeNoSource(ref n), Lang::En) => {
                format!("{} has no downloaded runtime to clone.", n)
            }
            (Msg::DesktopRuntimeNoSource(ref n), Lang::Ru) => {
                format!("В {} нет скачанного рантайма — клонировать нечего.", n)
            }
            (Msg::DesktopRuntimeKeep, Lang::En) => {
                s("This profile already has a downloaded runtime. Replace it \
                 with --force.")
            }
            (Msg::DesktopRuntimeKeep, Lang::Ru) => {
                s("У этого профиля уже есть скачанный рантайм. Заменить — с \
                 --force.")
            }
            (Msg::DesktopRuntimeWouldCopy, Lang::En) => s(
                "The profile is on a different filesystem from the source, so \
                 this would copy every byte instead of cloning it — the \
                 opposite of the point. Not done.",
            ),
            (Msg::DesktopRuntimeWouldCopy, Lang::Ru) => {
                s("Профиль лежит на другой файловой системе, чем источник, \
                 поэтому вместо клонирования скопировался бы каждый байт — \
                 ровно наоборот от смысла. Не выполнено.")
            }
            (Msg::DesktopRuntimeCloned(ref n, ref size, ref from), Lang::En) => format!(
                "Cloned {} runtime component(s), {} logical, from {}.",
                n, size, from
            ),
            (Msg::DesktopRuntimeCloned(ref n, ref size, ref from), Lang::Ru) => format!(
                "Склонировано компонентов рантайма: {}, логически {}, из {}.",
                n, size, from
            ),
            (Msg::DesktopRuntimeCost(ref size), Lang::En) => {
                format!("Disk actually used: {}.", size)
            }
            (Msg::DesktopRuntimeCost(ref size), Lang::Ru) => {
                format!("Реально занято на диске: {}.", size)
            }
            (Msg::DesktopRuntimeCostUnknown, Lang::En) => {
                s("Couldn't measure what it cost on disk.")
            }
            (Msg::DesktopRuntimeCostUnknown, Lang::Ru) => {
                s("Не удалось измерить, во сколько это обошлось на диске.")
            }
            (Msg::DesktopRuntimeUnverified, Lang::En) => s(
                "Whether the app accepts a pre-seeded runtime is untested — \
                 if this profile misbehaves, delete its vm_bundles/, \
                 claude-code/ and claude-code-vm/, and it will fetch its own.",
            ),
            (Msg::DesktopRuntimeUnverified, Lang::Ru) => {
                s("Примет ли приложение подложенный рантайм — не проверено: \
                 если профиль поведёт себя странно, удалите его vm_bundles/, \
                 claude-code/ и claude-code-vm/, и он скачает свои.")
            }
            (Msg::DesktopRuntimeFailed(ref e), Lang::En) => {
                format!("Could not clone the runtime: {}", e)
            }
            (Msg::DesktopRuntimeFailed(ref e), Lang::Ru) => {
                format!("Не удалось склонировать рантайм: {}", e)
            }
            (Msg::DesktopNotSignedIn, Lang::En) => s("not signed in"),
            (Msg::DesktopNotSignedIn, Lang::Ru) => s("вход не выполнен"),
            (Msg::DesktopIdentityHint, Lang::En) => {
                s("  Which account each is signed in as:  claude-acc desktop usage")
            }
            (Msg::DesktopIdentityHint, Lang::Ru) => {
                s("  Под каким аккаунтом каждый:  claude-acc desktop usage")
            }

            // vscode
            // identity lock
            (Msg::LockDone(ref n, ref who), Lang::En) => format!(
                "Account '{}' pinned to {}.\n  A later login as anyone else \
                 will show up in `claude-acc doctor` as drift.",
                n, who
            ),
            (Msg::LockDone(ref n, ref who), Lang::Ru) => format!(
                "Аккаунт '{}' закреплён за {}.\n  Если позже войти под кем-то \
                 другим, `claude-acc doctor` покажет расхождение.",
                n, who
            ),
            (Msg::LockAlready(ref n, ref who), Lang::En) => {
                format!("Account '{}' is already pinned to {}.", n, who)
            }
            (Msg::LockAlready(ref n, ref who), Lang::Ru) => {
                format!("Аккаунт '{}' уже закреплён за {}.", n, who)
            }
            (Msg::LockWouldReplace(ref n, ref old, ref new), Lang::En) => format!(
                "Account '{}' is pinned to {}, but is signed in as {}.\n  \
                 That is drift — the thing the pin exists to report. If the \
                 new identity is the one you want here, re-pin deliberately: \
                 claude-acc lock {} --force",
                n, old, new, n
            ),
            (Msg::LockWouldReplace(ref n, ref old, ref new), Lang::Ru) => format!(
                "Аккаунт '{}' закреплён за {}, а вход выполнен под {}.\n  \
                 Это и есть расхождение, ради которого закрепление и делается. \
                 Если новая личность здесь и нужна — закрепите её осознанно: \
                 claude-acc lock {} --force",
                n, old, new, n
            ),
            (Msg::LockNoIdentity(ref n), Lang::En) => format!(
                "Account '{}' has no signed-in identity to pin. Log in first: \
                 claude-acc login {}",
                n, n
            ),
            (Msg::LockNoIdentity(ref n), Lang::Ru) => format!(
                "У аккаунта '{}' нет личности, которую можно закрепить — вход \
                 не выполнен. Сначала: claude-acc login {}",
                n, n
            ),
            (Msg::LockWriteFailed(ref e), Lang::En) => {
                format!("Could not write the pin: {}", e)
            }
            (Msg::LockWriteFailed(ref e), Lang::Ru) => {
                format!("Не удалось записать закрепление: {}", e)
            }
            (Msg::DoctorLockDrift(ref exp, ref act), Lang::En) => {
                format!("⚠ DRIFT: pinned to {}, signed in as {}", exp, act)
            }
            (Msg::DoctorLockDrift(ref exp, ref act), Lang::Ru) => {
                format!("⚠ РАСХОЖДЕНИЕ: закреплён за {}, вход под {}", exp, act)
            }
            (Msg::LockCorrupt(ref n, ref p, ref n2), Lang::En) => format!(
                "Account '{}' has a pin that cannot be read: {}\n  Not \
                 replacing it — a corrupted pin is how this protection gets \
                 switched off unnoticed. Inspect it, then re-pin on purpose: \
                 claude-acc lock {} --force",
                n, p, n2
            ),
            (Msg::LockCorrupt(ref n, ref p, ref n2), Lang::Ru) => format!(
                "У аккаунта '{}' закрепление не читается: {}\n  Не заменяю — \
                 повреждённое закрепление это и есть способ незаметно \
                 отключить защиту. Посмотрите файл, потом закрепите осознанно: \
                 claude-acc lock {} --force",
                n, p, n2
            ),
            (Msg::DoctorLockCorrupt, Lang::En) => {
                s("⚠ pin unreadable — the drift check is off for this account")
            }
            (Msg::DoctorLockCorrupt, Lang::Ru) => {
                s("⚠ закрепление не читается — проверка расхождений для этого аккаунта не работает")
            }
            (Msg::DoctorLockUnknown, Lang::En) => s("pinned, but not signed in"),
            (Msg::DoctorLockUnknown, Lang::Ru) => s("закреплён, но вход не выполнен"),
            (Msg::DoctorDriftHint, Lang::En) => s(
                "Drift means this directory is signed in as an account it was \
                 not pinned to — work done here would go to the wrong one. Put \
                 it back with `claude-acc login <name>`, or accept the new \
                 identity with `claude-acc lock <name> --force`.",
            ),
            (Msg::DoctorDriftHint, Lang::Ru) => s(
                "Расхождение значит, что каталог залогинен под аккаунтом, за \
                 которым он не закреплён, — работа отсюда уйдёт не туда. \
                 Вернуть: `claude-acc login <name>`. Принять новую личность: \
                 `claude-acc lock <name> --force`.",
            ),
            (Msg::UsageFromCache(secs), Lang::En) => format!(
                "API unreachable — showing Claude Code's own reading, taken {}",
                relative_time(secs, Lang::En)
            ),
            (Msg::UsageFromCache(secs), Lang::Ru) => format!(
                "API недоступен — показываем замер самого Claude Code, сделанный {}",
                relative_time(secs, Lang::Ru)
            ),
            (Msg::UsageWindowHasReset, Lang::En) => {
                s("window has reset since — the saved figure is the old one")
            }
            (Msg::UsageWindowHasReset, Lang::Ru) => {
                s("окно с тех пор обнулилось — сохранённая цифра от прошлого")
            }
            (Msg::ChromeState(ref account, ref state), Lang::En) => {
                format!("  {}  Claude in Chrome: {}", account, state)
            }
            (Msg::ChromeState(ref account, ref state), Lang::Ru) => {
                format!("  {}  Claude in Chrome: {}", account, state)
            }
            (Msg::ChromeSet(ref account, on), Lang::En) => format!(
                "  {}  Claude in Chrome: {} (restart any session in that account)",
                account,
                if on { "on" } else { "off" }
            ),
            (Msg::ChromeSet(ref account, on), Lang::Ru) => format!(
                "  {}  Claude in Chrome: {} (перезапустите сессии этого аккаунта)",
                account,
                if on { "on" } else { "off" }
            ),
            (Msg::ChromeRefused(ref account, ref said), Lang::En) => {
                format!("  {}  Claude Code refused: {}", account, said)
            }
            (Msg::ChromeRefused(ref account, ref said), Lang::Ru) => {
                format!("  {}  Claude Code отказался: {}", account, said)
            }
            (Msg::ChromeClaudeMissing(ref why), Lang::En) => format!(
                "chrome: could not run `claude` — the write goes through its own \
                 edit-chrome-settings, so Claude Code has to be on PATH ({})",
                why
            ),
            (Msg::ChromeClaudeMissing(ref why), Lang::Ru) => format!(
                "chrome: не удалось запустить `claude` — запись идёт через его же \
                 edit-chrome-settings, поэтому Claude Code должен быть в PATH ({})",
                why
            ),
            (Msg::ChromeNoStandardAccount, Lang::En) => {
                s("chrome: no standard ~/.claude/ account on this machine")
            }
            (Msg::ChromeNoStandardAccount, Lang::Ru) => {
                s("chrome: на этой машине нет стандартного аккаунта ~/.claude/")
            }
            (Msg::DoctorChromeOff(ref names), Lang::En) => format!(
                "Claude in Chrome is off in: {}. Claude Code keeps that switch \
                 per config dir, so the browser tools stay missing there until \
                 it is turned on: `claude-acc chrome <account> --on`, from a \
                 shell outside a Claude Code session.",
                names
            ),
            (Msg::DoctorStrayEntries(ref names, ref dir), Lang::En) => format!(
                "Not accounts, in {}: {}. Nothing here created those, and no \
                 command here can act on them — `remove` takes an account \
                 directory and nothing else — so clearing them up is yours \
                 to do.",
                dir, names
            ),
            (Msg::DoctorStrayEntries(ref names, ref dir), Lang::Ru) => format!(
                "Это не аккаунты, лежит в {}: {}. Их здесь никто не создавал, \
                 и сделать с ними отсюда нельзя ничего — `remove` принимает \
                 только папку аккаунта, — так что убирать их вам.",
                dir, names
            ),
            (Msg::DoctorLinkedEntries(ref names, ref dir), Lang::En) => format!(
                "Symlinks, in {}: {}. `run` and `remove` follow one, while \
                 `list` skips it and the GUI refuses account storage behind \
                 a symlink outright — so make it a real directory if it is \
                 meant to be an account. Removing it should remove the link, \
                 not whatever it leads to.",
                dir, names
            ),
            (Msg::DoctorLinkedEntries(ref names, ref dir), Lang::Ru) => format!(
                "Это симлинки, лежат в {}: {}. `run` и `remove` по ним идут, \
                 а `list` их пропускает, GUI же отказывается от хранилища за \
                 симлинком наотрез — так что если это задумано как аккаунт, \
                 сделайте настоящий каталог. Удалять, если решите, нужно сам \
                 симлинк, а не то, куда он ведёт.",
                dir, names
            ),
            (Msg::DoctorChromeOff(ref names), Lang::Ru) => format!(
                "Claude in Chrome выключен в: {}. Claude Code хранит этот \
                 переключатель отдельно для каждой config-папки, поэтому \
                 браузерные инструменты там не появятся, пока его не включить: \
                 `claude-acc chrome <аккаунт> --on`, из оболочки вне сессии \
                 Claude Code.",
                names
            ),
            // Two separate sentences rather than one with a hole in it: an
            // override pointing at a path and an override set to the empty
            // string put the credentials in different places, and the second
            // has no path to name.
            (Msg::DoctorCredentialStoreShared(ref dir), Lang::En) => format!(
                "CLAUDE_SECURESTORAGE_CONFIG_DIR is set to {}, so every account \
                 shares one stored credential instead of having its own. \
                 Whichever account signed in last is the one the Keychain \
                 holds, which is why accounts above may report the same \
                 identity. Unset it to get per-account credentials back.",
                dir
            ),
            (Msg::DoctorCredentialStoreShared(ref dir), Lang::Ru) => format!(
                "CLAUDE_SECURESTORAGE_CONFIG_DIR выставлена в {}, поэтому все \
                 аккаунты делят одну сохранённую запись вместо собственной. \
                 В Keychain лежат креды того аккаунта, под которым логинились \
                 последними — отсюда и одинаковые личности в строках выше. \
                 Снимите переменную, чтобы вернуть раздельные креды.",
                dir
            ),
            (Msg::DoctorCredentialStoreLegacy, Lang::En) => s(
                "CLAUDE_SECURESTORAGE_CONFIG_DIR is set but empty, which makes \
                 Claude Code drop the per-directory suffix and store every \
                 account's credentials under the single legacy entry. Managed \
                 accounts are not allowed to read that entry, so they will \
                 report no token at all. Unset the variable entirely.",
            ),
            (Msg::DoctorCredentialStoreLegacy, Lang::Ru) => s(
                "CLAUDE_SECURESTORAGE_CONFIG_DIR выставлена, но пуста — из-за \
                 этого Claude Code отбрасывает суффикс по папке и держит креды \
                 всех аккаунтов в одной legacy-записи. Управляемым аккаунтам \
                 читать её нельзя, поэтому они вообще сообщат об отсутствии \
                 токена. Снимите переменную совсем.",
            ),
            (Msg::VscodeWindowsUnsupported, Lang::En) => s(
                "Not on Windows yet: the wrapper is a shell script, and a .cmd \
                 or .exe shim the extension can spawn hasn't been built. \
                 Terminal mode (claudeCode.useTerminal) works there today.",
            ),
            (Msg::VscodeWindowsUnsupported, Lang::Ru) => s(
                "Пока не на Windows: wrapper — это shell-скрипт, а .cmd/.exe \
                 шима, который расширение сможет запустить, ещё нет. Режим \
                 терминала (claudeCode.useTerminal) там работает уже сейчас.",
            ),
            (Msg::VscodeNoEditors, Lang::En) => {
                s("No VS Code, VS Code Insiders, VSCodium or Cursor found on this machine.")
            }
            (Msg::VscodeNoEditors, Lang::Ru) => {
                s("На этой машине не найдены VS Code, VS Code Insiders, VSCodium или Cursor.")
            }
            (Msg::VscodeWrapperFailed(ref e), Lang::En) => {
                format!("Could not write the VS Code wrapper: {}", e)
            }
            (Msg::VscodeWrapperFailed(ref e), Lang::Ru) => {
                format!("Не удалось записать wrapper для VS Code: {}", e)
            }
            (Msg::VscodeConfigured(ref ed, ref w), Lang::En) => {
                format!("{}: claudeCode.claudeProcessWrapper -> {}", ed, w)
            }
            (Msg::VscodeConfigured(ref ed, ref w), Lang::Ru) => {
                format!("{}: claudeCode.claudeProcessWrapper -> {}", ed, w)
            }
            (Msg::VscodeAlready(ref ed), Lang::En) => format!("{}: already set up.", ed),
            (Msg::VscodeAlready(ref ed), Lang::Ru) => format!("{}: уже настроен.", ed),
            (Msg::VscodeForeign(ref ed, ref v), Lang::En) => format!(
                "{}: claudeCode.claudeProcessWrapper already points at '{}'. \
                 Left alone — pass --force to replace it.",
                ed, v
            ),
            (Msg::VscodeForeign(ref ed, ref v), Lang::Ru) => format!(
                "{}: claudeCode.claudeProcessWrapper уже указывает на '{}'. \
                 Не трогаю — заменить: --force.",
                ed, v
            ),
            (Msg::VscodeUnreadable(ref ed, ref p), Lang::En) => format!(
                "{}: {} isn't a JSON object this can edit safely. \
                 Left untouched — add the setting by hand.",
                ed, p
            ),
            (Msg::VscodeUnreadable(ref ed, ref p), Lang::Ru) => format!(
                "{}: {} — не JSON-объект, который можно безопасно править. \
                 Не трогаю — добавьте настройку вручную.",
                ed, p
            ),
            (Msg::VscodeWriteFailed(ref ed, ref e), Lang::En) => {
                format!("{}: could not write settings.json: {}", ed, e)
            }
            (Msg::VscodeWriteFailed(ref ed, ref e), Lang::Ru) => {
                format!("{}: не удалось записать settings.json: {}", ed, e)
            }
            (Msg::VscodeForeignKept(ref ed, ref v), Lang::En) => format!(
                "{}: claudeCode.claudeProcessWrapper points at '{}', which isn't \
                 ours. Left alone — remove it yourself if you want it gone.",
                ed, v
            ),
            (Msg::VscodeForeignKept(ref ed, ref v), Lang::Ru) => format!(
                "{}: claudeCode.claudeProcessWrapper указывает на '{}' — это не наш \
                 wrapper. Не трогаю: если он не нужен, удалите его сами.",
                ed, v
            ),
            (Msg::VscodeRemoved(ref ed), Lang::En) => {
                format!("{}: claudeCode.claudeProcessWrapper removed.", ed)
            }
            (Msg::VscodeRemoved(ref ed), Lang::Ru) => {
                format!("{}: claudeCode.claudeProcessWrapper удалён.", ed)
            }
            (Msg::VscodeNotConfigured(ref ed), Lang::En) => format!("{}: nothing to remove.", ed),
            (Msg::VscodeNotConfigured(ref ed), Lang::Ru) => format!("{}: удалять нечего.", ed),
            (Msg::VscodeSideEffects, Lang::En) => s(
                "With a process wrapper set, the extension resolves the permission \
                 mode itself instead of deferring to the CLI, and stops checking for \
                 its own updates. Both are its behaviour, not ours; undo with \
                 claude-acc vscode uninstall.",
            ),
            (Msg::VscodeSideEffects, Lang::Ru) => s(
                "С заданным process wrapper расширение само определяет permission \
                 mode вместо того, чтобы отдать это CLI, и перестаёт проверять свои \
                 обновления. Это его поведение, не наше; откатить — \
                 claude-acc vscode uninstall.",
            ),
            (Msg::VscodeProfiles(ref ed, ref names), Lang::En) => format!(
                "{}: profiles with their own settings ({}) read those instead of \
                 the file this writes, so windows on them still ignore the \
                 account — VS Code keeps only application-scoped settings \
                 outside a profile, and this one is machine-scoped. Either work \
                 in the default profile, or add \
                 claudeCode.claudeProcessWrapper to settings.applyToAllProfiles.",
                ed, names
            ),
            (Msg::VscodeProfiles(ref ed, ref names), Lang::Ru) => format!(
                "{}: профили со своими настройками ({}) читают их, а не тот файл, \
                 который пишет эта команда, — поэтому окна на них по-прежнему \
                 игнорируют аккаунт. Вне профиля в VS Code живут только \
                 настройки скоупа application, а эта — machine. Либо работайте \
                 в профиле по умолчанию, либо добавьте \
                 claudeCode.claudeProcessWrapper в settings.applyToAllProfiles.",
                ed, names
            ),
            (Msg::VscodeRestartHint, Lang::En) => s("Restart the editor for it to take effect."),
            (Msg::VscodeRestartHint, Lang::Ru) => {
                s("Перезапустите редактор, чтобы изменения вступили в силу.")
            }
            (Msg::VscodeStatusHeader, Lang::En) => s("VS Code process wrapper:"),
            (Msg::VscodeStatusHeader, Lang::Ru) => s("Process wrapper для VS Code:"),
            (Msg::VscodeStateOurs, Lang::En) => s("on — accounts follow the workspace folder"),
            (Msg::VscodeStateOurs, Lang::Ru) => s("вкл — аккаунт следует за папкой workspace"),
            (Msg::VscodeStateOursDefaultProfileOnly, Lang::En) => {
                s("on for the default profile only — see below")
            }
            (Msg::VscodeStateOursDefaultProfileOnly, Lang::Ru) => {
                s("вкл только для профиля по умолчанию — см. ниже")
            }
            (Msg::VscodeStateUnset, Lang::En) => s("off — the native UI ignores the account"),
            (Msg::VscodeStateUnset, Lang::Ru) => s("выкл — нативный UI игнорирует аккаунт"),
            (Msg::VscodeStateForeign(ref v), Lang::En) => format!("set by something else: {}", v),
            (Msg::VscodeStateForeign(ref v), Lang::Ru) => format!("задан кем-то другим: {}", v),
            (Msg::VscodeStateUnreadable, Lang::En) => s("settings.json can't be read as JSON"),
            (Msg::VscodeStateUnreadable, Lang::Ru) => s("settings.json не читается как JSON"),
            (Msg::VscodeStatusHint, Lang::En) => s("  Turn it on:  claude-acc vscode install"),
            (Msg::VscodeStatusHint, Lang::Ru) => s("  Включить:  claude-acc vscode install"),
            (Msg::InstallVscodeHint(ref eds), Lang::En) => format!(
                "\nFound {}. The extension's native UI launches Claude without \
                 going through PATH, so accounts don't follow the directory \
                 there yet:\n  claude-acc vscode install",
                eds
            ),
            (Msg::InstallVscodeHint(ref eds), Lang::Ru) => format!(
                "\nНайдено: {}. Нативный UI расширения запускает Claude в обход \
                 PATH, поэтому аккаунты там пока не следуют за каталогом:\n  \
                 claude-acc vscode install",
                eds
            ),

            // backup
            (Msg::BackupAccounts(ref a), Lang::En) => format!("Accounts (whole): {}", a),
            (Msg::BackupAccounts(ref a), Lang::Ru) => format!("Аккаунты (целиком): {}", a),
            (Msg::BackupProjects(ref p), Lang::En) => format!("Projects: {}", p),
            (Msg::BackupProjects(ref p), Lang::Ru) => format!("Проекты: {}", p),
            (Msg::BackupProjectsOnly, Lang::En) => {
                s("From each account, only these projects' sessions and memory are taken.")
            }
            (Msg::BackupProjectsOnly, Lang::Ru) => {
                s("Из каждого аккаунта берутся только сессии и память этих проектов.")
            }
            (Msg::BackupSize(n, ref size), Lang::En) => format!("{} files, {}", n, size),
            (Msg::BackupSize(n, ref size), Lang::Ru) => format!("Файлов: {}, {}", n, size),
            (Msg::BackupEmptyProject(ref p), Lang::En) => {
                format!(
                    "No support files found in {} (not a folder, or nothing to take)",
                    p
                )
            }
            (Msg::BackupEmptyProject(ref p), Lang::Ru) => {
                format!("В {} нет файлов для агента (не папка или брать нечего)", p)
            }
            (Msg::BackupLeftOut, Lang::En) => s("Left out:"),
            (Msg::BackupLeftOut, Lang::Ru) => s("Не попадает в архив:"),
            (Msg::ReasonCredential, Lang::En) => s("credential"),
            (Msg::ReasonCredential, Lang::Ru) => s("вход"),
            (Msg::ReasonRuntime, Lang::En) => s("runtime"),
            (Msg::ReasonRuntime, Lang::Ru) => s("служебное"),
            (Msg::ReasonReinstall, Lang::En) => s("reinstall"),
            (Msg::ReasonReinstall, Lang::Ru) => s("переустановить"),
            (Msg::ReasonSpecial, Lang::En) => s("not a file"),
            (Msg::ReasonSpecial, Lang::Ru) => s("не файл"),
            (Msg::ReasonCheckout, Lang::En) => s("checkout"),
            (Msg::ReasonCheckout, Lang::Ru) => s("checkout"),
            (Msg::BackupDryRun, Lang::En) => s("Dry run: nothing was written."),
            (Msg::BackupDryRun, Lang::Ru) => s("Пробный запуск: ничего не записано."),
            (Msg::BackupFileExists(ref f), Lang::En) => {
                format!("{} already exists; pick a new file name.", f)
            }
            (Msg::BackupFileExists(ref f), Lang::Ru) => {
                format!("{} уже существует; выберите другое имя.", f)
            }
            (Msg::BackupRedacted, Lang::En) => {
                s("Removed as secrets (set them again on the new machine):")
            }
            (Msg::BackupRedacted, Lang::Ru) => {
                s("Убрано как секреты (задайте заново на новой машине):")
            }
            (Msg::BackupWritten(ref f), Lang::En) => format!("Backup written: {}", f),
            (Msg::BackupWritten(ref f), Lang::Ru) => format!("Резервная копия записана: {}", f),
            (Msg::BackupPassphrase, Lang::En) => s("Passphrase: "),
            (Msg::BackupPassphrase, Lang::Ru) => s("Пароль: "),
            (Msg::BackupPassphraseAgain, Lang::En) => s("Passphrase again: "),
            (Msg::BackupPassphraseAgain, Lang::Ru) => s("Пароль ещё раз: "),
            (Msg::BackupPassphraseMismatch, Lang::En) => s("The passphrases differ."),
            (Msg::BackupPassphraseMismatch, Lang::Ru) => s("Пароли не совпадают."),
            (Msg::BackupPassphraseEmpty, Lang::En) => s("An empty passphrase is not accepted."),
            (Msg::BackupPassphraseEmpty, Lang::Ru) => s("Пустой пароль не принимается."),
            (Msg::BackupVerified(n), Lang::En) => {
                format!("Archive checked: {} files, all checksums match.", n)
            }
            (Msg::BackupVerified(n), Lang::Ru) => format!(
                "Архив проверен: файлов {}, все контрольные суммы сходятся.",
                n
            ),
            (Msg::BackupOrigin(ago, ref os, ref home, ref v), Lang::En) => format!(
                "Made {} on {} (home {}) by claude-acc {}",
                relative_time(ago, Lang::En),
                os,
                home,
                v
            ),
            (Msg::BackupOrigin(ago, ref os, ref home, ref v), Lang::Ru) => format!(
                "Создана {} на {} (домашняя папка {}), claude-acc {}",
                relative_time(ago, Lang::Ru),
                os,
                home,
                v
            ),
            (Msg::BackupInspectAccount(ref l, ref dir, n, only), Lang::En) => format!(
                "  account {} ({}): {} files{}",
                l,
                dir,
                n,
                if only { ", project sessions only" } else { "" }
            ),
            (Msg::BackupInspectAccount(ref l, ref dir, n, only), Lang::Ru) => format!(
                "  аккаунт {} ({}): файлов {}{}",
                l,
                dir,
                n,
                if only {
                    ", только сессии проектов"
                } else {
                    ""
                }
            ),
            (Msg::BackupInspectProject(ref p, n), Lang::En) => {
                format!("  project {}: {} files", p, n)
            }
            (Msg::BackupInspectProject(ref p, n), Lang::Ru) => {
                format!("  проект {}: файлов {}", p, n)
            }
            (Msg::BackupInspectLink(ref d, ref a), Lang::En) => format!("  binding {} → {}", d, a),
            (Msg::BackupInspectLink(ref d, ref a), Lang::Ru) => format!("  привязка {} → {}", d, a),
            (Msg::BackupInspectDefault(ref a), Lang::En) => format!("  default account: {}", a),
            (Msg::BackupInspectDefault(ref a), Lang::Ru) => {
                format!("  аккаунт по умолчанию: {}", a)
            }

            // restore
            (Msg::RestoreAccount(ref src, ref dst, new, whole), Lang::En) => format!(
                "Account {} → {}{}{}",
                src,
                dst,
                if new { " (new)" } else { "" },
                if whole { "" } else { ", project sessions only" }
            ),
            (Msg::RestoreAccount(ref src, ref dst, new, whole), Lang::Ru) => format!(
                "Аккаунт {} → {}{}{}",
                src,
                dst,
                if new { " (новый)" } else { "" },
                if whole {
                    ""
                } else {
                    ", только сессии проектов"
                }
            ),
            (Msg::RestoreProject(ref src, ref dst), Lang::En) => {
                format!("Project {} → {}", src, dst)
            }
            (Msg::RestoreProject(ref src, ref dst), Lang::Ru) => {
                format!("Проект {} → {}", src, dst)
            }
            (Msg::RestoreProjectLeftOut(ref p), Lang::En) => {
                format!(
                    "Project {} not restored: no --map covers it (or give --project {}=DEST)",
                    p, p
                )
            }
            (Msg::RestoreProjectLeftOut(ref p), Lang::Ru) => {
                format!(
                    "Проект {} не восстановлен: его не покрывает --map (или укажите --project {}=DEST)",
                    p, p
                )
            }
            (Msg::RestoreCounts(c, same, conflict, bad), Lang::En) => format!(
                "Files: {} to create, {} already in place, {} conflicts, {} cannot be written here",
                c, same, conflict, bad
            ),
            (Msg::RestoreCounts(c, same, conflict, bad), Lang::Ru) => format!(
                "Файлы: создать {}, уже на месте {}, конфликтов {}, нельзя записать здесь {}",
                c, same, conflict, bad
            ),
            (Msg::RestoreConflicts(true), Lang::En) => {
                s("Replaced (the originals are kept in the restore's folder):")
            }
            (Msg::RestoreConflicts(true), Lang::Ru) => s("Будут заменены (оригиналы сохраняются):"),
            (Msg::RestoreConflicts(false), Lang::En) => {
                s("Left as they are (--replace overwrites them, keeping the originals):")
            }
            (Msg::RestoreConflicts(false), Lang::Ru) => {
                s("Остаются как есть (--replace заменит их, сохранив оригиналы):")
            }
            (Msg::RestoreIncompatible, Lang::En) => s("Cannot be written here:"),
            (Msg::RestoreIncompatible, Lang::Ru) => s("Нельзя записать здесь:"),
            (Msg::WhySymlinkOnWindows, Lang::En) => {
                s("a symlink; Windows needs Developer Mode for those")
            }
            (Msg::WhySymlinkOnWindows, Lang::Ru) => {
                s("символьная ссылка; в Windows для них нужен режим разработчика")
            }
            (Msg::WhyLinkLeavesFolder, Lang::En) => s("a link pointing outside its folder"),
            (Msg::WhyLinkLeavesFolder, Lang::Ru) => s("ссылка указывает за пределы своей папки"),
            (Msg::WhyNameCharacter, Lang::En) => s("a character Windows does not allow in names"),
            (Msg::WhyNameCharacter, Lang::Ru) => s("символ, недопустимый в именах Windows"),
            (Msg::WhyNameTrailing, Lang::En) => s("a name ending in a dot or space"),
            (Msg::WhyNameTrailing, Lang::Ru) => s("имя оканчивается точкой или пробелом"),
            (Msg::WhyNameReserved, Lang::En) => s("a device name Windows reserves"),
            (Msg::WhyNameReserved, Lang::Ru) => s("имя устройства, зарезервированное Windows"),
            (Msg::WhySameNameOtherCase(ref o), Lang::En) => {
                format!("differs from {} only by case", o)
            }
            (Msg::WhySameNameOtherCase(ref o), Lang::Ru) => {
                format!("отличается от {} только регистром", o)
            }
            (Msg::WhyFolderInTheWay, Lang::En) => s("a folder of that name is already there"),
            (Msg::WhyFolderInTheWay, Lang::Ru) => s("там уже есть папка с таким именем"),
            (Msg::WhyLinkInTheWay, Lang::En) => s("a symlink is already there"),
            (Msg::WhyLinkInTheWay, Lang::Ru) => s("там уже есть символьная ссылка"),
            (Msg::WhyNotALinkThere, Lang::En) => s("something else is already where the link goes"),
            (Msg::WhyNotALinkThere, Lang::Ru) => s("на месте ссылки уже что-то есть"),
            (Msg::RestoreActionNew, Lang::En) => s("new"),
            (Msg::RestoreActionNew, Lang::Ru) => s("новая"),
            (Msg::RestoreActionSame, Lang::En) => s("already set"),
            (Msg::RestoreActionSame, Lang::Ru) => s("уже задана"),
            (Msg::RestoreActionConflict, Lang::En) => s("set to something else here"),
            (Msg::RestoreActionConflict, Lang::Ru) => s("здесь задано иначе"),
            (Msg::RestoreLink(ref d, ref a, ref st), Lang::En) => {
                format!("Binding {} → {}: {}", d, a, st)
            }
            (Msg::RestoreLink(ref d, ref a, ref st), Lang::Ru) => {
                format!("Привязка {} → {}: {}", d, a, st)
            }
            (Msg::RestoreDefault(ref a, ref st), Lang::En) => {
                format!("Default account {}: {}", a, st)
            }
            (Msg::RestoreDefault(ref a, ref st), Lang::Ru) => {
                format!("Аккаунт по умолчанию {}: {}", a, st)
            }
            (Msg::RestoreDirRenamed(ref a, ref from, ref to), Lang::En) => {
                format!(
                    "Sessions of {}: projects/{} → projects/{} (for the new path)",
                    a, from, to
                )
            }
            (Msg::RestoreDirRenamed(ref a, ref from, ref to), Lang::Ru) => {
                format!(
                    "Сессии {}: projects/{} → projects/{} (под новый путь)",
                    a, from, to
                )
            }
            (Msg::RestoreDirUnmapped(ref a, ref name), Lang::En) => format!(
                "Sessions of {} in projects/{} keep their name: no --map covers their folder, \
                 so Claude Code here will not offer them",
                a, name
            ),
            (Msg::RestoreDirUnmapped(ref a, ref name), Lang::Ru) => format!(
                "Сессии {} в projects/{} сохраняют имя: их папку не покрывает --map, \
                 и Claude Code здесь их не предложит",
                a, name
            ),
            (Msg::RestoreJsonMapped(ref a, n), Lang::En) => {
                format!(
                    "{}: {} project paths in .claude.json moved to the new paths",
                    a, n
                )
            }
            (Msg::RestoreJsonMapped(ref a, n), Lang::Ru) => {
                format!(
                    "{}: путей проектов в .claude.json перенесено на новые пути: {}",
                    a, n
                )
            }
            (Msg::RestoreReview(ref p, ref f), Lang::En) => {
                format!("Check by hand (written for the old machine): {} → {}", p, f)
            }
            (Msg::RestoreReview(ref p, ref f), Lang::Ru) => {
                format!(
                    "Проверьте вручную (записано для старой машины): {} → {}",
                    p, f
                )
            }
            (Msg::RestoreLinkUnmapped(ref d), Lang::En) => {
                format!("Binding for {} not restored: no --map covers it", d)
            }
            (Msg::RestoreLinkUnmapped(ref d), Lang::Ru) => {
                format!("Привязка {} не восстановлена: её не покрывает --map", d)
            }
            (Msg::RestoreReinstall(ref p), Lang::En) => format!("Install again here: {}", p),
            (Msg::RestoreReinstall(ref p), Lang::Ru) => format!("Установите здесь заново: {}", p),
            (Msg::RestoreLogin(ref a), Lang::En) => {
                format!("Sign in again (credentials never travel): {}", a)
            }
            (Msg::RestoreLogin(ref a), Lang::Ru) => {
                format!("Войдите заново (учётные данные не переносятся): {}", a)
            }
            (Msg::RestoreDryRun, Lang::En) => s("Dry run: nothing was written."),
            (Msg::RestoreDryRun, Lang::Ru) => s("Пробный запуск: ничего не записано."),
            (Msg::RestoreDone(w, r, sk, sw), Lang::En) => format!(
                "Restored: {} files written, {} replaced, {} skipped, {} binding/default changes.",
                w, r, sk, sw
            ),
            (Msg::RestoreDone(w, r, sk, sw), Lang::Ru) => format!(
                "Восстановлено: записано {}, заменено {}, пропущено {}, изменений привязок/умолчания {}.",
                w, r, sk, sw
            ),
            (Msg::RestoreOriginalsKept(ref p), Lang::En) => {
                format!("Replaced originals are in {}", p)
            }
            (Msg::RestoreOriginalsKept(ref p), Lang::Ru) => {
                format!("Заменённые оригиналы лежат в {}", p)
            }
            (Msg::RestoreResumeNote, Lang::En) => s(
                "The files are in place. Whether a session resumes is up to Claude Code here: \
                 check with `claude --resume` inside the project folder.",
            ),
            (Msg::RestoreResumeNote, Lang::Ru) => s(
                "Файлы на месте. Продолжится ли сессия, решает Claude Code на этой машине: \
                 проверьте `claude --resume` в папке проекта.",
            ),
            (Msg::RestoreUndone, Lang::En) => {
                s("The restore stopped; what it had written is undone.")
            }
            (Msg::RestoreUndone, Lang::Ru) => {
                s("Восстановление прервано; уже записанное отменено.")
            }
            (Msg::RestoreRolledBack(ref p), Lang::En) => {
                format!("Rolled back the restore in {}", p)
            }
            (Msg::RestoreRolledBack(ref p), Lang::Ru) => {
                format!("Откачено восстановление из {}", p)
            }
            (Msg::RestoreNothingPending, Lang::En) => s("No unfinished restore to roll back."),
            (Msg::RestoreNothingPending, Lang::Ru) => s("Незавершённых восстановлений нет."),
            (Msg::BackupErrChanged(ref p), Lang::En) => format!(
                "{} changed while being backed up. Close Claude Code sessions and try again; \
                 nothing was written.",
                p
            ),
            (Msg::BackupErrChanged(ref p), Lang::Ru) => format!(
                "{} изменился во время копирования. Закройте сессии Claude Code и повторите; \
                 ничего не записано.",
                p
            ),
            (Msg::BackupErrNothing, Lang::En) => s("Nothing selected to back up or restore."),
            (Msg::BackupErrNothing, Lang::Ru) => {
                s("Не выбрано, что копировать или восстанавливать.")
            }
            (Msg::BackupErrPassphrase, Lang::En) => s("Wrong passphrase."),
            (Msg::BackupErrPassphrase, Lang::Ru) => s("Неверный пароль."),
            (Msg::BackupErrCorrupt(ref d), Lang::En) => {
                format!(
                    "Not a claude-acc backup, or damaged or cut short ({}). Nothing was restored.",
                    d
                )
            }
            (Msg::BackupErrCorrupt(ref d), Lang::Ru) => {
                format!(
                    "Это не архив claude-acc, или он повреждён или обрезан ({}). Ничего не восстановлено.",
                    d
                )
            }
            (Msg::BackupErrFormat(v), Lang::En) => {
                format!(
                    "This backup is format {}, which this version cannot read. Update claude-acc.",
                    v
                )
            }
            (Msg::BackupErrFormat(v), Lang::Ru) => {
                format!(
                    "Формат архива {} этой версии не известен. Обновите claude-acc.",
                    v
                )
            }
            (Msg::BackupErrUnsafe(ref p), Lang::En) => {
                format!(
                    "Refused: the archive holds an entry outside its own folder ({}).",
                    p
                )
            }
            (Msg::BackupErrUnsafe(ref p), Lang::Ru) => {
                format!("Отказано: в архиве есть запись вне его папки ({}).", p)
            }
            (Msg::BackupErrChecksum(ref p), Lang::En) => {
                format!("Refused: {} does not match the archive's checksum list.", p)
            }
            (Msg::BackupErrChecksum(ref p), Lang::Ru) => {
                format!("Отказано: {} не сходится со списком контрольных сумм.", p)
            }
            (Msg::BackupErrPending(ref p), Lang::En) => format!(
                "An earlier restore did not finish ({}). Undo it first: claude-acc backup rollback",
                p
            ),
            (Msg::BackupErrPending(ref p), Lang::Ru) => format!(
                "Прошлое восстановление не завершилось ({}). Сначала отмените его: claude-acc backup rollback",
                p
            ),
            (Msg::BackupErrAccountExists(ref a), Lang::En) => format!(
                "Account '{}' already exists here; accounts are never merged. \
                 Restore under another name: --account SRC={}-2",
                a, a
            ),
            (Msg::BackupErrAccountExists(ref a), Lang::Ru) => format!(
                "Аккаунт '{}' здесь уже есть; аккаунты не сливаются. \
                 Восстановите под другим именем: --account SRC={}-2",
                a, a
            ),
            (Msg::BackupErrUnmapped(ref p), Lang::En) => format!(
                "No destination for project {}: give --project {}=DEST, or a --map covering it \
                 (see claude-acc backup inspect).",
                p, p
            ),
            (Msg::BackupErrUnmapped(ref p), Lang::Ru) => format!(
                "Нет места назначения для проекта {}: укажите --project {}=DEST или --map \
                 (см. claude-acc backup inspect).",
                p, p
            ),
            (Msg::BackupErrDuplicate(ref a), Lang::En) => {
                format!(
                    "Two accounts would go into '{}'; accounts are never merged.",
                    a
                )
            }
            (Msg::BackupErrDuplicate(ref a), Lang::Ru) => {
                format!("Два аккаунта попали бы в '{}'; аккаунты не сливаются.", a)
            }
            (Msg::BackupErrBadMap(ref m), Lang::En) => format!("--map wants FROM=TO, got: {}", m),
            (Msg::BackupErrBadMap(ref m), Lang::Ru) => {
                format!("--map ожидает FROM=TO, получено: {}", m)
            }
        }
    }

    pub fn print(&self, key: Msg) {
        println!("{}", self.msg(key));
    }
}

fn s(v: &str) -> String {
    v.to_string()
}

#[derive(Clone)]
#[allow(dead_code)]
pub enum Msg {
    ClaudeNotFound,
    ClaudeLaunchFailed(String),
    ClaudeArgUnsupported(String),
    SpawnProgramNotFound(String),
    HelpTitle,
    HelpCommands,
    ListEmpty,
    ListHeader,
    ListDefault,
    ListStandard,
    AddExists(String),
    AddCreated(String),
    AddDone,
    AddLoginFailed(String),
    AddHintDefault(String),
    AddHintLink(String),
    LoginNotFound(String),
    LoginStart(String),
    /// The standard account's Keychain entries could not be read, so the
    /// auth flow about to run is not guarded against overwriting them.
    KeychainGuardUnreadable,
    /// The captured entries could not be put back, so the standard account
    /// is left holding whatever the auth flow wrote.
    KeychainRestoreFailed,
    LoginDone,
    RemoveNotFound(String),
    RemoveConfirm(String),
    RemovePurgeConfirm(String),
    RemoveCancelled,
    RemoveDeleted(String),
    RemoveTrashed(String, String),
    DefaultCurrent(String),
    DefaultStandard,
    DefaultNotFound(String),
    DefaultSet(String),
    ResetDone,
    LinkNotFound(String),
    LinkDone(String, String),
    LinkDoneDefault(String),
    /// A directory now rotates between several accounts: what that costs.
    LinkRotationWarning(String),
    /// `link --add` for an account the directory already has.
    LinkAlreadyAdded(String),
    /// `link --add`: the directory now has one more account.
    LinkAdded(String, String),
    UnlinkNone,
    UnlinkDone(String),
    StatusActive(String, String),
    StatusLinked(String),
    StatusDefault,
    StatusStandard,
    LinksEmpty,
    LinksHeader,
    LinksActive,
    /// Which of a directory's several accounts a launch would take now.
    LinksChosen(String),
    ReservedName(String),
    NameInvalid,
    InstallUpToDate(String),
    InstallUpdating(String, String),
    InstallCopying(String),
    InstallDone(String),
    InstallShellAlready(String),
    InstallShellUpdated(String),
    InstallShellAdded(String),
    InstallShellManual(String),
    DoctorHeader(usize),
    DoctorNoToken(String),
    DoctorOffline,
    DoctorAllOk,
    DoctorPartial(usize, usize),
    DoctorSharedIdentity(String),
    DuplicateAccountWarning(String, String),
    RelativeTime(u64),
    SeedCopied(String),
    SeedNothingToCopy(String),
    CloneSettingsSameAccount(String),
    CloneSettingsNoHome,
    UsageHeader,
    UsageResetsIn(String),
    UsageAvailableNow,
    StatuslineInstalled(String, String),
    StatuslineInstallFailed(String),
    StatuslineSettingsUnreadable(String),
    UpdateUpToDate(String),
    UpdateAvailable(String, String),
    UpdateDowngrading(String, String),
    UpdateInvalidVersion(String),
    UpdateVersionNotFound(String),
    UpdateHintAvailable(String, String),
    UpdateDownloading(String),
    UpdateDone(String, String),
    UpdateCheckFailed,
    UpdateDownloadFailed,
    UpdateUnsupportedPlatform,
    UpdateRepoUnknown,
    UpdateReplaceFailed(String),
    UpdateWrapperRefreshed,
    UpdateWrapperFailed(String),
    ImportSourceNotDir(String),
    ImportSourceManaged,
    ImportSourceHoldsAccounts,
    ImportMoveStandard,
    ImportFailed(String),
    ImportDone(String, String),
    ImportRekeyed,
    ImportVerified(String),
    SessionsHeader(String),
    SessionsHeaderAll,
    SessionsEmpty,
    SessionsEmptyHere(String),
    SessionsNewestCopy,
    SessionsDuplicateNote,
    SessionsHintResume,
    SessionNotFound(String),
    SessionSourceUnknown(String, String),
    SessionAlreadyThere(String, String),
    SessionAmbiguousNeedsFrom(String),
    SessionPickSource,
    SessionPickPrompt,
    SessionOverwriteWarn(String),
    SessionLabelSource,
    SessionLabelReplaced,
    SessionCostNote,
    SessionConfirmCopy(String, String),
    SessionConfirmOverwrite(String, String),
    SessionCancelled,
    SessionCopied(String, String, String, String),
    SessionCopiedSubagents(usize),
    SessionResumeHint(String, String),
    SessionCopyFailed(String),
    ResumeNotHere(String, String),
    ResumeCopyConfirm(String, String),
    ResumeContinuingWithout,
    ResumeContinuingLocal(String),
    ResumeCopied(String, String),
    ResumeSeveralCopies(String),
    ResumePickThisAccount,
    ResumePickNewest,
    ResumePickNoChoice(String),
    ResumeHookState(String),
    ResumeHookSet(String),
    ResumeHookExplainOn,
    ResumeHookExplainOff,
    ResumeHookEnvOverride,
    ResumeHookHint,
    LockDone(String, String),
    LockAlready(String, String),
    LockWouldReplace(String, String, String),
    LockNoIdentity(String),
    LockWriteFailed(String),
    DoctorLockDrift(String, String),
    DoctorLockUnknown,
    DoctorLockCorrupt,
    LockCorrupt(String, String, String),
    DoctorDriftHint,
    DoctorChromeOff(String),
    ChromeState(String, String),
    ChromeSet(String, bool),
    ChromeRefused(String, String),
    ChromeClaudeMissing(String),
    ChromeNoStandardAccount,
    DoctorStrayEntries(String, String),
    DoctorLinkedEntries(String, String),
    DoctorCredentialStoreShared(String),
    DoctorCredentialStoreLegacy,
    UsageFromCache(u64),
    UsageWindowHasReset,
    VscodeWindowsUnsupported,
    VscodeNoEditors,
    VscodeWrapperFailed(String),
    VscodeConfigured(String, String),
    VscodeAlready(String),
    VscodeForeign(String, String),
    VscodeForeignKept(String, String),
    VscodeUnreadable(String, String),
    VscodeWriteFailed(String, String),
    VscodeRemoved(String),
    VscodeNotConfigured(String),
    VscodeSideEffects,
    VscodeRestartHint,
    VscodeProfiles(String, String),
    VscodeStatusHeader,
    VscodeStateOurs,
    VscodeStateOursDefaultProfileOnly,
    VscodeStateUnset,
    VscodeStateForeign(String),
    VscodeStateUnreadable,
    VscodeStatusHint,
    InstallVscodeHint(String),
    ResumeHookInvalid(String),
    ResumeHookWriteFailed(String),
    DesktopUnsupported,
    DesktopAppNotFound,
    DesktopNoDefault,
    DesktopExists(String),
    DesktopNotFound(String),
    DesktopCreateFailed(String),
    DesktopCreated(String),
    DesktopSignInHint,
    DesktopDiskNote,
    DesktopHintRun(String),
    DesktopListEmpty,
    DesktopListHeader,
    DesktopSignedIn,
    DesktopSignedOut,
    DesktopStandard,
    DesktopLaunching(String),
    DesktopLaunchFailed(String),
    DesktopRemoveWarn(String),
    DesktopRemoveConfirm(String),
    DesktopRemoveCancelled,
    DesktopRemoveFailed(String),
    DesktopRemoved(String),
    DesktopCloneNoSource(String),
    DesktopCloneKeep,
    DesktopCloneDone(String),
    DesktopCloneAuthNote,
    DesktopCloneFailed(String),
    DesktopUsageHeader,
    DesktopKeychainNote,
    DesktopKeychainDenied,
    DesktopTokenUnreadable,
    DesktopTokenExpired,
    DesktopIdentityHint,
    DesktopNotSignedIn,
    DesktopStorePackage,
    DesktopQuitFirst,
    DesktopRunningInstance(String, String),
    DesktopQuitFirstHint,
    DesktopSignInForced,
    DesktopIdentityMacOnly,
    DesktopRuntimeNoSource(String),
    DesktopRuntimeKeep,
    DesktopRuntimeWouldCopy,
    DesktopRuntimeCloned(String, String, String),
    DesktopRuntimeCost(String),
    DesktopRuntimeCostUnknown,
    DesktopRuntimeUnverified,
    DesktopRuntimeFailed(String),
    DesktopDiskHint(String),
    BackupAccounts(String),
    BackupProjects(String),
    BackupProjectsOnly,
    BackupSize(usize, String),
    BackupEmptyProject(String),
    BackupLeftOut,
    ReasonCredential,
    ReasonRuntime,
    ReasonReinstall,
    ReasonSpecial,
    ReasonCheckout,
    BackupDryRun,
    BackupFileExists(String),
    BackupRedacted,
    BackupWritten(String),
    BackupPassphrase,
    BackupPassphraseAgain,
    BackupPassphraseMismatch,
    BackupPassphraseEmpty,
    BackupVerified(usize),
    /// Seconds ago, platform, home, tool version.
    BackupOrigin(u64, String, String, String),
    BackupInspectAccount(String, String, usize, bool),
    BackupInspectProject(String, usize),
    BackupInspectLink(String, String),
    BackupInspectDefault(String),
    /// Source, target, whether new, whether whole.
    RestoreAccount(String, String, bool, bool),
    RestoreProject(String, String),
    RestoreProjectLeftOut(String),
    RestoreCounts(usize, usize, usize, usize),
    /// Whether `--replace` was given.
    RestoreConflicts(bool),
    RestoreIncompatible,
    WhySymlinkOnWindows,
    WhyLinkLeavesFolder,
    WhyNameCharacter,
    WhyNameTrailing,
    WhyNameReserved,
    WhySameNameOtherCase(String),
    WhyFolderInTheWay,
    WhyLinkInTheWay,
    WhyNotALinkThere,
    RestoreActionNew,
    RestoreActionSame,
    RestoreActionConflict,
    RestoreLink(String, String, String),
    RestoreDefault(String, String),
    RestoreDirRenamed(String, String, String),
    RestoreDirUnmapped(String, String),
    RestoreJsonMapped(String, usize),
    RestoreReview(String, String),
    RestoreLinkUnmapped(String),
    RestoreReinstall(String),
    RestoreLogin(String),
    RestoreDryRun,
    RestoreDone(usize, usize, usize, usize),
    RestoreOriginalsKept(String),
    RestoreResumeNote,
    RestoreUndone,
    RestoreRolledBack(String),
    RestoreNothingPending,
    BackupErrChanged(String),
    BackupErrNothing,
    BackupErrPassphrase,
    BackupErrCorrupt(String),
    BackupErrFormat(u32),
    BackupErrUnsafe(String),
    BackupErrChecksum(String),
    BackupErrPending(String),
    BackupErrAccountExists(String),
    BackupErrUnmapped(String),
    BackupErrDuplicate(String),
    BackupErrBadMap(String),
}

fn relative_time(secs: u64, lang: Lang) -> String {
    if secs < 60 {
        return match lang {
            Lang::En => "just now".to_string(),
            Lang::Ru => "только что".to_string(),
        };
    }
    let (n, unit_en, unit_ru) = if secs < 3600 {
        (secs / 60, "m", "м")
    } else if secs < 86400 {
        (secs / 3600, "h", "ч")
    } else if secs < 604800 {
        (secs / 86400, "d", "д")
    } else if secs < 2592000 {
        (secs / 604800, "w", "н")
    } else if secs < 31536000 {
        (secs / 2592000, "mo", "мес")
    } else {
        (secs / 31536000, "y", "г")
    };
    match lang {
        Lang::En => format!("{}{} ago", n, unit_en),
        Lang::Ru => format!("{}{} назад", n, unit_ru),
    }
}

/// Format a positive seconds count as a short forward duration:
/// `"45m"`, `"2h 14m"`, `"5d 17h"`. Sub-minute values render as `"<1m"`.
/// Used by `usage` for "resets in …". Callers handle `secs <= 0` themselves
/// (shown as "available now"), so this only takes a `u64`.
pub fn forward_duration(secs: u64, lang: Lang) -> String {
    let (h_en, h_ru, m_en, m_ru, d_en, d_ru) = ("h", "ч", "m", "м", "d", "д");
    if secs < 60 {
        return match lang {
            Lang::En => format!("<1{}", m_en),
            Lang::Ru => format!("<1{}", m_ru),
        };
    }
    if secs < 3_600 {
        let m = secs / 60;
        return match lang {
            Lang::En => format!("{}{}", m, m_en),
            Lang::Ru => format!("{}{}", m, m_ru),
        };
    }
    if secs < 86_400 {
        let h = secs / 3_600;
        let m = (secs % 3_600) / 60;
        return match lang {
            Lang::En => format!("{}{} {}{}", h, h_en, m, m_en),
            Lang::Ru => format!("{}{} {}{}", h, h_ru, m, m_ru),
        };
    }
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    match lang {
        Lang::En => format!("{}{} {}{}", d, d_en, h, h_en),
        Lang::Ru => format!("{}{} {}{}", d, d_ru, h, h_ru),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_duration_sub_minute() {
        assert_eq!(forward_duration(0, Lang::En), "<1m");
        assert_eq!(forward_duration(59, Lang::Ru), "<1м");
    }

    #[test]
    fn forward_duration_minutes() {
        assert_eq!(forward_duration(60, Lang::En), "1m");
        assert_eq!(forward_duration(3_599, Lang::En), "59m");
        assert_eq!(forward_duration(120, Lang::Ru), "2м");
    }

    #[test]
    fn forward_duration_hours_and_minutes() {
        assert_eq!(forward_duration(3_600, Lang::En), "1h 0m");
        assert_eq!(forward_duration(8_040, Lang::En), "2h 14m");
        assert_eq!(forward_duration(8_040, Lang::Ru), "2ч 14м");
    }

    #[test]
    fn forward_duration_days_and_hours() {
        assert_eq!(forward_duration(86_400, Lang::En), "1d 0h");
        assert_eq!(forward_duration(493_200, Lang::En), "5d 17h");
        assert_eq!(forward_duration(493_200, Lang::Ru), "5д 17ч");
    }

    #[test]
    fn relative_time_under_minute_says_just_now() {
        assert_eq!(relative_time(0, Lang::En), "just now");
        assert_eq!(relative_time(59, Lang::En), "just now");
        assert_eq!(relative_time(0, Lang::Ru), "только что");
        assert_eq!(relative_time(59, Lang::Ru), "только что");
    }

    #[test]
    fn relative_time_minute_boundary() {
        assert_eq!(relative_time(60, Lang::En), "1m ago");
        assert_eq!(relative_time(60, Lang::Ru), "1м назад");
        assert_eq!(relative_time(3599, Lang::En), "59m ago");
    }

    #[test]
    fn relative_time_hour_boundary() {
        assert_eq!(relative_time(3600, Lang::En), "1h ago");
        assert_eq!(relative_time(3600, Lang::Ru), "1ч назад");
        assert_eq!(relative_time(86399, Lang::En), "23h ago");
    }

    #[test]
    fn relative_time_day_boundary() {
        assert_eq!(relative_time(86_400, Lang::En), "1d ago");
        assert_eq!(relative_time(86_400, Lang::Ru), "1д назад");
        assert_eq!(relative_time(604_799, Lang::En), "6d ago");
    }

    #[test]
    fn relative_time_week_boundary() {
        assert_eq!(relative_time(604_800, Lang::En), "1w ago");
        assert_eq!(relative_time(604_800, Lang::Ru), "1н назад");
    }

    #[test]
    fn relative_time_month_boundary() {
        assert_eq!(relative_time(2_592_000, Lang::En), "1mo ago");
        assert_eq!(relative_time(2_592_000, Lang::Ru), "1мес назад");
    }

    #[test]
    fn relative_time_year_boundary() {
        assert_eq!(relative_time(31_536_000, Lang::En), "1y ago");
        assert_eq!(relative_time(31_536_000, Lang::Ru), "1г назад");
    }
}
