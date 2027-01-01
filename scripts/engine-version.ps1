param([string]$RefType=$env:GITHUB_REF_TYPE,[string]$RefName=$env:GITHUB_REF_NAME)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $metadata=cargo metadata --locked --offline --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'Studio metadata failed'}
    $desktop=$metadata.packages | Where-Object name -eq 'eonloci-studio'
    $sdk=$desktop.dependencies | Where-Object name -eq 'eonloci-sdk'
    if ($sdk.req -cnotmatch '^=(\d+\.\d+\.\d+)$') {throw 'Exact SDK version required'}
    $expected=$Matches[1]
    if ($RefType -eq 'tag' -and $RefName -cne "v$($desktop.version)") {throw 'Studio tag mismatch'}
    # The database checkout follows the SDK pin, independently of the Studio tag.
    $engine=& ../database/scripts/version.ps1 -Tag "v$expected"
    if ($engine -cne $expected) {throw 'Database SDK version mismatch'}
    return $engine
} finally { Pop-Location }
