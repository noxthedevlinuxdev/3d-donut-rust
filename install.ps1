# Installs the `donut` CLI from the latest GitHub release.
#
# Environment overrides:
#   DONUT_REPO        owner/repo         (default: noxthedevlinuxdev/3d-donut-rust)
#   DONUT_VERSION     release tag        (default: latest)
#   DONUT_INSTALL_DIR install directory  (default: %LOCALAPPDATA%\donut\bin)

$ErrorActionPreference = 'Stop'

$Repo = if ($env:DONUT_REPO) { $env:DONUT_REPO } else { 'noxthedevlinuxdev/3d-donut-rust' }
$Version = if ($env:DONUT_VERSION) { $env:DONUT_VERSION } else { 'latest' }
$InstallDir = if ($env:DONUT_INSTALL_DIR) { $env:DONUT_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'donut\bin' }

switch ($env:PROCESSOR_ARCHITECTURE) {
    'AMD64' { $target = 'x86_64-pc-windows-msvc' }
    default { throw "Unsupported architecture: $($env:PROCESSOR_ARCHITECTURE)" }
}

$asset = "donut-$target.zip"
$base = if ($Version -eq 'latest') {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Version"
}
$url = "$base/$asset"

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("donut-install-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force -Path $tmp | Out-Null

try {
    Write-Host "Downloading $asset..."
    Invoke-WebRequest -Uri $url -OutFile (Join-Path $tmp $asset)

    Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath $tmp -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    foreach ($name in @('donut.exe', 'donut-no-math.exe')) {
        $source = Join-Path $tmp $name
        if (Test-Path $source) {
            Copy-Item -Path $source -Destination (Join-Path $InstallDir $name) -Force
        }
    }

    $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
    if ($userPath -notlike "*$InstallDir*") {
        [Environment]::SetEnvironmentVariable('Path', "$userPath;$InstallDir", 'User')
        $env:Path += ";$InstallDir"
    }

    Write-Host "Installed donut to $InstallDir\donut.exe"
    Write-Host "Open a new terminal (or reload your PATH) and run: donut"
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
