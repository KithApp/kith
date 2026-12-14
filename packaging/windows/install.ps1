$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$setup = Join-Path ([System.IO.Path]::GetTempPath()) "KithApp-win-Setup.exe"
Invoke-WebRequest -UseBasicParsing -Uri "https://github.com/alessiodam/kith/releases/latest/download/KithApp-win-Setup.exe" -OutFile $setup
Start-Process -Wait -FilePath $setup
Remove-Item $setup
