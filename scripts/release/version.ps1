# 发行名称由 Cargo 解析出的工作区成员版本生成，SDK 打包与 Git 标签共用本入口。
function Get-CosmosReleaseVersion {
    param([string]$Root, [string]$Cargo = 'cargo')

    $manifest = Join-Path $Root 'Cargo.toml'
    $raw = & $Cargo metadata --format-version 1 --offline --locked --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw "无法读取锁定的工作区版本，Cargo 退出码 $LASTEXITCODE" }
    $meta = ($raw -join "`n") | ConvertFrom-Json
    $members = @($meta.packages | Where-Object { $_.id -cin $meta.workspace_members })
    if (!$members.Count -or $members.Count -ne $meta.workspace_members.Count) {
        throw '工作区成员不完整'
    }
    $versions = @($members.version | Sort-Object -Unique -CaseSensitive)
    if ($versions.Count -ne 1 -or $versions[0] -cnotmatch '^([0-9]+)\.([0-9]+)\.([0-9]+)$') {
        throw "所有成员必须使用同一正式版本，实际为 $($versions -join ', ')"
    }
    if ($Matches[3] -eq '0') { return "$($Matches[1]).$($Matches[2])" }
    return $versions[0]
}
