# cosmos-graph-checker

RBF09B 的 `endpoint_renumbering/` 只检查两张已经存在的真实有向多重图在两张完整排列下的端点保持，不产生新图、属性/来源迁移或发布资格。`check.rs` 入口先取消，再按旧V/新V/旧E/新E检查绑定，空域同样核验；`step.rs` 每步先取消、至多256条旧边，两个端点都通过后才推进，空图一次空步且末步直接完成。`edge.rs` 以旧到新 qE/qV 检验源/目标两条交换律，`compare.rs` 在真实新V中分别 resolve 两位置后比较精确 index；允许自环、平行边、孤立点及同 Source 自同构。

`endpoint_renumbering/cost/` 分别维护五个完整父、严格 const 加乘/max、两种排列的窄读取支持和运行查询，`C_endpoint=A+max(G,M)`。真实 Windows x64 独立参考得到 A=1127、G=1289、M=320、C_endpoint=2416；值为本机观测，不承诺 ABI 或机器栈硬界。

`endpoint_renumbering/contract/` 全部仅 cfg(test)：`host.rs` 定义 Plan/Outcome 和六独立列加完整 state 的三 owner 宿主；`host_cost.rs` 计十个完整新父、Qtoken 和显补实际 Q03B 的 K。两张 q 同时保活，单个位图在两次完整排列检查之间重新 loan/prepare/reset；每次申请失败沿 RAII 释放前序 owner，正常业务返回后显式 drop marks/qE/qV，再 seal，保留原业务错，仅成功业务最后观察同一取消 state。动态计完整 Layout 容量，坏形状尾部也按真实借用计入 B。

`host_cost_contract.rs` 提供独立 u128 十父/K/Qtoken/E 参考；`behavior.rs` 核四端含空绑定、非自逆不同排列、自同构、分别 resolve 和公有第257边拒绝；`lifecycle.rs` 核三处预算失败、释放后退账/封账、位图大→小/小→大复用、空图及真实业务后的最终取消；`steps.rs` 核真实256步/取消保持游标/空步/失败不推进。有限验证入口 `scripts/rbf-09b/run-green.ps1`，不重旧图、排序、树或发布矩阵；完整候选仍待独立审查。

RBF06C 的独立有限有向多重图 CSR Checker，依赖 base、memory、runtime、index 和 graph-schema；无 Producer 生产或测试依赖。沿 `no_std`，禁止 unsafe。

`check_directed_topology_csr` 对同一真实 Frozen 完整检查 shape、偏移、全部邻接槽、真实端点、行归属及严格边号顺序。完整槽数、真实行归属与严格顺序共同推出输入边恰好覆盖；保留自环、平行边和孤立点。该检查入口仍只签发绑定当前 Source 的 `CheckedDirectedTopology`。

文件职责：`checked.rs` 只定义 Ck/P/G 私有拥有类型并登记封闭子模块；`check.rs` 管理完整 worker 与初次 handoff；`offsets.rs` 和 `rows.rs` 管理有界连续扫描；`common.rs` 只观察取消；原 `cost/` 分别维护检查的完整父帧、准确支持投影、运行期查询和受检组合。检查失败返回同一 Frozen；Source/ledger/返回 slice 的寿命由原生借用约束。

RBF06D 的真实消费者为 `cosmos-graph-ops`。`checked/prepare.rs` 核 Source 真实对象身份，准备共享控制；失败恢复同一 Source/Frozen/费用，成功得到仅借 ledger 的 `PreparedDirectedTopology`。完整返回仍可能包含 Checked，须消费 Ok 分支后才解除 Source 借用。`checked/finish.rs` 最后观察取消，再进行 Runtime 唯一收口；拒绝返回完整 Prepared。成功 ClosedWithResult 后仅无失败构造 `DirectedTopologyResult` 并返回。`checked/read.rs` 保持原 packed_for，并只借出最终 packed。三个类型字段均私有，无 Clone/Copy/Default、任意构造、重绑、into_parts 或可写出口；P 无载荷读取。没有自定义 Drop，继续沿 Runtime/Memory 的实际释放及责任顺序。

`checked/cost/frames.rs` 实取发布全部完整帧；`support.rs` const 取真实 `u64_schema_support_costs::<VertexKind,EdgeKind>()` 的 Q03B，经 06D0 组合 Q03D，并覆盖控制布局、scalar 和指针比较；`query.rs` 实现 `C_publish=A_publish+max(E03D,K_publish)`。全部辅助在 const 求值，未知与溢出拒绝；不改变旧共享业务式。标准 drop 父边界分别计入，实际 payload/control 释放仍由 E03D 已审子链覆盖。

费用 `C06C=A+max(G,M,E64,K)` 保守计入全部新函数的完整参数、局部、返回、传播错误、Frozen 读取外包装和释放父接口，并覆盖实际既有子链及其查询执行。无额外动态检查工作区；调用方输入、载荷及新宿主父帧另计，机器栈/ABI/spill 和平台内部按规范05边界处理。

