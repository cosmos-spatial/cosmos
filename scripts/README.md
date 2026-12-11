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

## 测试边界

`cargo check` 检查编译，不执行测试。各 crate 保留自身的测试模块。区域筛选与正交投影使用 crate 内的测试输入。

带有 `#[ignore]` 的压力与计时测试按用例单独运行，所需几何输入由测试构造。
