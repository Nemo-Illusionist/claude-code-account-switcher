# Behaviour test for shell/init.ps1. Dot-source it from the global scope, the
# way a profile loads the integration:
#
#   pwsh -NoProfile -Command ". ./tests/shell/pwsh_activate.ps1"
#
# Regression: the account was derived only at shell start and on `cd`, so a
# terminal left open across `claude-acc link` kept running the previous account.

$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) "cc-pwsh-activate-$PID"
New-Item -ItemType Directory -Force $root | Out-Null
$failures = 0

function Check($label, $actual, $expected) {
    if ($actual -ceq $expected) { "ok   $label" }
    else { "FAIL $label`n     expected: [$expected]`n     actual:   [$actual]"; $script:failures++ }
}

# Stands in for `claude-acc`: answers `activate` with whatever the test queued.
$env:CC_ACTIVATE_OUT = Join-Path $root 'activate.txt'
$bin = Join-Path $root 'claude-acc.ps1'
Set-Content $bin 'Get-Content -Raw $env:CC_ACTIVATE_OUT'
function Bind($dir) { Set-Content $env:CC_ACTIVATE_OUT "`$env:CLAUDE_CONFIG_DIR = '$dir'" }
function Unbind { Set-Content $env:CC_ACTIVATE_OUT 'Remove-Item Env:\CLAUDE_CONFIG_DIR -ErrorAction SilentlyContinue' }

# Stands in for the real `claude`: records the account and arguments it got.
$env:CC_SAW = Join-Path $root 'saw.txt'
$stubDir = Join-Path $root 'stub'
New-Item -ItemType Directory $stubDir | Out-Null
if ($IsWindows) {
    Set-Content (Join-Path $stubDir 'claude.cmd') "@>`"%CC_SAW%`" echo %CLAUDE_CONFIG_DIR%^|%*`r`n@exit /b 7"
} else {
    $stub = Join-Path $stubDir 'claude'
    Set-Content $stub "#!/bin/sh`nprintf '%s|%s\n' `"`$CLAUDE_CONFIG_DIR`" `"`$*`" > `"`$CC_SAW`"`nexit 7"
    chmod +x $stub
}
$env:PATH = $stubDir + [IO.Path]::PathSeparator + $env:PATH
function Saw { (Get-Content -Raw $env:CC_SAW).Trim() }

Remove-Item Env:\CLAUDE_CONFIG_DIR -ErrorAction SilentlyContinue
Bind 'A'
$template = Get-Content -Raw (Join-Path $PSScriptRoot '../../shell/init.ps1')
Invoke-Expression ($template.Replace('__CLAUDE_ACC_BIN__', $bin.Replace("'", "''")))
Check 'shell start activates' $env:CLAUDE_CONFIG_DIR 'A'

Bind 'B'
claude agents
Check 'a link changed after the shell opened reaches claude, without cd' (Saw) 'B|agents'

Unbind
claude agents
Check 'moving to the standard account reaches claude, without cd' (Saw) '|agents'

Bind 'C'
claude agents
Check 'a link added to a shell with no account reaches claude' (Saw) 'C|agents'

$env:CLAUDE_CONFIG_DIR = 'by-hand'
claude agents
Check 'a value set by hand is left alone' (Saw) 'by-hand|agents'

Set-Location $root
Check 'cd still re-derives, replacing a value set by hand' $env:CLAUDE_CONFIG_DIR 'C'

# A wrapper function would be the obvious way to do this, and it loses `--` on
# the way through, which silently breaks `claude mcp add x -- npx y`.
Check 'claude is still the real program' (Get-Command claude).CommandType.ToString() 'Application'
claude mcp add x -- npx y
Check 'arguments arrive intact, including --' (Saw) 'C|mcp add x -- npx y'
Check 'the exit code comes through' $LASTEXITCODE 7

# Windows PowerShell 5.1 has no LocationChangedAction on InvokeCommand —
# assigning it throws, which in a profile is a wall of red at every shell
# start — so the integration feature-detects it and falls back to `prompt`.
# pwsh has the property, so the fallback is driven here by clearing the hook
# and installing the prompt one, which is what the 5.1 branch does.
Check 'on a shell that has the hook, the prompt one is not installed' `
    ([bool]$global:__claude_acc_prompt_hooked) $false
$ExecutionContext.SessionState.InvokeCommand.LocationChangedAction = $null
function global:prompt { "custom> " }
# Through the wiring, not the helper: `__claude_acc_install_prompt_hook`
# called directly stays green even with the fallback branch deleted.
__claude_acc_install_cd_hook $false
Check 'without the hook, the fallback is installed' `
    ([bool]$global:__claude_acc_prompt_hooked) $true
Bind 'D'
$sub = Join-Path $root 'sub'
New-Item -ItemType Directory -Force $sub | Out-Null
Set-Location $sub
Check 'without the cd hook, nothing has happened yet' $env:CLAUDE_CONFIG_DIR 'C'
$rendered = prompt
Check 'the prompt re-derives after the directory changed' $env:CLAUDE_CONFIG_DIR 'D'
Check 'and a customised prompt still renders' $rendered 'custom> '
# A second load must not capture our own prompt as the previous one.
__claude_acc_install_prompt_hook
Bind 'E'
Set-Location $root
$null = prompt
Check 'installing twice does not stack the hook' (prompt) 'custom> '
Check 'and it still re-derives' $env:CLAUDE_CONFIG_DIR 'E'
# An unchanged directory costs nothing: no re-derivation between prompts.
Bind 'F'
$null = prompt
Check 'the same directory is not re-derived' $env:CLAUDE_CONFIG_DIR 'E'

Set-Location $PSScriptRoot
Remove-Item -Recurse -Force $root
if ($failures) { "$failures check(s) failed"; exit 1 }
'all checks passed'
exit 0
