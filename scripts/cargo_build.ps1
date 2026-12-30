# Build helper for shutcm-ingest.
# Toolchain: stable-x86_64-pc-windows-gnu + full MinGW-w64 at D:\cache\mingw64
# (winlibs GCC 16.2.0; the toolchain's bundled gcc is linker-only and cannot
# serve raw-dylib dlltool). MSVC is unusable here: no Windows SDK import libs.
# Usage: pwsh -File scripts/cargo_build.ps1 [build|release|check|test ...]
param([string[]]$CargoArgs = @('build'))
$env:CARGO_TARGET_DIR = 'D:\cache\cargo-target\shutcm-ingest'
# sccache corrupted typenum compilation on this toolchain (361 bogus errors);
# run rustc directly until that is understood.
$env:RUSTC_WRAPPER = ''
$mingw = 'D:\cache\mingw64\bin'
if (-not (Test-Path "$mingw\gcc.exe")) { throw "MinGW-w64 missing at $mingw (see .cargo/config.toml)" }
# Only the dlltool/as shim goes on PATH: the full mingw bin's libgcc/zlib DLLs
# shadow the rust toolchain's copies and crash rustc.
$shim = 'D:\cache\mingw-shim'
if (-not (Test-Path "$shim\dlltool.exe")) {
    New-Item -ItemType Directory -Force $shim | Out-Null
    foreach ($f in @('dlltool.exe','as.exe','libintl-8.dll','libiconv-2.dll','zlib1.dll','libzstd.dll','libwinpthread-1.dll')) {
        Copy-Item "$mingw\$f" "$shim\" -Force
    }
}
$env:PATH = "$shim;D:\cache\cargo\bin;$env:PATH"
# Patched toolchain copy (working self-contained dlltool); see setup_rust_tc.ps1.
# Use the relocated rustup home on D: (the C: copy was stripped by disk cleanup).
$env:RUSTUP_HOME = 'D:\cache\rustup'
$env:RUSTC = 'D:\cache\shutcm-tc\bin\rustc.exe'
if (-not (Test-Path $env:RUSTC)) { throw 'run scripts/setup_rust_tc.ps1 first' }
Set-Location (Split-Path $PSScriptRoot -Parent)
& cargo --config 'build.rustc-wrapper=""' @CargoArgs
exit $LASTEXITCODE