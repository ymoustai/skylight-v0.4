# Removes the app for the current user. Settings are kept unless -Settings.
param([switch]$Settings)
$to = Join-Path $env:LOCALAPPDATA 'Windows Island'
$exe = Join-Path $to 'windows-island.exe'
Get-Process windows-island -ErrorAction SilentlyContinue | Stop-Process
Start-Sleep -Milliseconds 500
# Takes our entries out of the AI tools' settings, and ends the voice chat sign-in.
if (Test-Path $exe) { Start-Process $exe '--disconnect' -Wait }
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' 'Windows Island' -ErrorAction SilentlyContinue
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' Skylight -ErrorAction SilentlyContinue
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Windows Island.lnk') -ErrorAction SilentlyContinue
& (Join-Path $PSScriptRoot 'path.ps1') -Remove $to
& (Join-Path $PSScriptRoot 'old-name.ps1')
foreach ($f in 'windows-island.exe', 'windows-island-hook.exe', 'wi.exe') { Remove-Item (Join-Path $to $f) -ErrorAction SilentlyContinue }
if ((Test-Path $to) -and -not (Get-ChildItem $to)) { Remove-Item $to }
if ($Settings) {
    foreach ($f in 'settings.txt', 'usage.json', 'update.txt') {
        Remove-Item (Join-Path $env:APPDATA "Windows Island\$f") -ErrorAction SilentlyContinue
    }
}
'Removed.'
