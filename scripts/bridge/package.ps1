[CmdletBinding()]
param(
    [string]$Cargo = 'cargo',
    [string]$VsShell
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$sdk = Join-Path $root 'out/sdk/cosmos-c-v1-windows-x64'
$bin = Join-Path $sdk 'bin'
$lib = Join-Path $sdk 'lib'
$headers = Join-Path $sdk 'include/cosmos'
$target = Join-Path $root 'out/bridge/cargo'
foreach ($directory in $bin,$lib,$headers) {
    New-Item -ItemType Directory -Force -Path $directory | Out-Null
}
. (Join-Path $PSScriptRoot 'toolchain.ps1')
& $Cargo build --locked --offline --release --target x86_64-pc-windows-msvc --manifest-path "$root/Cargo.toml" --target-dir $target -p cosmos-ffi
if ($LASTEXITCODE -ne 0) { throw "COSMOS 构建失败 $LASTEXITCODE" }
$release = Join-Path $target 'x86_64-pc-windows-msvc/release'
Copy-Item -LiteralPath "$release/cosmos.dll" -Destination $bin -Force
Copy-Item -LiteralPath "$release/cosmos.dll.lib" -Destination $lib -Force
foreach ($file in Get-ChildItem -LiteralPath "$root/include/cosmos" -Filter '*.h' -File) {
    Copy-Item -LiteralPath $file.FullName -Destination $headers -Force
}
Copy-Item -LiteralPath "$root/include/cosmos/README.md" -Destination "$sdk/README.md" -Force
Copy-Item -LiteralPath "$root/LICENSE-MIT", "$root/LICENSE-APACHE" -Destination $sdk -Force
Write-Output "Windows x64 SDK 已生成于 $sdk"
