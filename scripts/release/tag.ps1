# 在发布提交上显式运行。仅写入本地附注标签，不提交、移动标签或访问远端。
[CmdletBinding(SupportsShouldProcess)]
param([string]$Cargo = 'cargo')

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
. (Join-Path $PSScriptRoot 'version.ps1')

function Invoke-CosmosGit {
    param([string[]]$Arguments)
    $output = & git --no-optional-locks -C $root @Arguments
    if ($LASTEXITCODE -ne 0) { throw "git $($Arguments[0]) 失败，退出码 $LASTEXITCODE" }
    return $output
}

function Get-CosmosReleaseCommit {
    $top = Invoke-CosmosGit @('rev-parse', '--show-toplevel')
    if ((Resolve-Path -LiteralPath $top).Path -ne $root) { throw '脚本目录与仓库根目录不符' }
    if ((Invoke-CosmosGit @('symbolic-ref', 'HEAD')) -cne 'refs/heads/main') {
        throw '请在 main 的发布提交上运行'
    }
    if (Invoke-CosmosGit @('status', '--porcelain=v1', '--untracked-files=all')) {
        throw '工作树或暂存区有未提交内容'
    }
    return Invoke-CosmosGit @('rev-parse', '--verify', 'HEAD^{commit}')
}

$commit = Get-CosmosReleaseCommit
$version = Get-CosmosReleaseVersion -Root $root -Cargo $Cargo
$tag = "v$version"
$ref = "refs/tags/$tag"
$heading = Invoke-CosmosGit @('show', "${commit}:CHANGELOG.md") |
    Where-Object { $_ -cmatch '^## ' } | Select-Object -First 1
if ($heading -cne "## $version") { throw "CHANGELOG.md 首条版本须为 $version" }

if (Invoke-CosmosGit @('tag', '--list', $tag)) {
    $kind = Invoke-CosmosGit @('cat-file', '-t', $ref)
    $target = Invoke-CosmosGit @('rev-parse', '--verify', "$ref^{commit}")
    if ($kind -cne 'tag' -or $target -cne $commit) {
        throw "标签 $tag 已存在且类型或目标不同，保留原标签"
    }
    Write-Output "$tag 已标记 $commit"
    return
}

if ($PSCmdlet.ShouldProcess($commit, "创建本地附注标签 $tag")) {
    # 在版本核对之后再次确认工作树。使用已固定的提交号，避免误标后来移动的 HEAD。
    if ((Get-CosmosReleaseCommit) -cne $commit) { throw '核对期间 HEAD 已变化' }
    Invoke-CosmosGit @('tag', '--annotate', '--message', "COSMOS $version", $tag, $commit)
    Write-Output "已创建 $tag，目标 $commit"
}
