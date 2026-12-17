$ErrorActionPreference = 'Stop'

$repo = 'd3nzus/better-clone'
$asset = 'better-clone-windows-x86_64.exe'
$url = "https://github.com/$repo/releases/latest/download/$asset"

$installDir = Join-Path $env:LOCALAPPDATA 'Programs\better-clone'
$exe = Join-Path $installDir 'better-clone.exe'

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

Write-Host 'better-clone installed. Please restart your terminal.'
