# COSMOS

**Canonical Organization of Spatial Models, Operations and Structures**

空间模型、运算与结构的规范化组织体系

简体中文 · [English](README.en.md) · [版本记录](CHANGELOG.md) · [能力与接口](docs/平面几何能力与接口.md) · [C SDK](include/cosmos/README.md) · [架构与规范](docs/README.md)

COSMOS 是面向 PCB、EDA 和 CAM 的二维精确几何内核。它用点、线段、解析圆弧和闭区域描述板框、铜区、走线与孔。Rust 核心通过版本化 C ABI 提供几何运算和结果读取。

> 从形态到秩序，从秩序到空间。

## 几何能力

| 能力 | 工程用途 |
|---|---|
| 点集、线弧和区域 | 构造平面对象，读取边界、孔和连通分量 |
| 集合运算 | 求并、交、差与对称差，支持多区域组合及有序材料操作 |
| 材料与来源 | 合成不同宽度的线弧和圆焊盘，按覆盖层数提取材料，追溯成品边界、共边和孤立接点的来源 |
| 空间关系与量测 | 判定区域内外及边界关系，定位铜岛和孔，计算真边界净距、面积、周长和投影间隙 |
| [静态场景](scripts/bridge/scene.c) | 按对象查询邻居，联合检查净距、禁入和包覆，按冲突回查规则和对象标识。两件材料均非空时可取一组精确最近点对 |
| 有向行程 | 按原轮廓识别出入接点、共边和[连续行程](scripts/bridge/wire-runs.c)，按材料分量或单次连续行程计长 |
| 制造相关构造 | 缓冲走线、偏置材料、在支持域内求 Minkowski 和及约束 Delaunay 三角网 |

两个铜区共边时，普通交保留共享曲段，二维正则交为空。查询相交维度即可区分共点、共边和面积重叠。距离查询给出几何量，应用可用自己的工艺阈值作出规则判定。

例如，一条走线折返两次经过同一段铜边，求几何支撑长度时该段只计一次，按行程计长时会计入两次。参见[有向行程示例](scripts/bridge/wire-visit-length.c)和[按工程问题选择接口](docs/平面几何能力与接口.md)。

## 精确性与使用边界

- 默认长度单位为纳米。输入、可表示的构造和输出类型由各入口的合同决定。
- 中间计算保留精确值和解析圆弧。制造网格是显式导出目标，导出后的坐标具有自己的转换合同。
- 候选构造和独立检查各有职责。输入不合法、资源不足或取消时，入口返回相应状态。各能力的适用条件与当前函数签名以[架构规范](docs/README.md)和[公开头文件](include/cosmos/cosmos.h)为准。

## 构建并使用 C SDK

在 Windows x64 的 MSVC 开发者 PowerShell 中，使用 PowerShell 7、支持 Rust Edition 2024 的 MSVC 工具链及 Windows SDK。从仓库根目录执行以下命令。

```powershell
cargo check --workspace --all-targets --locked --offline
pwsh -NoProfile -File ./scripts/bridge/package.ps1
pwsh -NoProfile -File ./scripts/bridge/verify.ps1 -Configuration Both
```

SDK 输出到 `out/sdk/cosmos-c-v1-windows-x64/`。包内 `VERSION.txt` 记录 COSMOS 发行版本，`examples/` 提供可独立编译的 C11 示例。应用包含 `<cosmos/cosmos.h>`，链接 `lib/cosmos.dll.lib`，并把 `bin/cosmos.dll` 放在可执行文件旁。[共边查询 C11 示例](include/cosmos/README.md) · [构建与验证](scripts/README.md) · [C ABI 手册](crates/cosmos-ffi/README.md)

## 许可证

COSMOS 的自有源码、SDK 和文档按 `MIT OR Apache-2.0` 发布，使用方可任选一项。单独标明来源或许可的资料遵循其适用条款。[MIT](LICENSE-MIT) · [Apache-2.0](LICENSE-APACHE)