`tests/structure_contract.rs` 只消费手列候选；`tests/support/` 按实际 fixture 长度申请一个块、copy、freeze、完整检查和读取后释放并封账；`tests/resource_contract.rs` 提供独立 u128 宿主帧参考及真实资源边界。`src/check_contract.rs` 确定性核步骤、取消、同一 owner 和来源绑定；`src/cost/contract.rs` 独立重建全部生产帧与查询。

验证入口：`scripts/rbf-06c/run-green.ps1`，构建目录 `out/cargo/rbf-06c`，文本证据 `out/validation/rbf-06c`。仅新 Checker 的必要 Debug/Release 与借用编译正反例；历史隔离 RED 保留且不重复运行。

发布增量验证入口为 `scripts/rbf-06d/run-green.ps1`：新 `checked/cost/contract.rs` 独立 u128 核每个发布 H 和真实支持来源；组合/生命周期/资源/权限反例在真实消费者 graph-ops 验证。本地 pub 供具名 crate 协作，`publish=false` 不作为 SDK 权限隔离；具名验收与适用边界见 `docs/工程/COSMOS_RBF06D_Rust图结果共享发布与完整组合任务包.md` §9～10。
# RBF07C 独立源树检查

`tree/checked.rs` 私藏真实 `U64KeySource<K>` 借用和同一 Frozen owner；其子模块
分别承担完整入口/清理/最后签发、verify、位图、扫描、分支/叶、读取及受检整数。
`tree/cost/` 独立维护准确23父帧和实际旧支持组合，不并入旧 Directed 费用。
`lib.rs` 与 `tree/mod.rs` 仅登记模块和受控导出。`tests/tree_support/` 的两个 owner
宿主复用原有 copy/common 及其真实父帧，不复制旧 Directed 宿主大表。

`check_source_tree` 消费真实 Frozen 与 scratch，完整 reset 后扫描全部节点；失败
归还原 Frozen，scratch 退出前真实释放，成功仅形成调用内 `CheckedSourceTree`。
`packed_for` 按实际 Source 身份读取同一载荷；原始 u64 不是节点 Position。
独立发布仍留后继合同；07D读取增量见下节。
依赖仍为 base/memory/runtime/index/graph-schema，不依赖 Producer。

# RBF07D 已检源树读取

`tree/checked/access.rs` 是原Checked私有字段的子模块，定义真实树借用和下标
组成的`SourceTreeNodePosition`，并登记读取、值操作、受检转换及独立cost；
`access/node_kind.rs`只定义带载荷的`SourceTreeNodeKind`。`read.rs`按实际
Checked对象薄指针先核身份，再经真实07A View读取；同源同载荷的异树仍拒绝。
叶保留原Source借用，完整消费枚举后可在树释放后由存活Source读取。位置无
公开拼装/字段写入/重绑；手写Copy/Clone不增加K界，没有新Checked签发点。

`access/cost/`独立维护11个完整父帧、const支持及实际查询：
`C07D=A07D+max(C07A,M64,K07D)`。既有07C布局、检查算法、23H和费用保持。
独立常数查询不收取消参数，const空token只重建O(1)View；批量消费者仍须
在其原调用合同中有界受理取消，不能用空token继续已取消旧调用。

`tests/read_support/host.rs`是已有Checked上的具名读取段，专用`ReadProbe`
枚举和完整Hprobe分别维护；`E_probe=Hprobe+C07D`。Source/Checked/输入/
ledger/Frozen容量由外层保活计量，读取本身不申请、回收或seal。驱动准备
与日志在受控读取段外，不作为完整Producer→Checker→读取组合资源合同。
`tests/tree_read_*`及私有`access/contract.rs`覆盖真实读取、身份/寿命、账目
保持和必要局部不变量故障；私有伪状态仅cfg(test)，不扩大生产权限。

验证入口`scripts/rbf-07d/run-green.ps1`按cost/hostcost/fault/behavior/resource/
compile分组，产物`out/cargo/rbf-07d/green`，首次文本证据
`out/validation/rbf-07d/green-20261031-a`。候选仍待主线核证、原定义实际
映射及全新完整CP4，不由重要GREEN提前宣称首轮或静态树整体验收完成。

RBF09C：`src/u64_columns/check.rs`先真实09B端点，再核八view身份含空，vertex/edge_step按旧域经to_new逐项检查。item核全量与部分，compare_partial精确区分None与Some0且不比None载荷。`cost/`计七完整父及端点/Schema串行子链；生产依赖保持独立于Producer。成功不签新版本、来源关系或拥有发布资格。

## RBF09D 固定来源行独立保持

`origins/check.rs`先真实09B端点保持，再按参数序核四Origins的真实图/R身份，含零出现；独立vertex/edge_step按旧序to_new遍历全部行及出现，head比行长，item分别读取typed目标并由同一R.resolve比较编号。行归属、顺序、重复、空行与未引用R均保留；R不经实体q。每段至多256个行头/出现、空步先取消、末单位无尾观察。时间O(n+m+LV+LE)、控制O(1)，只读无申请/unsafe/回调。

