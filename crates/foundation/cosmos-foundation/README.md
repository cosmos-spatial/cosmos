# cosmos-foundation

RBF03F 新增 `cancellation_token_creation_control_cost()`，由私有 `token_from_state` 与 `empty_token` 严格取最大值，只覆盖 `CancellationState::token` 和 `CancellationToken::empty`。有状态父完整计引用参数、`Option<&CancellationState>` 表达式和 token 返回；空父完整计 Option 表达式和 token 返回。语言聚合与共享引用浅复制不虚构 Clone/普通 Some 调用链，目标尺寸均实取；两个必需来源、非主导 None、受检乘加继续严格传播。原 `cancellation_token_control_cost()` 只覆盖观察，含义与实现保持，两者不能互相替代。

新形成报价必须 const/inline const 消费；不覆盖状态创建、请求、观察、调用者的匹配/长期对象、所得 Option 的运行期槽或运行期执行报价的辅助帧，不建立实际 token、借用或准入权。`control_cost.rs` 共同维护实际形成源码映射，`control_cost_contract.rs` 对两个私有父和公开聚合分别用真实类型的独立 u128 参考核验；`cancellation.rs` 签名、对象或表达式变化须同步复审，后继最终入口另计完整 E0 和机器栈。

RBF08A 将 Error::new、CancellationToken::is_cancelled、两种受检转换和 native/base u64 checked_add/sub/mul 的实际完整帧集中到 `src/control_cost.rs`，独立 u128/严格算术合同位于 `src/control_cost_contract.rs`。七个无费用参数 `pub const fn` 中，ceil 是独立新叶，不进入六个旧叶或任何旧必需组。费用 None 表示描述不可表示，与业务参数失败分别处理；尺寸、乘加及非主导未知严格传播。业务签名、局部或子调用变化时须同步复审描述和 Memory、Index、Runtime 消费者。消费者须 const/inline const 求值，费用不含运行期执行报价自身的辅助帧；普通数值不签发准入，不代表机器栈/ABI/spill 或平台内部成本。

RBF01 的基础错误值、原生 `Result`、受检 `u64` 运算和存储尺寸事实，以及 RBF02 的最小取消原语。当前是供后继 Memory、Runtime、Index、Graph 组合的底层 crate；没有几何、分配器、准入签发或稳定 SDK/ABI 承诺。

| 职责/owner | 文件 | 对外入口与消费者 |
|---|---|---|
| 受控模块导出 | src/lib.rs | 根导出及 checked 模块 |
| 错误分类 | src/error_code.rs | ErrorCode，后继所有失败路径 |
| 错误阶段 | src/error_stage.rs | ErrorStage，后继失败上下文 |
| 固定字段错误值 | src/error.rs | Error、Error::new |
| 原生结果别名 | src/result.rs | Result，成功值成本仍取决于 T |
| 精确整数及平台换算 | src/checked.rs | checked_*，后继尺寸/位置计算 |
| 唯一尺寸工厂与只读事实 | src/storage_extent.rs | checked_storage_extent、StorageExtent |
| 单调停止请求与借用观察 | src/cancellation.rs | CancellationState、CancellationToken，分段批处理 |
| 基础控制费用唯一描述 | src/control_cost.rs | 原观察/算术叶与独立形成家族；const 消费 |
| 完整类型独参及严格边界 | src/control_cost_contract.rs | 真实类型 u128、两个形成父和私有 frame |

仅依赖 `core`，`no_std`、`forbid(unsafe_code)`，无第三方依赖、allocator、IO 或回调。取消状态由调用方显式共享，其余基础值不含共享可变状态。公开可调用性和 `publish=false` 均不替代后继权限设计。

尺寸允许一般正整数倍数取整，但成功只说明载荷/取整/容量/平台尺寸和 `isize` 上界已经核验；实际分配仍需 Memory 核验 Layout、资源和生命周期。字段私有且无默认构造，rounded getter 从唯一保存的请求尺寸派生。

取消状态只从未请求单调变为已请求；Token 的复制只保留同一状态的借用，空 Token 恒不取消。`Relaxed` 原子操作只传递停止谓词，不同步工作数据、不证明调用结束，也不授予释放或提交权限。当前要求目标支持原子 bool；状态寿命由 Rust 借用约束，停止请求后仍须等待实际访问结束。

RBF01 合同宿主为 `tests/contract.rs`；隔离 RED 位于 `tests/fixtures`，不参与正常 Cargo 发现，运行入口见 RBF01 脚本。RBF02 只定点运行新增 `tests/cancellation.rs`，入口见 RBF02 脚本。实施候选的独立批准由主线记录，测试通过本身不代表全库验收。
