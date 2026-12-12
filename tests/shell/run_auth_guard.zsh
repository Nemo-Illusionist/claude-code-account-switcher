#!/usr/bin/env zsh
#
# `run <account> setup-token` must not leave the standard account logged out.
#
# `claude auth login` writes to the standard ~/.claude account's Keychain
# entries even when it was scoped to another CLAUDE_CONFIG_DIR — the bare
# pre-2.1 "Claude Code-credentials" service and ~/.claude's own scoped one.
# `add` and `login` bracket their spawn with a snapshot/restore for that
# reason. `run` forwards the very same flows (`setup-token` is a login by
# another name) and bracketed nothing, so the collateral write stayed and the
# standard account's token was the new account's.
#
# The checks below drive the real `_claude_acc_run` with a stub `claude` that
# performs that collateral write, and a stub `security` backed by a directory,
# so what is asserted is the state of the entries afterwards rather than
# whether a particular helper was called.
#
# Run: zsh tests/shell/run_auth_guard.zsh

emulate -L zsh
set -u

typeset -i failures=0
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

export HOME="$scratch/home"
mkdir -p "$HOME/.claude"
export CLAUDE_ACC_LANG=en

source "${0:A:h:h:h}/claude-switch.sh" >/dev/null 2>&1

mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/omnisgm"

# The guard is macOS-only; CI also runs this on Linux.
uname() { print -r -- 'Darwin' }

# Stand in for the Keychain, as a directory: one file per service, named
# after it with spaces folded so the name is a usable filename. Both the
# script and the stub `claude` go through this same `security`.
store="$scratch/keychain"
mkdir -p "$store"
bin="$scratch/bin"
mkdir -p "$bin"

cat > "$bin/security" <<'SECURITY'
#!/bin/sh
# add-generic-password -U -s <svc> -a <user> -w <blob>
# find-generic-password -s <svc> -a <user> -w
# delete-generic-password -s <svc> -a <user>
#
# Two behaviours of the real tool are modelled on purpose, both checked
# against it rather than assumed:
#   * without -U, writing over an existing item exits 45 ("The specified
#     item already exists") and keeps the old value — so a restore that lost
#     the flag would silently do nothing;
#   * a read of a missing item exits 44 (errSecItemNotFound), which is a
#     different answer from a Keychain that will not answer at all.
# CC_READ_FAIL, when not 44, makes every read fail with it: a locked
# Keychain, or a denied access prompt.
action="$1"; shift
svc=""; blob=""; have_blob=0; update=0
while [ "$#" -gt 0 ]; do
    case "$1" in
        -U) update=1; shift ;;
        -s) svc="$2"; shift 2 ;;
        -a) shift 2 ;;
        -w) if [ "$action" = "add-generic-password" ]; then blob="$2"; have_blob=1; shift 2
            else shift; fi ;;
        *) shift ;;
    esac
done
file="$CC_STORE/$(printf '%s' "$svc" | tr ' /' '__')"
case "$action" in
    add-generic-password)
        [ "$have_blob" = 1 ] || exit 1
        if [ -f "$file" ] && [ "$update" = 0 ]; then exit 45; fi
        # CC_WRITE_FAIL stands for a Keychain that reads but will not be
        # written to — the restore then cannot undo the collateral write.
        [ -z "${CC_WRITE_FAIL:-}" ] || exit 1
        printf '%s' "$blob" > "$file" ;;
    find-generic-password)
        [ "${CC_READ_FAIL:-44}" = 44 ] || exit "$CC_READ_FAIL"
        [ -f "$file" ] || exit 44
        cat "$file" ;;
    delete-generic-password)
        [ -f "$file" ] || exit 44
        rm -f "$file" ;;
    *) exit 1 ;;
esac
SECURITY
chmod +x "$bin/security"

