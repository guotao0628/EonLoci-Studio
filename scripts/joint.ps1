# Offline Windows x64 development checks. No packaging or publishing.
param([switch]$WorkspaceCheck)
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $project=(Get-Location).Path
    $dbRoot=(Resolve-Path ../database).Path
    foreach($file in Get-ChildItem fixtures -Recurse -File){
        $relative=[IO.Path]::GetRelativePath($project,$file.FullName)
        if ((Get-FileHash $file.FullName).Hash -ne (Get-FileHash (Join-Path $dbRoot $relative)).Hash){throw "Sample mismatch $relative"}
    }
    $manifest="$project/Cargo.toml"
    try {
        $engine=& ../database/scripts/version.ps1
    } finally { Set-Location -LiteralPath $project }
    $studioVersion=(cargo metadata --locked --offline --manifest-path $manifest --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
    if ($LASTEXITCODE) {throw 'Studio metadata'}
    cargo fmt --manifest-path $manifest -- --check
    if ($LASTEXITCODE) {throw 'Studio format'}
    cargo build --release --offline --locked -p eonloci-cli --manifest-path "$dbRoot/Cargo.toml"
    if ($LASTEXITCODE) {throw 'CLI build'}
    cargo build --release --offline --locked --manifest-path $manifest
    if ($LASTEXITCODE) {throw 'Studio build'}
    $work=(New-Item -ItemType Directory -Path "target/joint-$([guid]::NewGuid())").FullName
    $out=Join-Path $work 'studio.json'
    Copy-Item fixtures -Destination "$project/target/release" -Recurse -Force
    $shared=Join-Path $work 'data'
    $p=Start-Process "$project/target/release/eonloci-studio.exe" -ArgumentList ('--self-test "'+$out+'" "'+$shared+'"') -PassThru -WindowStyle Hidden
    if (!$p.WaitForExit(120000)) { $p.Kill(); throw 'Studio timeout' }
    if ($p.ExitCode) {throw 'Studio self-test failed'}
    $report=Get-Content $out -Raw | ConvertFrom-Json
    function Invoke-JointCli([string[]]$Command) {
        $raw=& "$dbRoot/target/release/eonloci-cli.exe" --db "$work/data" @Command
        if ($LASTEXITCODE) { throw $Command[0] }
        $raw | ConvertFrom-Json
    }
    $directory=Invoke-JointCli @('directory')
    $ordered=Invoke-JointCli @('next',$report.sorted_receipt)
    if ($directory.columns.Count -ne 9 -or $ordered.digest -cne $report.sorted_digest -or $ordered.rows[0].station_id -cne 'B') {throw 'Studio sort or schema mismatch'}
    $studioReceipt=Invoke-JointCli @('verify',$report.second_receipt)
    $all=Invoke-JointCli @('query','fixtures/rain/query.json')
    $first=Invoke-JointCli @('sql-file','fixtures/studio-select.json')
    $second=Invoke-JointCli @('next',$first.next_cursor)
    $dest=Join-Path $work 'cli.jsonl'
    $export=Invoke-JointCli @('export-receipt',$report.second_receipt,$dest,'2')
    if ($export.emitted -ne 2 -or $report.export.emitted -ne 2 -or
        $export.sha256 -cne $report.export.sha256 -or (Get-FileHash $dest).Hash -ne $export.sha256) {
        throw 'JSONL export mismatch'
    }
    $verify=Invoke-JointCli @('verify',$second.receipt_id)
    if (!$report.connection_test -or !$studioReceipt.verified -or $studioReceipt.digest -cne $report.second_page_digest -or !$report.verified -or $report.engine -ne $engine -or $report.studio -ne $studioVersion -or
        $all.digest -cne $report.digest -or $first.rows[0].station_id -cne 'B' -or
        $second.rows[0].station_id -cne 'C' -or !$verify.verified -or
        $second.digest -cne $report.second_page_digest) { throw 'Joint verification mismatch' }
    if ($WorkspaceCheck) {
        $proof=Join-Path $work 'workspace.json'
        $window=Start-Process "$project/target/release/eonloci-studio.exe" -ArgumentList ('--workspace-check "'+$proof+'"') -PassThru -WindowStyle Hidden
        if (!$window.WaitForExit(30000)) { $window.Kill(); throw 'Workspace timeout' }
        if ($window.ExitCode -or !(Test-Path $proof)) {throw "Workspace failed $($window.ExitCode)"}
        $evidence=Get-Content $proof -Raw|ConvertFrom-Json
        if (!$evidence.workspace -or !$evidence.tabs -or !$evidence.dirty) {throw 'Workspace mismatch'}
        Write-Host 'PASS GPUI workspace'
    }
    $report
} finally { Pop-Location }
