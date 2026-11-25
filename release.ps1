#Requires -Version 7.0
<#
.SYNOPSIS
    Builds, checks and deploys the site to Cloudflare Pages.

.DESCRIPTION
    Run ./setup-cloudflare.ps1 once before the first release.
      1. Refuses to run with uncommitted changes or a detached HEAD, so every
         deployment matches a commit.
      2. Runs ./ci.ps1: every check, every test and the production build.
         Any failure stops the release with that step's exit code.
      3. Uploads web/dist/ with Wrangler, tagged with the current branch
         and commit.

    From 'master' the upload goes live on production. From any other
    branch it becomes a preview at <branch>.flatartmaker.pages.dev and
    production is left alone.

.PARAMETER Install
    Passed on to ci.ps1: reinstall the web dependencies with 'npm ci'
    before building.

.EXAMPLE
    ./release.ps1

.EXAMPLE
    ./release.ps1 -Install
#>

[CmdletBinding()]
param(
    [switch] $Install
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
# Native tools signal failure by exit code, which the script checks itself.
$PSNativeCommandUseErrorActionPreference = $false

# Keep these in step with setup-cloudflare.ps1.
$ProjectName = 'flatartmaker'
$ProductionBranch = 'master'

$root = $PSScriptRoot
$web = Join-Path $root 'web'

function Write-Step([string] $Message) {
    Write-Host ''
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Stop-Release([string] $Message, [int] $Code = 1) {
    Write-Host ''
    Write-Host $Message -ForegroundColor Red
    exit $Code
}

function Assert-CleanTree {
    $changes = git -C $root status --porcelain
    if ($LASTEXITCODE -ne 0) { Stop-Release 'Could not read the git status.' $LASTEXITCODE }
    if ($changes) {
        Write-Host ($changes -join "`n")
        Stop-Release 'Uncommitted changes. Commit or stash them first, so the deployment matches a commit.'
    }
}

Write-Step 'Checking git'
$branch = git -C $root rev-parse --abbrev-ref HEAD
if ($LASTEXITCODE -ne 0) { Stop-Release 'Could not read the current branch.' $LASTEXITCODE }
if ($branch -eq 'HEAD') { Stop-Release 'Detached HEAD. Check out a branch first.' }
Assert-CleanTree
$commit = git -C $root rev-parse --short HEAD
$target = if ($branch -eq $ProductionBranch) { 'PRODUCTION' } else { "a preview for branch '$branch'" }
Write-Host "Releasing commit $commit from '$branch' to $target."

Write-Step 'Running the CI pipeline'
& (Join-Path $root 'ci.ps1') -Install:$Install
if ($LASTEXITCODE -ne 0) { Stop-Release 'CI failed. Nothing was deployed.' $LASTEXITCODE }
# The pipeline must not have changed tracked files; if it did, the build
# no longer matches the commit.
Assert-CleanTree

Write-Step "Deploying web/dist/ to $target"
# Inline rather than in a function, so Wrangler's output reaches the console.
Push-Location $web
try {
    npx wrangler pages deploy dist --project-name $ProjectName --branch $branch
    $code = $LASTEXITCODE
}
finally {
    Pop-Location
}
if ($code -ne 0) { Stop-Release 'The upload failed.' $code }

Write-Host ''
Write-Host "Released $commit to $target." -ForegroundColor Green
exit 0
