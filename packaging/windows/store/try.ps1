# Registers the Store's package from its folder (pack.sh), unsigned, opens it
# as the Start menu would, and sees its window come: on GitHub's Windows
# machine. It is taken away again after.
#   try.ps1 <folder>
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'

# A package registered from a folder needs no signature in developer mode.
$key = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock'
if (-not (Test-Path $key)) { New-Item $key | Out-Null }
Set-ItemProperty $key AllowDevelopmentWithoutDevLicense 1 -Type DWord

$manifest = (Resolve-Path (Join-Path $Folder 'AppxManifest.xml')).Path
Add-AppxPackage -Register $manifest
$name = ([xml](Get-Content $manifest)).Package.Identity.Name
$package = Get-AppxPackage $name
if (-not $package) { throw "$name is not registered" }
try {
  Start-Process "shell:AppsFolder\$($package.PackageFamilyName)!Dactile"
  $seen = $null
  foreach ($i in 1..60) {
    Start-Sleep 1
    $seen = Get-Process Dactile -ErrorAction SilentlyContinue | Where-Object MainWindowTitle
    if ($seen) { break }
  }
  if (-not $seen) { throw 'no window came in a minute' }
  # Still there a little later: it did not fall as it opened.
  Start-Sleep 5
  $seen.Refresh()
  if ($seen.HasExited) { throw 'it opened and fell' }
  Write-Output "Its window came: $($seen.MainWindowTitle)"
  Stop-Process -Id $seen.Id
} finally {
  Start-Sleep 1
  Remove-AppxPackage $package.PackageFullName
}