# Stand in for the real binary. On an auth flow it does what Claude Code was
# observed doing: writes the entry for the config dir it was scoped to *and*
# clobbers the two the standard account reads. `--version` writes nothing.
cat > "$bin/claude" <<'CLAUDE'
#!/bin/sh
scoped_service() {
    printf 'Claude Code-credentials-%s' \
        "$(printf '%s' "$1" | shasum -a 256 | cut -c1-8)"
}
# `auth status` and `auth help` only read, so the stub writes nothing for
# them either — a stub that clobbered on every `auth` would have reported the
# guard as missing where it is deliberately absent.
case "$1 ${2-}" in
    "setup-token "*|"auth login"|"auth logout")
        security add-generic-password -U -s "$(scoped_service "$CLAUDE_CONFIG_DIR")" \
            -a "$(id -un)" -w 'new-account-token'
        security add-generic-password -U -s 'Claude Code-credentials' \
            -a "$(id -un)" -w 'new-account-token'
        # CC_SKIP_STANDARD leaves the standard account's scoped entry
        # alone, so the restore has to delete an item that is not there.
        [ -n "${CC_SKIP_STANDARD:-}" ] || \
            security add-generic-password -U -s "$(scoped_service "$HOME/.claude")" \
                -a "$(id -un)" -w 'new-account-token'
        exit 7 ;;
esac
exit 0
CLAUDE
chmod +x "$bin/claude"

export CC_STORE="$store"
export PATH="$bin:$PATH"

user=$(id -un)
legacy='Claude Code-credentials'
# Derived with the `shasum` CLI, not with `_claude_acc_keychain_service`:
# an expectation computed by the code under test agrees with a wrong
# implementation for ever. The derivation itself is pinned against
# hardcoded digests in tests/shell/keychain_service.zsh.
scoped() {
    print -r -- "Claude Code-credentials-$(printf '%s' "$1" | shasum -a 256 | cut -c1-8)"
}
standard_scoped=$(scoped "$HOME/.claude")
omnisgm_scoped=$(scoped "$CLAUDE_SWITCH_ACCOUNTS_DIR/omnisgm")

entry() {
    security find-generic-password -s "$1" -a "$user" -w 2>/dev/null || print -r -- '<absent>'
}
seed() {
    security add-generic-password -U -s "$legacy" -a "$user" -w 'standard-token' >/dev/null
    security add-generic-password -U -s "$standard_scoped" -a "$user" -w 'standard-token' >/dev/null
    rm -f "$store/$(printf '%s' "$omnisgm_scoped" | tr ' /' '__')"
}

check() {
    local label="$1" expected="$2" actual="$3"
    if [[ "$expected" == "$actual" ]]; then
        print -r -- "  ok   $label"
    else
        print -r -- "  FAIL $label: expected '$expected', got '$actual'"
        (( failures++ ))
    fi
}

print -r -- "run omnisgm setup-token:"

seed
_claude_acc_run omnisgm setup-token >/dev/null 2>&1
rc=$?

check "the bare legacy entry is the standard account's again" "standard-token" \
    "$(entry "$legacy")"
check "and so is ~/.claude's scoped entry" "standard-token" \
    "$(entry "$standard_scoped")"
# What the restore must *not* undo: the account being logged in to keeps its
# own entry, which is the point of running setup-token at all.
check "the new account's own entry survives" "new-account-token" \
    "$(entry "$omnisgm_scoped")"
# The child's exit code is what the caller sees, not the restore's.
check "the exit code is claude's own" "7" "$rc"

print -r -- ""
print -r -- "an entry that did not exist before:"

# Absent beforehand means deleted on restore, not left alone — otherwise the
# auth flow's own write becomes the standard account's credentials.
rm -f "$store/$(printf '%s' "$legacy" | tr ' /' '__')" \
      "$store/$(printf '%s' "$standard_scoped" | tr ' /' '__')"
_claude_acc_run omnisgm auth login >/dev/null 2>&1
check "the bare legacy entry is gone again" "<absent>" "$(entry "$legacy")"
check "and ~/.claude's scoped entry too" "<absent>" "$(entry "$standard_scoped")"

print -r -- ""
print -r -- "what is not an auth flow:"

# An ordinary launch must not be bracketed: its restore, at the end of a long
# session, would roll back a default login made meanwhile in another terminal.
# Driven by writing the entries *from outside* while the stub runs — here,
# before the call — and checking they are still there afterwards.
seed
security add-generic-password -U -s "$legacy" -a "$user" -w 'logged-in-meanwhile' >/dev/null
_claude_acc_run omnisgm --version >/dev/null 2>&1
check "a plain launch leaves the entries as they are" "logged-in-meanwhile" \
    "$(entry "$legacy")"

