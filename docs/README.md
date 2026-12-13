# COSMOS 核心文档

应用开发从 [C SDK 示例](../include/cosmos/README.md)、[ABI 手册](../crates/cosmos-ffi/README.md)和[构建说明](../scripts/README.md)开始。

[平面几何能力与接口范围](平面几何能力与接口.md)按工程问题列出库内 Rust 与 C ABI 的可用入口、适用边界及对照实例。

## 工作区结构

[根清单](../Cargo.toml)列出 22 个 Rust 包。下表按实现职责组织，具体依赖由各包清单声明。

| 目录 | 职责 |
|---|---|
| [foundation](../crates/foundation/) | 受检算术、内存、执行、索引和诊断 |
| [numeric](../crates/numeric/) | 精确数值与多项式 |
| [topology](../crates/topology/) | 图结构、候选生成和图操作 |
| [geometry](../crates/geometry/) | 点集、线弧相交、区域边界和三角剖分 |
| [verification](../crates/verification/) | 独立检查及结果发布 |
| [operations](../crates/operations/) | 制造网格输出原语 |
| [cosmos-api](../crates/cosmos-api/README.md) | 库内 Rust 组合接口和几何操作 |
| [cosmos-ffi](../crates/cosmos-ffi/README.md) | 对外 C ABI、句柄和错误状态 |

## 架构规范

1. [核心语义与接口层级](../specs/architecture/01_核心语义与接口层级.md)
2. [术语与职责](../specs/architecture/02_术语与职责.md)
3. [认证与生命周期](../specs/architecture/03_认证与生命周期.md)
4. [模块与依赖](../specs/architecture/04_模块与依赖.md)
5. [执行存储与性能](../specs/architecture/05_执行存储与性能.md)
6. [治理与验证](../specs/architecture/06_治理与验证.md)

[点集与基础谓词](../specs/foundation/01_PointSet与基础谓词候选.md)定义整纳米点域和固定宽度精确谓词。[底层通用结构合同](../specs/foundation/02_底层通用结构合同.md)定义受控缓冲、权限和迁移等内部规则。

## 测试资料

仓库内的测试使用自建几何输入，覆盖精确结果、受控资源、取消及发布检查。
