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
$examples = Join-Path $sdk 'examples'
$target = Join-Path $root 'out/bridge/cargo'
foreach ($directory in $bin,$lib,$headers,$examples) {
    New-Item -ItemType Directory -Force -Path $directory | Out-Null
}
. (Join-Path $PSScriptRoot 'toolchain.ps1')
. (Join-Path $root 'scripts/release/version.ps1')
$version = Get-CosmosReleaseVersion -Root $root -Cargo $Cargo
& $Cargo build --locked --offline --release --target x86_64-pc-windows-msvc --manifest-path "$root/Cargo.toml" --target-dir $target -p cosmos-ffi
if ($LASTEXITCODE -ne 0) { throw "COSMOS 构建失败 $LASTEXITCODE" }
$release = Join-Path $target 'x86_64-pc-windows-msvc/release'
Copy-Item -LiteralPath "$release/cosmos.dll" -Destination $bin -Force
Copy-Item -LiteralPath "$release/cosmos.dll.lib" -Destination $lib -Force
foreach ($file in Get-ChildItem -LiteralPath "$root/include/cosmos" -Filter '*.h' -File) {
    Copy-Item -LiteralPath $file.FullName -Destination $headers -Force
}
# 只分发手册引用的独立 C11 源文件及其共用头。仓库和 SDK 的目录层级不同。
$manual = Get-Content -LiteralPath "$root/include/cosmos/README.md" -Raw -Encoding utf8
$links = [regex]::Matches($manual, '\]\(\.\./\.\./scripts/bridge/([a-z0-9-]+\.c)\)')
if ($links.Count -eq 0) { throw 'SDK 手册中没有可分发的 C11 示例' }
$sources = $links | ForEach-Object { $_.Groups[1].Value } | Sort-Object -Unique
foreach ($name in @('query-test.h', 'round-trace-test.h', 'wire-length-test.h') + $sources) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination $examples -Force
}
$manual = $manual.Replace('](../../scripts/bridge/', '](examples/')
Set-Content -LiteralPath "$sdk/README.md" -Value $manual -NoNewline -Encoding utf8
Copy-Item -LiteralPath "$root/LICENSE-MIT", "$root/LICENSE-APACHE" -Destination $sdk -Force
Set-Content -LiteralPath "$sdk/VERSION.txt" -Value $version -Encoding utf8
Write-Output "COSMOS $version Windows x64 SDK 已生成于 $sdk"
