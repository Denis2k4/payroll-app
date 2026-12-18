param(
    [ValidateSet("Build", "Run", "Dev", "Test", "Smoke", "Package")]
    [string] $Task = "Build"
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$local = Join-Path $root '.rust-local'
$rust = Join-Path $root 'src-tauri'
if (Test-Path "$local\cargo\bin\cargo.exe") {
    $env:RUSTUP_HOME = "$local\rustup"
    $env:CARGO_HOME = "$local\cargo"
    $env:CARGO_TARGET_DIR = "$local\target"
    $env:PATH = "$local\cargo\bin;$env:PATH"
    $tools = "$local\rustup\toolchains\stable-x86_64-pc-windows-gnu"
    if (Test-Path "C:\mingw64\bin\gcc.exe") {
        # System GCC avoids the 0xc0000005 DEP crash in tauri's build script caused by -C link-self-contained=yes on rustc 1.100.1.
        $env:PATH = "C:\mingw64\bin;$tools\bin;$env:PATH"
        $env:RUSTFLAGS = ''
    } elseif (Test-Path "$local\mingw64\bin\windres.exe") {
        $env:PATH = "$local\mingw64\bin;$tools\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$tools\bin;$env:PATH"
        $env:RUSTFLAGS = '-C link-self-contained=yes'
    }
    $env:CARGO_BUILD_JOBS = '4'
}
if (!$env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $rust 'target' }
$release = Join-Path $env:CARGO_TARGET_DIR 'release'
$exe = Join-Path $release 'hehehr.exe'
$version = (Get-Content -LiteralPath "$rust\tauri.conf.json" -Raw -Encoding UTF8 | ConvertFrom-Json).version
$dist = Join-Path $root 'dist'
$portable = Join-Path $dist "HeheHR-Rust-$version"
$gnu = (rustc -vV) -match 'host: x86_64-pc-windows-gnu'
Push-Location $rust
try {
    if ($Task -eq 'Dev') {
        if ($gnu) {
            $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
            $loader = Get-ChildItem "$cargoHome\registry\src\*\webview2-com-sys-0.39.*\x64\WebView2Loader.dll" | Select-Object -Last 1
            if ($loader) { $env:PATH = "$($loader.DirectoryName);$env:PATH" }
        }
        & cargo run --locked
        if ($LASTEXITCODE -ne 0) { throw 'cargo run failed' }
        return
    }
    $params = @('build', '--release', '--locked')
    if ($Task -eq 'Smoke') { $params += @('--features', 'smoke-test') }
    & cargo @params
    if ($LASTEXITCODE -ne 0) { throw 'Rust build failed' }
    if ($gnu) {
        $loader = Get-ChildItem -Path "$release\build\webview2-com-sys" -Recurse -Filter 'WebView2Loader.dll' -ErrorAction SilentlyContinue |
            Where-Object { $_.Directory.Name -eq 'x64' } | Select-Object -First 1
        if (!$loader) {
            $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
            $loader = Get-ChildItem "$cargoHome\registry\src\*\webview2-com-sys-0.39.*\x64\WebView2Loader.dll" | Select-Object -Last 1
        }
        if (!$loader) { throw 'Missing WebView2Loader.dll' }
        Copy-Item -LiteralPath $loader.FullName -Destination $release -Force
        $env:PATH = "$release;$env:PATH"
    }
    if ($Task -eq 'Test') {
        cargo test --release --locked
        if ($LASTEXITCODE -ne 0) { throw 'Tests failed' }
    }
    if ($Task -eq 'Run') {
        Start-Process -FilePath $exe -WorkingDirectory $release
    }
    if ($Task -eq 'Smoke') {
        $fixtures = Join-Path $env:CARGO_TARGET_DIR ("smoke-" + [guid]::NewGuid().ToString('N'))
        node "$root\scripts\fixtures.cjs" $fixtures
        if ($LASTEXITCODE -ne 0) { throw 'Fixture generation failed' }
        $process = Start-Process -FilePath $exe -WorkingDirectory $fixtures -WindowStyle Hidden -PassThru
        if (!$process.WaitForExit(145000)) {
            $process.Kill()
            throw "Timed out running hidden smoke test in $fixtures"
        }
        $result = Get-Content -LiteralPath "$fixtures\result.json" -Encoding UTF8 -Raw | ConvertFrom-Json
        Write-Output $fixtures
        Write-Output $result
        if (!$result.ok) { throw $result.error }
    }
    if ($Task -eq 'Package') {
        New-Item -ItemType Directory -Path $portable -Force | Out-Null
        $packageFiles = @((Join-Path $portable 'HeheHR.exe'))
        Copy-Item -LiteralPath $exe -Destination $packageFiles[0] -Force
        if ($gnu) {
            $packageFiles += (Join-Path $portable 'WebView2Loader.dll')
            Copy-Item -LiteralPath "$release\WebView2Loader.dll" -Destination $packageFiles[1] -Force
        }
        Compress-Archive -LiteralPath $packageFiles -DestinationPath "$portable.zip" -Force
        $nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source
        if (!$nsis) {
            $nsis = Get-ChildItem "$env:LOCALAPPDATA\electron-builder\Cache\nsis\nsis-*\makensis.exe" -ErrorAction SilentlyContinue |
                Select-Object -First 1 -ExpandProperty FullName
        }
        if (!$nsis) { throw 'Install NSIS 3 to build the Windows installer.' }
        $flags = @('/V2','/INPUTCHARSET','UTF8',"/DVERSION=$version","/DSOURCE=$portable","/DOUTPUT=$dist")
        if ($gnu) { $flags += '/DLOADER' }
        & $nsis @flags "$PSScriptRoot\windows.nsi"
        if ($LASTEXITCODE -ne 0) { throw 'NSIS failed' }
        Get-FileHash -LiteralPath "$portable.zip","$dist\HeheHR-Rust-Setup-$version.exe" -Algorithm SHA256
    }
} finally {
    Pop-Location
}
