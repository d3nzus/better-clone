$ErrorActionPreference = 'Stop'

$repo = 'd3nzus/postclone'
$asset = 'postclone-windows-x86_64.exe'
$url = "https://github.com/$repo/releases/latest/download/$asset"

$installDir = Join-Path $env:LOCALAPPDATA 'Programs\postclone'
$exe = Join-Path $installDir 'postclone.exe'

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Invoke-WebRequest -Uri $url -OutFile $exe

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$parts = @()
if ($userPath) {
    $parts = @($userPath.Split(';') | Where-Object { $_ -ne '' })
}
if ($parts -notcontains $installDir) {
    $newPath = (@($parts) + $installDir) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
}

Write-Host 'postclone installed. Please restart your terminal.'
