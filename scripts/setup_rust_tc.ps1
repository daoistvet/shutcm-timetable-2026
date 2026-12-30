# One-time setup: junction-linked copy of the windows-gnu Rust toolchain at
# D:\cache\shutcm-tc with a WORKING self-contained dlltool (+ assembler).
# The stock toolchain ships a linker-only gcc and a dlltool stub that fails
# raw-dylib import-lib generation ("CreateProcess" / missing tail file), and
# the sandbox forbids patching C:\Users\...\.rustup in place. Junctions give
# rustc a sysroot on D: whose self-contained dir we can patch freely.
# Re-run safe: recreates the tree. Usage: pwsh -File scripts/setup_rust_tc.ps1
$ErrorActionPreference = 'Stop'
# Prefer the relocated rustup home on D: (C: copy was stripped by disk cleanup);
# fall back to the classic location.
$tc = 'D:\cache\rustup\toolchains\stable-x86_64-pc-windows-gnu'
if (-not (Test-Path "$tc\lib\rustlib")) {
    $tc = Join-Path $env:USERPROFILE '.rustup\toolchains\stable-x86_64-pc-windows-gnu'
}
if (-not (Test-Path "$tc\lib\rustlib")) { throw 'no intact windows-gnu toolchain found' }
$dst = 'D:\cache\shutcm-tc'
$shim = 'D:\cache\mingw-shim'
if (-not (Test-Path "$shim\dlltool.exe")) { throw 'run cargo_build.ps1 once first (creates the shim)' }

function Junction($path, $target) {
    if (Test-Path $path) { return }
    if (Test-Path $target -PathType Container) {
        New-Item -ItemType Junction -Path $path -Target $target | Out-Null
    } else {
        Copy-Item $target $path -Force   # small metadata files (components, manifests)
    }
}

# rebuild tree (junctions only; rmdir on a junction does not touch the target)
if (Test-Path $dst) {
    Get-ChildItem $dst -Recurse -Directory | Where-Object { $_.LinkType -eq 'Junction' } |
        ForEach-Object { [System.IO.Directory]::Delete($_.FullName) }
    Get-ChildItem $dst -Recurse -File | Remove-Item -Force
    Get-ChildItem $dst -Recurse -Directory | Sort-Object { $_.FullName.Length } -Descending |
        ForEach-Object { [System.IO.Directory]::Delete($_.FullName) }
    [System.IO.Directory]::Delete($dst)
}
New-Item -ItemType Directory -Force $dst | Out-Null

# top level: junction everything except bin and lib
Get-ChildItem $tc | ForEach-Object {
    if ($_.Name -notin 'bin','lib') { Junction "$dst\$($_.Name)" $_.FullName }
}
Junction "$dst\bin" "$tc\bin"

# lib\rustlib: junction everything except the target dir
New-Item -ItemType Directory -Force "$dst\lib\rustlib" | Out-Null
Get-ChildItem "$tc\lib\rustlib" | ForEach-Object {
    if ($_.Name -ne 'x86_64-pc-windows-gnu') { Junction "$dst\lib\rustlib\$($_.Name)" $_.FullName }
}

# target dir: junction everything except bin (which holds self-contained)
$tgt = "$tc\lib\rustlib\x86_64-pc-windows-gnu"
$dtgt = "$dst\lib\rustlib\x86_64-pc-windows-gnu"
New-Item -ItemType Directory -Force $dtgt | Out-Null
Get-ChildItem $tgt | ForEach-Object {
    if ($_.Name -ne 'bin') { Junction "$dtgt\$($_.Name)" $_.FullName }
}

# bin: real dir; copy loose files, junction subdirs, patch self-contained
New-Item -ItemType Directory -Force "$dtgt\bin\self-contained" | Out-Null
Get-ChildItem "$tgt\bin" -File | Copy-Item -Destination "$dtgt\bin\" -Force
Get-ChildItem "$tgt\bin" -Directory | Where-Object Name -ne 'self-contained' | ForEach-Object {
    Junction "$dtgt\bin\$($_.Name)" $_.FullName
}
Copy-Item "$tgt\bin\self-contained\*" "$dtgt\bin\self-contained\" -Force
foreach ($f in @('dlltool.exe','as.exe','libintl-8.dll','libiconv-2.dll','zlib1.dll','libzstd.dll','libwinpthread-1.dll')) {
    Copy-Item "$shim\$f" "$dtgt\bin\self-contained\" -Force
}
& "$dst\bin\rustc.exe" --version
& "$dtgt\bin\self-contained\dlltool.exe" --version | Select-Object -First 1
"toolchain copy ready: $dst"