`origins/cost`八父全和加max(CS,C09B)，全部参数/局部/Result/返回及传播Error计入；独立u128逐父/逐Q参考。此crate不调用或依赖Producer；共同Domain/Relation与09B列为TCB。保持以明确输入旧关系为基准，不认证外部业务事实、引用属性或拥有发布。

## RBF09E 引用列独立保持

`reference_columns` 真实09B先核端点，随后核四视图双域，按旧实体序独立核a'(qE(e))=qV(a(e))及部分定义域/Some目标保持。None/None忽略载荷，双方目标均真实新域resolve。六父加max(CS,C09B)，O(n+m)，每步256；不调用Producer、不签发全部字段或拥有发布。

## RBF07F 独立拥有源树

`tree/checked/owned` 在同一完整 Frozen 上逐出现比较原键，再经私有 `verify_view` 完整重置并扫描全树，随后回收 scratch 才签发。`CheckedOwnedSourceTree`、`PreparedOwnedSourceTree`、`OwnedSourceTreeResult` 沿同一 owner 恢复/准备/一次 Runtime 收口；结果显式 `try_clone`，Reader 新 Source 和节点位置绑定实际 Reader，不能复活原域身份。

三具名报价分别为 `owned_source_tree_checker_control_cost`、`owned_source_tree_result_control_cost`、`owned_source_tree_read_control_cost`，包含完整参数/Result/模式/恢复及查询支持。旧 verify 拆出私有共享核，旧父数从23变24，旧费用与独立参考同步。读取测试宿主独立计入已发布块的实际 payload/control，私有字段未扩大，Checker 未新增 Producer 依赖。

共享末释放沿未改 Runtime/Memory 泛型实现；既有私有计数实例是 u32，本项 u64 独立寿命和共享用例不冒称端到端私有计数。
# RBF09G 完整图检查、发布与读取

`src/renumbered_graph/` 从同一最终 Frozen 重建真实 Source 和双排列，独立核本次请求 p、最终存储 q、端点、四标量、精确0/1桥、固定R完整有序来源、两引用和全部 CSR。复用完整09C/D/E及既有 crate-private CSR 循环，不依赖 Producer 状态，也不扩大旧签发权限。

Checked 绑定同一 Request 对象；取消或 prepare/finish 失败保留完整恢复值。Prepared 只借 ledger，唯一 finish 成功后仅无失败包装。Result 自持唯一 SharedBuffer，显式 `try_share`；每次 Reader O(m) 建立自己的 Source/R，跨 Reader 同Kind位置运行期拒绝，None 先核身份。两个 new-from-old 与三个 at 的裸序号/occurrence 越界返回 `ResultIndexOutOfRange`，上下文均 None，拒绝前不读 q/目标项。

两个完整费用入口为 `directed_renumbered_graph_checker_control_cost()` 与 `directed_renumbered_graph_result_control_cost()`。新生命周期实测结合精确 Drop 接线，以及既有 Memory 的 `unique_drop_returns_payload_before_control_exactly_once`、`final_clone_outlives_creator_and_last_other_thread_returns_both_once` 物理回收证据；新 Graph 测试不读取私有释放计数，不声称机器栈已完成。

## 树账前静态支持

owned_source_tree_query_planning_control_cost::<K>() 提供旧 Checker、owned Checker 与 owned Result 查询执行的保守字节包络。先取得完整 schema 五字段及 bitmap 六字段，再复用 Memory 查询、Runtime 静态入口及由真实 two_buffer_cost_query 形成的 shared-result planning；Checker 不依赖 Producer。

K 仅需 Sized；返回 Option<u64> 必须在 const/inline const 中消费。任何必需未知或受检溢出均返回 None，非主导项也不省略，0×None 不变成零。运行期业务 parent/support 的成功不是查询执行支持的前件，错误返回也受覆盖。固定 DAG 为 O(1) 时间与空间，不申请存储、不观察取消、不报告诊断、无生命周期或并发共享。

包络不是最小峰值、机器栈、最终 E0 或存储/认证/发布资格；消费者运行期保留的完整对象仍计入自己的 H。

## 完整图重编号账前静态投影

`renumbered_graph/cost/preflight.rs` 覆盖七项 Checker/Result 查询及真实 06C combine，完整 Schema 与 G/QM/R64/R8 先成功；QD 只取同一真实 QB64，不引入运行期 QB8 或 Producer 依赖。

上述支持只返回必须在 const/inline const 消费的受控源码控制对象字节包络；未知/受检溢出拒绝，原业务查询、完整来源门槛、布局及签发权限保持。消费者运行期父、输入借用、机器栈和平台内部成本另计。相关有限独立参考与权限证据由 scripts/rbf-graph-preflight 入口执行，不等同最终图 E0 或业务验收。
