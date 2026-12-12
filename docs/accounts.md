# Accounts and configuration

[← README](../README.md) · [Русский](ru/accounts.md)

What an account actually is on disk, what it inherits from `~/.claude/`, and
how to adopt a config directory you already have.

## What gets switched

`CLAUDE_CONFIG_DIR` relocates the entire `~/.claude/` directory, including ([docs](https://code.claude.com/docs/en/settings)):

| File | Description |
|---|---|
| `settings.json` | User-level settings |
| `CLAUDE.md` | Global memory / instructions |
| `agents/` | Subagents |
| `.credentials.json` | Auth credentials |
| `projects/` | Per-project global configs |
| sessions, history, etc. | Runtime data |

Each account gets its own copy of all these files in `~/.claude-switch/accounts/<name>/`.

### Per-account default model

Because every account has its own `settings.json`, you get a per-account default model for free — no extra flag or config. Set Claude Code's [`model`](https://code.claude.com/docs/en/settings) key in that account's settings file:

```bash
# e.g. Opus on work, a lighter model on personal
echo '{ "model": "opus" }' > ~/.claude-switch/accounts/work/settings.json
```

Now any `claude` started under the `work` account boots with that model. (Tools that symlink a single shared `settings.json` across accounts can't do this without a separate mechanism — here it's just the isolated config dir doing its job.)

## Inheriting `~/.claude/` config

A fresh `claude-acc add work` produces an empty config dir — no `settings.json`, no `CLAUDE.md`, no custom agents. If you want the new account to start with the same setup as your standard `~/.claude/`, use the `-s` / `--seed` flag, or run `clone-settings` retroactively:

```bash
claude-acc add -s work               # seed at creation time
claude-acc clone-settings work       # seed an existing account
```

Or from an account you already use, rather than from `~/.claude/` — which is usually what you want for a second work account:

```bash
claude-acc clone-settings work-2 --from work
claude-acc clone-settings work-2 --from default   # the same as leaving it out
```

`--from` takes a managed account, or `default` for the standard `~/.claude/`. It refuses the account being seeded, and an account that does not exist. The plugin registry is repointed at the target either way, so the new account loads its own copy rather than the other account's cache.

Two things to know before copying between accounts:

- **`settings.json` goes across whole**, and it can carry credentials: an `env` block with `ANTHROPIC_API_KEY` or `ANTHROPIC_AUTH_TOKEN` in it, or an `apiKeyHelper`. A key you set for one account follows the copy into the other, and nothing here strips it — check the file if the two accounts are not meant to share one.
- **A relative symlink survives only a copy of the same depth.** `~/.claude/skills/foo -> ../../elsewhere/foo` is two levels from home; the same text inside `accounts/<name>/skills/` is not, so `--from default` can land a link that resolves nowhere. Account to account is equal in depth and safe. The link is copied as written rather than rewritten, because rewriting it would be a guess about what you meant.

All of them copy the same curated set of files:

**Copied** (configuration / personalization):
- `settings.json` (env vars, permissions, hooks references, statusline, plugins, language)
- `CLAUDE.md` (global memory)
- `agents/`, `commands/`, `output-styles/`, `skills/` (custom assets)
- `plugins/` — the installed plugins and the marketplaces they came from

**Not copied** (per-account state — would defeat the isolation):
- `.credentials.json` (auth token — re-acquired via `claude auth login`)
- `settings.local.json` (per-machine local overrides)
- `projects/`, `todos/`, `statsig/` (sessions, runtime state, telemetry)
- `hooks/` (settings.json references these by absolute path; copying duplicates files for nothing)
- `.account-info.json` (the doctor cache)

### What happens to plugins

Claude Code keeps its plugin registry **per config dir**, so a new account
starts with none — which is why they are seeded rather than left out.

They cannot simply be copied, though: the registry records absolute paths
into the config dir it was written for. A plain copy would leave the new
account loading the old one's plugin cache — working by accident, and broken
the moment that account is removed. So `installPath` and `installLocation`
are rewritten to point at the new account. A marketplace sourced from outside
the config dir — one checked into a project, say — keeps its path exactly as
it was, which is why the rewrite matches on those fields and that prefix
rather than substituting text.

An account that has already installed plugins of its own is left alone.
Seeding is not a merge, and what you installed there is yours.

Existing files in the target are skipped — `clone-settings` is a one-shot seed, not a sync.

### Features you switch on once per account

Seeding copies files. It deliberately never touches `.claude.json` — the file that also holds `oauthAccount`, where a wrong value would hand an account somebody else's identity. A few user-facing features are recorded exactly there, so they start out unset in every new account.

**Claude in Chrome** is the one you are most likely to meet. Claude Code wires that MCP server per config dir, from `claudeInChromeDefaultEnabled`. A new account has never said yes, so the browser tools are simply absent — which reads as "this machine has no extension" rather than "this account never enabled it".

`claude-acc chrome` shows where it stands, for every account at once:

```
$ claude-acc chrome
  work  Claude in Chrome: off
  ~/.claude/  Claude in Chrome: unknown
```

`unknown` is not `off`: a config dir Claude Code has never written has no answer yet, and reporting a brand-new account as switched off would be a statement about nothing.

Name an account and a direction to change it:

```bash
claude-acc chrome work --on
claude-acc chrome work --off
```

The write is not ours. The flag lives in `.claude.json`, the file that also holds `oauthAccount` — the one thing this tool must never put a wrong value into — so it goes through Claude Code's own `edit-chrome-settings`, the hidden subcommand its VS Code extension uses for the same setting. Two consequences worth knowing: `claude` has to be on `PATH`, and Claude Code refuses that subcommand from inside a Claude Code session, so run it from a plain shell. Its refusal is passed through verbatim rather than interpreted:

```
$ claude-acc chrome work --on
  work  Claude Code refused: This setting cannot be changed from an editor started inside a Claude Code session. Start the editor outside the session and try again.
```

A session already running under that account does not pick the change up; start it again.

`doctor` says so when it sees the mismatch — the extension known to this machine, the switch off in some account:

```
$ claude-acc doctor
Auditing 1 account(s):
  ? work  no token (run: claude-acc login work)

Claude in Chrome is off in: work. Claude Code keeps that switch per config dir, so the browser tools stay missing there until it is turned on: `claude-acc chrome <account> --on`, from a shell outside a Claude Code session.
0 of 1 accounts healthy.
```

It stays quiet when no account here has ever met the extension: off on a machine that never installed it is the correct state, not a finding. And it never affects the exit code — nothing about a browser feature is a wrong identity, which is the only thing that exit code means.

The extension itself is installed once per browser, and the native messaging host it talks through carries no account binding at all, so it serves every account. Only the switch is per config dir.

**Computer use is a different case, and not fixable here.** Claude Code gates it on the subscription — `max` or `pro`. An account on a `team` or `enterprise` plan does not get it, in a managed account and in a plain `~/.claude/` alike. Nothing in this tool changes that, so `doctor` says nothing about it.

## Per-project settings

Each account gets its own `~/.claude-switch/accounts/<name>/` directory, which acts as `CLAUDE_CONFIG_DIR`. This means each account has its own `settings.json`, credentials, and project history.

You can use this to have different settings for different projects — even under the same login. Just create multiple accounts and log in with the same credentials:

```bash
# Shared work account with default settings
claude-acc add work
cd ~/work
claude-acc link work

# Same login, but with its own settings for a specific project
claude-acc add work-ml
cd ~/work/ml-project
claude-acc link work-ml

# Now edit settings independently:
# ~/.claude-switch/accounts/work/settings.json       — for all work projects
# ~/.claude-switch/accounts/work-ml/settings.json     — only for ml-project
```

> Note: `claude-acc add` runs `claude login`, so you'll need to log in again (same account, just a new config directory).

## Several accounts in one directory

One directory can name more than one account. `--add` keeps the accounts
already bound and adds another:

```bash
$ cd ~/project
$ claude-acc link work
project → account 'work'
$ claude-acc link work-2 --add
project + account 'work-2'
This directory now rotates between work, work-2: each launch takes whichever has the most of its 5-hour rate limit left.
  Worth knowing: sessions, settings and MCP servers belong to the account they were made under, so `claude --continue` and `--resume` see only the history of the account chosen this time. `claude-acc sessions` lists them across accounts, and `claude-acc session copy <id> --to <account>` brings one over.
```

Without `--add`, `link` replaces the binding, exactly as it always did. And
`--add` extends **this** directory's own binding: a subdirectory that only
inherits a parent's accounts has no binding of its own, so `link --add` there
starts a new one with that single account rather than adding to the parent's.

`links` shows every account a directory names, and which one a launch would
take right now — here after a day's work has gone into `work`:

```bash
$ claude-acc links
Links:
  ~/project → work, work-2  (now: work-2)  ← active
```

### How the account gets chosen

Least used wins — read from the 5-hour rate-limit window, the one that runs
out in the middle of a working day. The figure is Claude Code's own last
reading, taken from `cachedUsageUtilization` in that account's config: a
local JSON parse, no token, no Keychain, no request.

Two rules matter more than the arithmetic:

- **A window whose reset has passed counts as empty**, whatever the recorded
  figure says. Cached numbers go stale in the direction that hurts most: an
  account that hit its limit stays recorded at 100% long after the five hours
  are up. The reset time is also why no age limit is needed — a reading whose
  reset is still ahead belongs to the window running now.
- **An account nothing is known about counts as empty too, and loses every
  tie.** The opposite rule would leave a freshly bound account unused until
  its owner happened to open `/usage` there, which reads as the binding being
  ignored. Being optimistic costs a session that starts on an account which
  turns out to be spent — visible, and recoverable with
  `claude-acc run <other> …`.

Equal figures go to the account bound first, so the choice is stable rather
than alternating on every prompt. `claude-acc usage` shows what each account
has left, and `claude-acc links` which one that makes the current pick.

The choice is made when the shell enters the directory — the same moment the
account is picked for a single binding — and in a terminal it stands until the
shell enters it again: a new shell, or a `cd` away and back. (In zsh `cd .` is
enough, its `chpwd` hook fires on it; the bash integration re-resolves only
when the working directory actually changes.) So a terminal left open all day
keeps the account it chose on arrival, even after that account's window runs
out.

Two launch paths already pick again at launch instead. The VS Code wrapper
clears `CLAUDE_CONFIG_DIR` and re-runs `activate` every time, because the
extension host's environment is whatever the login shell resolved for the home
directory — see [IDE integration](ide.md). And the `claude` wrapper in `PATH`
re-derives whenever `CLAUDE_CONFIG_DIR` is empty, which is what the standard
account looks like: in a binding that includes `default`, a launch whose
arrival choice was `default` resolves again. Making this uniform — the choice
at launch everywhere — is a separate change.

`claude-acc run <name> …` overrides the choice outright, on every path.

`claude-acc links`, `status` and `whoami` answer with the account the
directory would choose **now**, read from the files. In a terminal that
entered the directory earlier that can differ from the account its next
`claude` will actually use, since the environment was fixed on arrival.

### What rotating costs

Sessions, settings and MCP servers belong to the account they were made
under — that is the whole point of a separate config dir. So in a rotating
directory, `claude --continue` and `claude --resume` see only the history of
the account chosen this time; a conversation started yesterday under `work`
is not in the list when today's launch lands on `work-2`.

That is what the warning at bind time is about. [`sessions`](sessions.md)
lists conversations across accounts, and `claude-acc session copy <id> --to
<account>` brings one over, so a session is recoverable — but it is a step,
not something the rotation does for you.

If a directory needs one account and no surprises, bind one account. The
rotation is for the case where the 5-hour limit, not the configuration, is
what keeps stopping the work.

## Logging in to an account with `run`

`run` forwards everything after the account name to `claude`, so an auth flow
can be aimed at one account without that account needing anything else —
`claude-acc run work setup-token` is how you get a long-lived token for
`work`. It takes the account **by name**, so no directory link is involved.

That makes it a login, and a login needs the same care `add` and `login`
take. Claude Code writes to the **standard** account's Keychain entries
during a login even when it was scoped to another `CLAUDE_CONFIG_DIR`, so
`run` captures those entries first and puts them back afterwards. Without it,
`claude-acc run <account> setup-token` left `~/.claude` holding the new
account's token.

Three things are worth knowing about how far that reaches:

- **Put the subcommand first**, right after the account name — that is what
  `run` looks at. Options may precede a subcommand in Claude Code and some of
  them take values, so no rule reads further reliably, and a loose match would
  fire on a prompt that merely mentions the word. `claude-acc run work --debug
  auth login` therefore runs unprotected.
- **It guards the commands that log in, not everything that writes a
  credential.** An ordinary session refreshes an expired token and stores the
  result too, and `/login` inside a running session is not in any argument
  list. Guarding those would be worse than not: a bracket around a session
  that runs for hours would, at its exit, undo a `claude-acc login default`
  made in another terminal meanwhile.
- **If the Keychain will not answer** — locked, or the access prompt denied —
  `run` says so and goes ahead unprotected rather than restoring. A restore
  that cannot read an entry would delete it, which is the opposite of the
  point. Unlock the Keychain (`security unlock-keychain`) to get the
  protection back, and if the standard account stops resolving, `claude-acc
  login default` puts it right. The same warning appears if the entries could
  not be put back afterwards.

With `CLAUDE_SECURESTORAGE_CONFIG_DIR` set there is nothing to guard, because
every account shares one credential entry — see
[Identities](identity.md) — so the login writes exactly the entry a
restore would revert. `run` leaves the Keychain alone in that configuration.

## Importing an existing config dir

Already running multiple accounts the manual way — separate `~/.claude-work` / `~/.claude-personal` directories driven by `CLAUDE_CONFIG_DIR` aliases? `import` adopts one of those into a managed account **without making you log in again**:

```bash
claude-acc import work ~/.claude-work          # copy the dir in
claude-acc import work ~/.claude-work --move    # …or move it
```

It copies (or moves) the directory into `~/.claude-switch/accounts/<name>/` and then verifies the identity, printing the email it resolved to.

The catch it handles for you: on macOS, Claude Code stores the OAuth token in the Keychain under a key derived from the **absolute config-dir path**, so a plain copy would orphan the token at the new location. `import` re-keys the Keychain entry to the new path, so auth keeps working — no `claude login` needed. (If the token lives in a plaintext `.credentials.json` instead, it just travels with the directory.) If neither is present, `import` still succeeds and tells you to run `claude-acc login <name>`.

## Removing an account (`remove`)

```bash
claude-acc remove work            # asks first
claude-acc remove work -f         # …or doesn't
claude-acc remove work --purge    # delete outright instead of trashing
```

It clears the configured default if it pointed here, drops any directory links to this account, and then **moves the directory to the Trash** rather than unlinking it:

```
$ claude-acc remove work -f
Account 'work' moved to the Trash: /Users/alice/.Trash/work
  Nothing is gone yet — drag it back out to undo this.
```

An account directory holds transcripts, settings and installed plugins that exist nowhere else, so a mistyped name should cost a drag back out, not a restore from backup. Removing the same name twice numbers the entries the way the Finder does — `work`, `work 2` — so the second removal never lands on top of the first.

| | |
|---|---|
| **macOS** | `~/.Trash/<name>` |
| **Linux** | `$XDG_DATA_HOME/Trash` (default `~/.local/share/Trash`), with the `.trashinfo` sidecar that makes a file manager offer "Restore" |
| **Windows** | no Trash — the Recycle Bin needs a Win32 shell call this tool has no binding for, so the directory is deleted outright |

It is a move, never a copy. If the Trash turns out to be on another filesystem the rename fails, and rather than duplicating the directory to "save" it, `remove` falls back to deleting outright — and says `Account 'work' deleted.` instead, so the two outcomes are never confused.

**`--purge` deletes outright**, for when the account must actually be gone rather than sitting in a bin — the Trash keeps holding the disk space until you empty it. The confirmation names which one you are about to get, so a hasty `y` cannot cross the line by accident:

```
$ claude-acc remove work
Remove account 'work'? It goes to the Trash, so this is undoable. [y/N]

$ claude-acc remove work --purge
Remove account 'work' permanently? This cannot be undone. [y/N]
```

**The Trash still holds the disk space** until you empty it, and the keychain entry is not moved with the directory. Restoring by dragging back gets you the files; run `claude-acc login <name>` afterwards if the token no longer resolves.
