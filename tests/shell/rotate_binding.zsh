#!/usr/bin/env zsh
#
# A directory can name several accounts, and a launch takes the freest.
#
# `links` held one account per directory, so working in one folder meant
# picking the account by hand every time the 5-hour window ran out. A line
# may now read `dir=work,work-2`, and the account chosen is whichever has
# least of its window spent — read from Claude Code's own
# `cachedUsageUtilization`, which costs a local JSON parse and no network.
#
# The rules worth pinning are not the arithmetic but the two judgements:
# a window whose reset has passed counts as empty however high the recorded
# figure is, and an account nothing is known about counts as empty too but
# loses every tie. Both are spelled out in `resolve::pick`.
#
# Run: zsh tests/shell/rotate_binding.zsh

emulate -L zsh
set -u

typeset -i failures=0
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT

export HOME="$scratch/home"
mkdir -p "$HOME/.claude"
export CLAUDE_ACC_LANG=en

source "${0:A:h:h:h}/claude-switch.sh" >/dev/null 2>&1

mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/work" "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-2" \
         "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-3"
project="$scratch/project"
mkdir -p "$project"

check() {
    local label="$1" expected="$2" actual="$3"
    if [[ "$expected" == "$actual" ]]; then
        print -r -- "  ok   $label"
    else
        print -r -- "  FAIL $label: expected '$expected', got '$actual'"
        (( failures++ ))
    fi
}

# Claude Code's own cached reading for one account. `accountUuid` has to
# match the signed-in one or the reader refuses it — that refusal is what
# keeps another identity's spend from being read as this account's.
#
# `used` is the percentage; `resets_at` decides whether that figure still
# describes the window running now.
seed_usage() {
    local name="$1" used="$2" resets_at="$3" cj
    if [[ "$name" == "default" ]]; then
        cj="$HOME/.claude.json"
    else
        cj="$CLAUDE_SWITCH_ACCOUNTS_DIR/$name/.claude.json"
    fi
    print -r -- "{
        \"oauthAccount\": {\"accountUuid\": \"uuid-$name\"},
        \"cachedUsageUtilization\": {
            \"accountUuid\": \"uuid-$name\",
            \"fetchedAtMs\": $(( $(date +%s) * 1000 )),
            \"utilization\": {
                \"five_hour\": {\"utilization\": $used, \"resets_at\": \"$resets_at\"}
            }
        }
    }" > "$cj"
}
forget_usage() {
    rm -f "$CLAUDE_SWITCH_ACCOUNTS_DIR/$1/.claude.json"
}

future='2099-01-01T00:00:00Z'
past='2020-01-01T00:00:00Z'

print -r -- "binding several accounts to one directory:"

cd "$project"
_claude_acc_link work >/dev/null 2>&1
out=$(_claude_acc_link work-2 --add 2>&1)
check "the file names both, in binding order" "$project=work,work-2" \
    "$(grep "^$project=" "$CLAUDE_SWITCH_LINKS")"
# The cost of rotating is not guessable from the command, so it is said.
check "and the rotation is explained" "1" \
    "$(print -r -- "$out" | grep -c 'rotates between work, work-2')"
check "including what happens to session history" "1" \
    "$(print -r -- "$out" | grep -c -- '--resume')"

out=$(_claude_acc_link work-2 --add 2>&1)
check "adding the same account twice says so" "1" \
    "$(print -r -- "$out" | grep -c 'nothing to add')"
check "and does not duplicate it" "$project=work,work-2" \
    "$(grep "^$project=" "$CLAUDE_SWITCH_LINKS")"

# Without --add, binding still replaces: that is what it always did.
_claude_acc_link work-3 >/dev/null 2>&1
check "a plain link replaces the binding" "$project=work-3" \
    "$(grep "^$project=" "$CLAUDE_SWITCH_LINKS")"
out=$(_claude_acc_link work-3 2>&1)
check "and one account alone is not explained as a rotation" "0" \
    "$(print -r -- "$out" | grep -c 'rotates between')"

print -r -- ""
print -r -- "which account a launch takes:"

_claude_acc_link work >/dev/null 2>&1
_claude_acc_link work-2 --add >/dev/null 2>&1

seed_usage work 80 "$future"
seed_usage work-2 10 "$future"
check "the one with more left" "work-2" "$(_claude_dir_account "$project")"

seed_usage work 10 "$future"
seed_usage work-2 80 "$future"
check "and the other way round" "work" "$(_claude_dir_account "$project")"

# The figure that matters most goes stale in the worst direction: an account
# that hit its limit stays recorded at 100% long after the five hours are up.
seed_usage work 100 "$past"
seed_usage work-2 60 "$future"
check "a window whose reset has passed counts as empty" "work" \
    "$(_claude_dir_account "$project")"

# Treating an unknown account as full would mean a freshly added one never
# gets used until its owner happens to open /usage there.
seed_usage work 50 "$future"
forget_usage work-2
check "no reading at all counts as empty" "work-2" "$(_claude_dir_account "$project")"

