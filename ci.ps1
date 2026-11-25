#Requires -Version 7.0
<#
.SYNOPSIS
    The local CI pipeline: every check, test and the production build, in order.

.DESCRIPTION
    Runs each step in order and stops at the first failure, exiting with
    that step's exit code. When it exits 0, web/dist/ holds a release build
    that passed every check, ready to deploy.

    Steps:
      1. Rust format check      cargo fmt --all --check
      2. Rust lint              cargo clippy --workspace --all-targets -- -D warnings
      3. Rust tests             cargo test --workspace
      4. Web dependencies       npm ci          (only with -Install)
      5. Web build              npm run build   (release WASM, type check, vite build)
      6. Web lint               npm run lint
      7. Web tests              npm test

    The web build runs before web lint and tests because both read the
    generated WASM bindings in web/src/generated/, which the build creates.

.PARAMETER Install
    Reinstall the web dependencies with 'npm ci' before the web steps. It
    deletes web/node_modules and installs exactly what package-lock.json
    lists. Without it, the installed web/node_modules is used as is.

.EXAMPLE
    ./ci.ps1

.EXAMPLE
    ./ci.ps1 -Install
#>

[CmdletBinding()]
param(
    [switch] $Install
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
# Native tools signal failure by exit code, which the loop checks itself.
$PSNativeCommandUseErrorActionPreference = $false

$root = $PSScriptRoot
$web = Join-Path $root 'web'

# Without -Install the web steps need an existing install. Fail now rather
# than after the Rust steps.
if (-not $Install -and -not (Test-Path (Join-Path $web 'node_modules'))) {
    Write-Host 'web/node_modules is missing. Run ./ci.ps1 -Install to install the web dependencies.' -ForegroundColor Red
    exit 1
}

$steps = @(
    @{ Name = 'Rust format check'; Dir = $root; Command = 'cargo'; Arguments = @('fmt', '--all', '--check') }
    @{ Name = 'Rust lint'; Dir = $root; Command = 'cargo'; Arguments = @('clippy', '--workspace', '--all-targets', '--', '-D', 'warnings') }
    @{ Name = 'Rust tests'; Dir = $root; Command = 'cargo'; Arguments = @('test', '--workspace') }
    if ($Install) { @{ Name = 'Web dependencies'; Dir = $web; Command = 'npm'; Arguments = @('ci') } }
    @{ Name = 'Web build'; Dir = $web; Command = 'npm'; Arguments = @('run', 'build') }
    @{ Name = 'Web lint'; Dir = $web; Command = 'npm'; Arguments = @('run', 'lint') }
    @{ Name = 'Web tests'; Dir = $web; Command = 'npm'; Arguments = @('test') }
)
if (-not $Install) {
    Write-Host 'Using the installed web dependencies. Pass -Install to reinstall them with npm ci.' -ForegroundColor DarkGray
}

# The steps run inline, not in a function: a function's output would be
# captured, which hides the tools' colours and mixes their output with ours.
$results = [System.Collections.Generic.List[object]]::new()
$failed = $null
for ($i = 0; $i -lt $steps.Count; $i++) {
    $step = $steps[$i]
    Write-Host ''
    Write-Host "==> [$($i + 1)/$($steps.Count)] $($step.Name): $($step.Command) $($step.Arguments -join ' ')" -ForegroundColor Cyan
    $timer = [System.Diagnostics.Stopwatch]::StartNew()
    Push-Location $step.Dir
    try {
        & $step.Command @($step.Arguments)
        $code = $LASTEXITCODE
    }
    finally {
        Pop-Location
    }
    $timer.Stop()
    $result = [pscustomobject]@{ Name = $step.Name; ExitCode = $code; Seconds = $timer.Elapsed.TotalSeconds }
    $results.Add($result)
    if ($code -ne 0) {
        $failed = $result
        break
    }
}

Write-Host ''
Write-Host '==> Summary' -ForegroundColor Cyan
foreach ($r in $results) {
    $status = if ($r.ExitCode -eq 0) { 'ok    ' } else { 'FAILED' }
    $colour = if ($r.ExitCode -eq 0) { 'Green' } else { 'Red' }
    Write-Host ("  {0}  {1,-18} {2,7:N1} s" -f $status, $r.Name, $r.Seconds) -ForegroundColor $colour
}
foreach ($skipped in $steps | Select-Object -Skip $results.Count) {
    Write-Host ("  skip    {0}" -f $skipped.Name) -ForegroundColor DarkGray
}

if ($null -ne $failed) {
    Write-Host ''
    Write-Host "CI failed at '$($failed.Name)' (exit code $($failed.ExitCode))." -ForegroundColor Red
    exit $failed.ExitCode
}

Write-Host ''
Write-Host 'CI passed. web/dist/ is ready to deploy.' -ForegroundColor Green
exit 0
