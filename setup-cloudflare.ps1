#Requires -Version 7.0
<#
.SYNOPSIS
    One-time setup for deploying to Cloudflare Pages.

.DESCRIPTION
    Safe to run again: each step is skipped when it's already done.
      1. Installs the web dependencies, which include the pinned Wrangler.
      2. Signs Wrangler in to Cloudflare, through the browser, unless it
         already is.
      3. Creates the Pages project as a Direct Upload project with
         production branch 'master', unless it already exists.

    A Direct Upload project can never be switched to Cloudflare's Git
    integration, and its production branch can't be changed from the
    dashboard afterwards.

.EXAMPLE
    ./setup-cloudflare.ps1
#>

[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
# Native tools signal failure by exit code, which the script checks itself.
$PSNativeCommandUseErrorActionPreference = $false

# Keep these in step with release.ps1.
$ProjectName = 'flatartmaker'
$ProductionBranch = 'master'

$web = Join-Path $PSScriptRoot 'web'

function Write-Step([string] $Message) {
    Write-Host ''
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Assert-Success([string] $What) {
    if ($LASTEXITCODE -ne 0) {
        Write-Host "$What failed (exit code $LASTEXITCODE)." -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

# Native commands run inline, not inside functions, so their output and
# prompts reach the console directly.
Push-Location $web
try {
    Write-Step 'Installing the web dependencies (includes Wrangler)'
    npm ci
    Assert-Success 'npm ci'

    Write-Step 'Signing in to Cloudflare'
    npx wrangler whoami --json *> $null
    if ($LASTEXITCODE -eq 0) {
        Write-Host 'Already signed in. Run "npx wrangler whoami" from web/ to see the account.'
    }
    else {
        Write-Host 'Opening the browser to let Wrangler use your Cloudflare account...'
        npx wrangler login
        Assert-Success 'wrangler login'
    }

    Write-Step "Creating the Pages project '$ProjectName'"
    $listing = npx wrangler pages project list --json 2> $null | Out-String
    Assert-Success 'Listing the Pages projects'
    $existing = @($listing | ConvertFrom-Json) | Where-Object { $_.'Project Name' -eq $ProjectName }
    if ($existing) {
        Write-Host "The project already exists ($($existing.'Project Domains')). Nothing to create."
    }
    else {
        npx wrangler pages project create $ProjectName --production-branch $ProductionBranch
        Assert-Success 'Creating the Pages project'
    }
}
finally {
    Pop-Location
}

Write-Host ''
Write-Host "Setup done. Run ./release.ps1 to build, check and deploy." -ForegroundColor Green
exit 0
