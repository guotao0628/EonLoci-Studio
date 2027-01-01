# Build and exercise the standalone Windows x64 desktop package.
param([string]$WixBin)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $project=(Get-Location).Path
    $manifest="$project/Cargo.toml"
    try {
        $engine=& ../database/scripts/version.ps1
    } finally { Set-Location -LiteralPath $project }
    $metadata=cargo metadata --manifest-path $manifest --locked --offline --filter-platform x86_64-pc-windows-msvc --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'Studio metadata failed'}
    $version=($metadata.packages | Where-Object name -eq 'eonloci-studio').version
    if ($version -notmatch '^\d+\.\d+\.\d+$') {throw 'Stable version required'}
    cargo fmt --manifest-path $manifest -- --check
    if ($LASTEXITCODE) {throw 'Format failed'}
    cargo build --manifest-path $manifest --release --locked --offline
    if ($LASTEXITCODE) {throw 'Build failed'}
    $base="EonLociStudio-v$version-windows-x86_64"
    $dir=(New-Item -ItemType Directory -Path "target/studio-$([guid]::NewGuid())").FullName
    Copy-Item "$project/target/release/eonloci-studio.exe","$project/Cargo.lock",LICENSE,NOTICE,docs/STUDIO.md -Destination $dir
    Copy-Item fixtures -Destination $dir -Recurse
    $metadata.packages | Sort-Object name,version | Select-Object name,version,license,repository | ConvertTo-Json | Set-Content "$dir/components.json"
    $notices=foreach ($item in $metadata.packages | Sort-Object name,version) {
        if (!$item.license) {throw "Missing license for $($item.name)"}
        if (!$item.source) {continue}
        "=== $($item.name) $($item.version) | $($item.license) ==="
        $texts=@(Get-ChildItem -LiteralPath (Split-Path $item.manifest_path) -File | Where-Object Name -Match '^(LICENSE|NOTICE|COPYING|UNLICENSE|COPYRIGHT)')
        $extra="third-party/$($item.name).txt"
        if ($texts.Count) {
            foreach ($file in $texts) { Get-Content -LiteralPath $file.FullName -Raw }
        } elseif (Test-Path $extra) {
            Get-Content $extra -Raw
        } elseif ($item.license -match 'Apache-2.0') {
            'Apache License 2.0. See LICENSE.'
        } elseif ($item.license -eq 'MIT' -and $item.name -in 'seahash','windows-capture') {
            "Authors: $((($item.authors -join ', ') -replace ' <[^>]+>',''))"
            "Source: $($item.repository)"
            $mit=Get-Content third-party/i_overlay.txt -Raw
            $mit.Substring($mit.IndexOf('Permission is hereby granted'))
        } else { throw "Missing terms for $($item.name)" }
    }
    Set-Content "$dir/THIRD-PARTY.txt" $notices -Encoding utf8
    $items=Get-ChildItem $dir -File -Recurse | ForEach-Object { [pscustomobject]@{name=[IO.Path]::GetRelativePath($dir,$_.FullName);sha256=(Get-FileHash $_.FullName).Hash} }
    $items | ConvertTo-Json | Set-Content "$dir/manifest.json"
    Compress-Archive -Path "$dir/*" -DestinationPath "target/$base.zip" -Force
    $check="$dir-verify"
    Expand-Archive "target/$base.zip" $check
    $result="$check/result.json"
    $proc=Start-Process "$check/eonloci-studio.exe" -ArgumentList "--self-test `"$result`"" -WindowStyle Hidden -Wait -PassThru
    if ($proc.ExitCode) {throw "Studio check failed $($proc.ExitCode)"}
    $report=Get-Content $result -Raw|ConvertFrom-Json
    if (!$report.verified -or $report.engine -ne $engine -or $report.studio -ne $version) {throw 'Version mismatch'}
    $report
    ./scripts/msi.ps1 -WixBin $WixBin
} finally { Pop-Location }
