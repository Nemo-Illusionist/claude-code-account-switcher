#!/usr/bin/env zsh
#
# Account names may not start with a hyphen, in the script as in the binary.
#
# The binary's argument parser reads `-work` as a flag, so a name the old
# rule accepted could be created but not addressed; and the script's own
# `add` and `remove` take `-s` and `-f` as flags. Both sides now refuse such
# a name for a new account, and keep one that already exists usable.
#
# Run: zsh tests/shell/name_leading_dash.zsh

emulate -L zsh
set -u

typeset -i failures=0
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

export HOME="$scratch/home"
mkdir -p "$HOME/.claude"
export CLAUDE_ACC_LANG=en
source "${0:A:h:h:h}/claude-switch.sh" >/dev/null 2>&1

# The script is written for BSD sed (`sed -i ''`). CI runs this on Linux,
# where GNU sed would read the '' as its script and `default` would never
# land. Same shim as config_lock.zsh.
if sed --version >/dev/null 2>&1; then
    sed() {
        if [[ "$1" == -i && "$2" == "" ]]; then shift 2; command sed -i "$@"
        else command sed "$@"; fi
    }
fi

check() {
    local name="$1" want="$2" got
    if _claude_validate_name "$name" >/dev/null 2>&1; then got=accepted; else got=refused; fi
    if [[ "$got" != "$want" ]]; then
        print -r -- "FAIL: '$name' was $got, expected $want"
        failures+=1
    fi
}

check -work refused
check - refused
check -- refused
check -s refused
check work accepted
check work- accepted
check _work accepted
check a accepted

# The refusal names the rule, rather than a generic error.
msg=$(_claude_validate_name -work 2>&1)
[[ "$msg" == *"must not start with a hyphen"* ]] || { print -r -- "FAIL: message was: $msg"; failures+=1; }

# An account made before the rule stays usable while its directory is there;
# a new one still cannot be given such a name.
fail() { print -r -- "FAIL: $1"; failures+=1 }
_claude_validate_existing_name -work >/dev/null 2>&1 && fail "-work accepted with no directory"
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work"
_claude_validate_existing_name -work >/dev/null 2>&1 || fail "existing -work refused"
_claude_validate_name -work >/dev/null 2>&1 && fail "-work accepted for a new account"
# `--` before the name, as the binary suggests: lock reaches the account
# (it has no identity yet) rather than reporting it missing.
out=$(_claude_acc_lock -- -work 2>&1)
[[ "$out" == *"no signed-in identity"* ]] || fail "lock -- -work said: $out"
_claude_acc_remove -f -work >/dev/null 2>&1
[[ ! -e "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work" ]] || fail "remove -f -work left the account"

# Desktop profiles: the same rule, under their own directory. `keep` is the
# control.
mkdir -p "$CLAUDE_SWITCH_DESKTOP_DIR/-work" "$CLAUDE_SWITCH_DESKTOP_DIR/keep"
_claude_acc_desktop_name_ok -work >/dev/null 2>&1 || fail "existing desktop profile -work refused"
_claude_acc_desktop_name_ok -nope >/dev/null 2>&1 && fail "desktop -nope accepted with no directory"
_claude_acc_desktop_remove -f -work >/dev/null 2>&1
[[ ! -e "$CLAUDE_SWITCH_DESKTOP_DIR/-work" ]] || fail "desktop remove -f -work left the profile"
[[ -d "$CLAUDE_SWITCH_DESKTOP_DIR/keep" ]] || fail "desktop remove touched keep"

# After `--`, lock takes what follows as the name, even `-f`.
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/-f"
out=$(_claude_acc_lock -- -f 2>&1)
[[ "$out" == *"'-f' has no signed-in identity"* ]] || fail "lock -- -f said: $out"
out=$(_claude_acc_lock --force -- -f 2>&1)
[[ "$out" == *"'-f' has no signed-in identity"* ]] || fail "lock --force -- -f said: $out"

# An account literally named `--` must not be taken for the separator.
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/--" "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work"
_claude_acc_default -- -work >/dev/null 2>&1
grep -qx 'default=-work' "$CLAUDE_SWITCH_CONFIG" || fail "default -- -work set: $(grep '^default=' "$CLAUDE_SWITCH_CONFIG")"
mkdir -p "$scratch/proj" && (cd "$scratch/proj" && _claude_acc_link -- -work >/dev/null 2>&1)
grep -q "=-work$" "$CLAUDE_SWITCH_LINKS" 2>/dev/null || fail "link -- -work did not bind -work"
_claude_acc_remove -f -- -work >/dev/null 2>&1
[[ ! -e "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work" && -d "$CLAUDE_SWITCH_ACCOUNTS_DIR/--" ]] ||
    fail "remove -f -- -work removed the wrong account"

# clone-settings addresses an existing account, so one named before the rule
# is still seeded, after `--` as the binary takes it. `--from` addresses one
# too. A name with no directory is still refused.
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work" "$CLAUDE_SWITCH_ACCOUNTS_DIR/-old"
print -r -- "from -old" > "$CLAUDE_SWITCH_ACCOUNTS_DIR/-old/CLAUDE.md"
_claude_acc_clone_settings --from -old -- -work >/dev/null 2>&1 ||
    fail "clone_settings --from -old -- -work refused"
[[ -f "$CLAUDE_SWITCH_ACCOUNTS_DIR/-work/CLAUDE.md" &&
    "$(<"$CLAUDE_SWITCH_ACCOUNTS_DIR/-work/CLAUDE.md")" == "from -old" ]] ||
    fail "clone_settings did not copy into -work"
_claude_acc_clone_settings -- -gone >/dev/null 2>&1 && fail "clone_settings -- -gone accepted"

# And it is listed, as the binary's `read_accounts_dir` lists it.
(( ${(f)$(_claude_acc_account_names)[(Ie)-work]} )) || fail "-work is not listed"

if (( failures )); then
    print -r -- "name_leading_dash: $failures failure(s)"
    exit 1
fi
print -r -- "name_leading_dash: ok"