# But it loses the tie against an account known to be idle.
seed_usage work 0 "$future"
forget_usage work-2
check "a figure beats no figure on a tie" "work" "$(_claude_dir_account "$project")"
forget_usage work
seed_usage work-2 0 "$future"
check "whichever side it is bound on" "work-2" "$(_claude_dir_account "$project")"

# An account whose directory was deleted by hand would otherwise win every
# time — nothing is known about it, and unknown counts as free — and then
# resolve to nothing at launch.
seed_usage work 70 "$future"
mv "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-2" "$CLAUDE_SWITCH_ACCOUNTS_DIR/.gone"
check "an account whose directory is gone is not chosen" "work" \
    "$(_claude_dir_account "$project")"
mv "$CLAUDE_SWITCH_ACCOUNTS_DIR/.gone" "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-2"

# A reset time that will not parse leaves the figure undatable, and an
# undatable figure is not a reading: jq's strptime fails the whole cache
# entry. The Rust side returns Unknown for the same input, so both lose the
# tie against an account known to be idle.
seed_usage work 0 "not a timestamp"
seed_usage work-2 0 "$future"
check "an unparseable reset time is not a reading" "work-2" \
    "$(_claude_dir_account "$project")"

# Equal figures resolve to the one bound first, or every prompt would land
# somewhere else.
seed_usage work 40 "$future"
seed_usage work-2 40 "$future"
check "an exact tie goes to the one bound first" "work" \
    "$(_claude_dir_account "$project")"

print -r -- ""
print -r -- "what the listing shows:"

out=$(_claude_acc_links 2>&1)
check "both accounts" "1" "$(print -r -- "$out" | grep -c 'work, work-2')"
check "and which one is chosen now" "1" "$(print -r -- "$out" | grep -c '(now: work)')"

print -r -- ""
print -r -- "what status says:"

# Naming the first bound account would say the directory uses one account
# while a launch there picks another.
seed_usage work 80 "$future"
seed_usage work-2 10 "$future"
check "the account a launch would take" "1" \
    "$(_claude_acc_status 2>&1 | grep -c 'work-2')"
check "and whoami agrees" "work-2" "$(_claude_acc_whoami 2>&1)"
seed_usage work 10 "$future"
seed_usage work-2 80 "$future"
check "and follows the quota, not the order" "work" "$(_claude_acc_whoami 2>&1)"

print -r -- ""
print -r -- "removing one of several:"

# Through the command, not the helper: a check that calls
# `_claude_links_forget_account` directly stays green if `_claude_acc_remove`
# is wired back to the old `sed "/=$name$/d"`, which matches only a line
# whose single account is this one and so left the removed name bound.
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-2"
_claude_acc_remove --force --purge work-2 >/dev/null 2>&1
check "the others stay bound" "$project=work" \
    "$(grep "^$project=" "$CLAUDE_SWITCH_LINKS")"
_claude_acc_remove --force --purge work >/dev/null 2>&1
check "and a directory left with none loses its line" "" \
    "$(grep "^$project=" "$CLAUDE_SWITCH_LINKS")"

print -r -- ""
print -r -- "a hand-written file:"

# Written by an older build, or by hand. A stray comma leaves an empty name,
# and `a b` is not a name any command here takes — reading either as an
# account would send a launch at a directory that cannot exist.
print -r -- "$project=work,,a b,work-2," > "$CLAUDE_SWITCH_LINKS"
check "unusable names are dropped, not split" "work
work-2" "$(_claude_dir_accounts "$project")"
# Whitespace around a name is whitespace, not part of it: trimming only one
# space per side dropped the second account here while the Rust side kept it.
print -r -- "$project=work,  work-2  " > "$CLAUDE_SWITCH_LINKS"
check "whitespace around a name is trimmed" "work
work-2" "$(_claude_dir_accounts "$project")"

print -r -- "$project=a b" > "$CLAUDE_SWITCH_LINKS"
check "a line with no usable name is no binding" "1" \
    "$(_claude_dir_accounts "$project" >/dev/null 2>&1; print -r -- $?)"
# And it is not a linked directory either: a prefix match reported it as one
# and then fell back to the default account, which `status` would present as
# the directory's own binding.
check "nor a linked directory" "1" \
    "$(_claude_find_linked_dir "$project" >/dev/null 2>&1; print -r -- $?)"

print -r -- ""
print -r -- "when the links file cannot be written:"

# A failed write used to be reported as "nothing to add", which claims the
# binding was already what was asked for.
# The accounts went to the Trash in the section above.
mkdir -p "$CLAUDE_SWITCH_ACCOUNTS_DIR/work" "$CLAUDE_SWITCH_ACCOUNTS_DIR/work-2"
print -r -- "$project=work" > "$CLAUDE_SWITCH_LINKS"
chmod 500 "$CLAUDE_SWITCH_DIR"
out=$(cd "$project" && _claude_acc_link work-2 --add 2>&1)
rc=$?
chmod 700 "$CLAUDE_SWITCH_DIR"
check "it says so" "1" "$(print -r -- "$out" | grep -c 'Could not write')"
check "and fails" "1" "$rc"

print -r -- ""
if (( failures )); then
    print -r -- "$failures check(s) failed"
    exit 1
fi
print -r -- "all checks passed"
