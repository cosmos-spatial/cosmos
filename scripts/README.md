# 构建与验证

从仓库根目录运行以下命令。目标为 Windows x64 / MSVC。使用 PowerShell 7、支持 Edition 2024 的 Rust MSVC 工具链、MSVC x64 C/C++ 构建工具和 Windows SDK。开发者终端需能找到 `cargo`、`rustc`、`cl.exe`、`link.exe` 和 `dumpbin.exe`。

```powershell
cargo check --workspace --all-targets --locked --offline
pwsh -NoProfile -File ./scripts/bridge/package.ps1
pwsh -NoProfile -File ./scripts/bridge/verify.ps1 -Configuration Release
```

- [打包](bridge/package.ps1)生成 `out/sdk/cosmos-c-v1-windows-x64/`，包含当前 v1 的 DLL、导入库、C 头文件、C11 示例及两份许可证。
- [验证](bridge/verify.ps1)编译并运行 C11 消费者，核对当前 C ABI 导出表及指定 Rust 用例。配置可选 `Debug`、`Release` 或 `Both`。日志位于 `out/bridge/verify/`。
- 两个脚本均可用 `-Cargo` 指定 cargo.exe 路径，用 `-VsShell` 指定 Visual Studio 安装中的 `Common7/Tools/Launch-VsDevShell.ps1`，从普通 PowerShell 初始化 x64 环境。

## 单独使用分发包

将整个 `out/sdk/cosmos-c-v1-windows-x64/` 目录复制到应用机器。分发包内的 `README.md` 链接到 `examples/` 中的 C11 源文件，同目录的三个共用头文件需一并保留。在分发目录打开 x64 MSVC 开发者 PowerShell，下面的命令把可执行文件放在 DLL 旁。

```powershell
cl.exe /nologo /std:c11 /utf-8 /Iinclude/cosmos examples/wire-junction.c lib/cosmos.dll.lib /Fe:bin/wire-junction.exe
if ($LASTEXITCODE -ne 0) { throw "示例编译失败" }
./bin/wire-junction.exe
if ($LASTEXITCODE -ne 0) { throw "示例运行失败" }
```

分发的独立示例包含 `"cosmos.h"`，搜索目录为 `include/cosmos`。应用代码若包含 `<cosmos/cosmos.h>`，则使用 `include` 作为搜索目录。重新分发时请从空的输出目录开始，以免混入旧版本留下的文件。

## 发行版本与 Git 标签

在根目录 `Cargo.toml` 的 `[workspace.package]` 中维护唯一的包版本，全部成员通过 `version.workspace = true` 继承。发行名称省略为零的修订号。SDK 根目录的 `VERSION.txt` 使用发行名称。C ABI 单独编号，兼容增量保留 `cosmos_v1_` 和原有分发路径。

| Cargo 版本 | 发行名称 | 附注标签 |
|---|---|---|
| 0.1.0 | 0.1 | `v0.1` |
| 0.2.0 | 0.2 | `v0.2` |
| 0.3.0 | 0.3 | `v0.3` |
| 0.3.1（修订示例） | 0.3.1 | `v0.3.1` |

功能版本依次递增次版本号并将修订号归零。对同一功能版本的修复可递增修订号。版本由维护者选定，每次发布只对应一个提交。初版的 `v0.1` 标记原始根提交。

1. 在根清单填写新版本，将 [CHANGELOG.md](../CHANGELOG.md) 的第一条二级标题设为对应发行名称，例如 `## 0.3`。用 `cargo generate-lockfile --offline` 刷新当前纯本地依赖的锁文件并核对差异。
2. 运行工作区检查、双配置验证和 SDK 打包。审阅文件后在 `main` 完成发布提交。
3. 在干净的 `main` 上运行[自动标签脚本](release/tag.ps1)。它从 Cargo 读取版本，核对工作区成员和最新版本记录，自动选择标签名与当前提交。脚本只在本地建立附注标签，不会提交或推送。

```powershell
pwsh -NoProfile -File ./scripts/release/tag.ps1 -WhatIf
pwsh -NoProfile -File ./scripts/release/tag.ps1
```

第一条仅预览，第二条创建标签。可用 `-Cargo` 指定 Cargo 可执行文件。已有附注标签指向同一提交时重复运行无副作用。工作树或暂存区有变更、分支错误、版本不一致，或同名标签类型或目标不同，脚本都会终止并保留原引用。

## 测试边界

`cargo check` 检查编译，不执行测试。各 crate 保留自身的测试模块。区域筛选与正交投影使用 crate 内的测试输入。

带有 `#[ignore]` 的压力与计时测试按用例单独运行，所需几何输入由测试构造。