# `auth status` reads; guarding it would restore for no reason.
seed
security add-generic-password -U -s "$legacy" -a "$user" -w 'logged-in-meanwhile' >/dev/null
_claude_acc_run omnisgm auth status >/dev/null 2>&1
check "auth status is a read, not a flow to guard" "logged-in-meanwhile" \
    "$(entry "$legacy")"

print -r -- ""
print -r -- "auth logout, and the restore's own flags:"

seed
_claude_acc_run omnisgm auth logout >/dev/null 2>&1
check "logout is guarded like login" "standard-token" "$(entry "$legacy")"
# The restore writes with `-U`; without it the stub (like the real tool)
# exits 45 and keeps the clobbered value, which is what the check above
# would then show.

print -r -- ""
print -r -- "a Keychain that will not answer:"

# `security` exits 44 for "no such item" and something else when it cannot
# answer — locked, or the access prompt denied. Reading both as "absent"
# made the restore *delete*: a guard meant to keep the standard account
# signed in signed it out instead.
seed
out=$(CC_READ_FAIL=51 _claude_acc_run omnisgm setup-token 2>&1)
check "the entry is not deleted" "1" \
    "$([[ "$(entry "$legacy")" != '<absent>' ]] && print -r -- 1 || print -r -- 0)"
check "and the run says it went unprotected" "1" \
    "$(print -r -- "$out" | grep -c 'could not read the standard')"

print -r -- ""
print -r -- "one shared credential store:"

# CLAUDE_SECURESTORAGE_CONFIG_DIR points every config dir at a single item,
# so the entry the login writes *is* the standard account's. Restoring it
# threw the fresh credentials away, silently.
seed
(
    export CLAUDE_SECURESTORAGE_CONFIG_DIR=''
    _claude_acc_run omnisgm setup-token >/dev/null 2>&1
)
check "the new credentials survive" "new-account-token" "$(entry "$legacy")"

print -r -- ""
print -r -- "off macOS:"

# No Keychain to protect, so no snapshot and no restore — the collateral
# write simply stands, as it does on Linux today.
seed
uname() { print -r -- 'Linux' }
_claude_acc_run omnisgm setup-token >/dev/null 2>&1
check "nothing is snapshotted or restored" "new-account-token" "$(entry "$legacy")"
uname() { print -r -- 'Darwin' }

print -r -- ""
print -r -- "an empty entry:"

# An entry that reads back empty counts as absent on both sides
# (identity::read_keychain_entry and the snapshot here), so the restore
# deletes rather than writing an empty credential back.
seed
: > "$store/$(printf '%s' "$legacy" | tr ' /' '__')"
_claude_acc_run omnisgm setup-token >/dev/null 2>&1
check "empty counts as absent, so it is removed again" "<absent>" "$(entry "$legacy")"

print -r -- ""
print -r -- "a restore that will not go through:"

# Silence here would leave the standard account holding the new account's
# token with nothing said about it.
seed
out=$(CC_WRITE_FAIL=1 _claude_acc_run omnisgm setup-token 2>&1)
check "the failure is reported" "1" \
    "$(print -r -- "$out" | grep -c 'could not restore the standard')"

print -r -- ""
print -r -- "deleting an entry that is already gone:"

# `security delete-generic-password` exits 44 when there is nothing to
# delete, which is the outcome the restore asked for. Counting it as a
# failure would warn on the ordinary case of the standard account having no
# scoped entry to begin with.
rm -f "$store"/*(N)
out=$(CC_SKIP_STANDARD=1 _claude_acc_run omnisgm setup-token 2>&1)
check "it is not reported as a failure" "0" \
    "$(print -r -- "$out" | grep -c 'could not restore')"

print -r -- ""
print -r -- "the other callers of the guard:"

# `add` and `login` take the same guard, and the script had none at all
# before this change. Driven through `login`, whose spawn the stub answers
# like any other.
seed
out=$(CC_READ_FAIL=51 _claude_acc_login omnisgm 2>&1)
check "login says it went unprotected too" "1" \
    "$(print -r -- "$out" | grep -c 'could not read the standard')"
seed
_claude_acc_login omnisgm >/dev/null 2>&1
check "and guards the standard account's entry" "standard-token" "$(entry "$legacy")"

print -r -- ""
if (( failures )); then
    print -r -- "$failures check(s) failed"
    exit 1
fi
print -r -- "all checks passed"
