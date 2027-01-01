# Install, repair and uninstall only on an isolated Windows test account.
param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference='Stop'
$msi=(Resolve-Path -LiteralPath $Package).Path
if ([IO.Path]::GetFileName($msi) -notmatch '^EonLoci(Studio)-v([0-9]+\.[0-9]+\.[0-9]+)-windows-x86_64\.msi$') { throw 'Invalid MSI filename' }
$version=$Matches[2]
$studio=$Matches[1] -eq 'Studio'
$productName=if($studio){'EonLoci Studio'}else{'EonLociDB'}
$folder=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) "Programs\$productName"
$shortcut=Join-Path ([Environment]::GetFolderPath('Programs')) "$productName.lnk"
$exe=Join-Path $folder $(if($studio){'eonloci-studio.exe'}else{'eonloci-cli.exe'})
$log=(New-Item -ItemType Directory -Path (Join-Path (Split-Path $msi) "msi-test-$([guid]::NewGuid())")).FullName
function Get-EonInstallation {
    foreach ($hive in 'HKCU','HKLM') {
        Get-ItemProperty -Path "$hive`:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like "$productName*" }
    }
}
if ((Test-Path -LiteralPath $folder) -or (Test-Path -LiteralPath $shortcut) -or (Get-EonInstallation)) { throw 'Existing Studio installation detected. Use a clean test account.' }
function Invoke-EonInstaller([string]$Mode,[string]$Phase) {
    $p=Start-Process -FilePath "$env:SystemRoot\System32\msiexec.exe" -ArgumentList "$Mode `"$msi`" /qn /norestart /L*v `"$log\$Phase.log`"" -WindowStyle Hidden -PassThru -Wait
    if ($p.ExitCode -ne 0) { throw "$Phase failed ($($p.ExitCode)). Check $log" }
    Write-Output "PASS $Phase"
}
function Test-EonPayload {
    if ($studio) {
        $out=Join-Path $log "$([guid]::NewGuid()).json"
        $process=Start-Process -FilePath $exe -ArgumentList "--self-test `"$out`"" -PassThru -Wait -WindowStyle Hidden
        if ($process.ExitCode -or (Get-Content $out -Raw|ConvertFrom-Json).studio -ne $version) {throw 'Studio check failed'}
    } elseif ((& $exe --version) -cne "EonLociDB $version") { throw 'Unexpected installed version' }
    if (!(Test-Path -LiteralPath $shortcut)) { throw 'Missing Start menu shortcut' }
    foreach ($item in (Get-Content -Raw -LiteralPath "$folder\manifest.json" | ConvertFrom-Json)) {
        if ((Get-FileHash -LiteralPath (Join-Path $folder $item.name)).Hash -ne $item.sha256) { throw "Mismatch $($item.name)" }
    }
}
$installed=$false
try {
    Invoke-EonInstaller '/i' 'install'
    $installed=$true
    Test-EonPayload
    $database=Join-Path $log 'user-data'
    if ($studio) {
        New-Item -ItemType Directory $database | Out-Null
        Set-Content (Join-Path $database 'sentinel') 'external'
    } else {
    & $exe --db $database init
    if ($LASTEXITCODE) {throw 'init failed'}
    $batch=& $exe --db $database import "$folder\fixtures\rain" | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'import failed'}
    & $exe --db $database publish $batch.version_id
    if ($LASTEXITCODE) {throw 'publish failed'}
    $page=& $exe --db $database query "$folder\fixtures\rain\query.json" | ConvertFrom-Json
    if ($LASTEXITCODE -or ($page.rows.station_id -join ',') -ne 'B,C') {throw 'query failed'}
    }
    $before=Get-ChildItem -LiteralPath $database -File -Recurse | Sort-Object Name | Get-FileHash | ForEach-Object Hash
    if (!$before) { throw 'Empty test database' }
    Invoke-EonInstaller '/fa' 'repair'
    Test-EonPayload
} finally {
    if ($installed) {Invoke-EonInstaller '/x' 'uninstall'}
}
if ((Test-Path -LiteralPath $exe) -or (Test-Path -LiteralPath $shortcut) -or (Get-EonInstallation)) {throw 'Installer registration or files remain'}
$after=Get-ChildItem -LiteralPath $database -File -Recurse | Sort-Object Name | Get-FileHash | ForEach-Object Hash
if (($before -join ',') -ne ($after -join ',')) { throw 'User data changed' }
Write-Output "PASS preserved sample database. Logs in $log"
