# Veltora installer: downloads the latest release into %LOCALAPPDATA%\Programs\Veltora
$ErrorActionPreference = "Stop"
$repo = "burkimen/veltora"
$api = "https://api.github.com/repos/$repo/releases/latest"
$rel = Invoke-RestMethod -Uri $api -Headers @{ "User-Agent" = "veltora-installer" }
$asset = $rel.assets | Where-Object { $_.name -like "*windows*" } | Select-Object -First 1
if (-not $asset) { throw "No Windows release asset found." }
$dir = Join-Path $env:LOCALAPPDATA "Programs\Veltora"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
$exe = Join-Path $dir "veltora.exe"
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $exe
Write-Host "Installed $($rel.tag_name) to $exe"
Write-Host "Run 'veltora.exe --hidden' for tray mode."
