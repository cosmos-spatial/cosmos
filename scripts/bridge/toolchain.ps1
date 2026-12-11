# 由打包和验证脚本在当前作用域调用，沿用宿主选择的 x64 工具链。
if ($VsShell) {
    & $VsShell -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null
}
foreach ($tool in 'cl.exe', 'link.exe', 'dumpbin.exe') {
    if (-not (Get-Command $tool -CommandType Application -ErrorAction SilentlyContinue)) {
        throw "找不到 $tool。请从 x64 开发者 PowerShell 启动，或通过 -VsShell 指定 Launch-VsDevShell.ps1。"
    }
}
$Cargo = (Get-Command $Cargo -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
$rustcPath = Join-Path (Split-Path -Parent $Cargo) 'rustc.exe'
if (-not (Test-Path -LiteralPath $rustcPath -PathType Leaf)) {
    $rustcPath = (Get-Command rustc.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
}
$env:RUSTC = $rustcPath
