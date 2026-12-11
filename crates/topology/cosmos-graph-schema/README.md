# 有向图及源树 schema

本 crate 实现 RBF06A 及 RBF06B 的具名独占切分：有限有向多重图的真实输入来源、单块 `u64` CSR 请求布局、只证形状的未认证只读候选，以及全部具名操作的控制费用查询。生产依赖为 base/index/Memory；Runtime 仅为验证依赖。`no_std`、`forbid(unsafe_code)`，无生产动态申请、全局身份、任意重绑或结构认证。

| 文件/组件 | 职责与消费者 |
|---|---|
| `kind.rs` | 顶点/边实体种类；Domain/Position 的类型参数 |
| `common.rs` | 新父帧自己的取消、读值、换算与加法；Source/Layout/Candidate 消费 |
| `source/definition.rs` | 独占两真实域与两输入借用，受控域导出 |
| `source/construct.rs`、`step.rs` | 完整端点检查及至多256项的共同生产步骤 |
| `source/endpoints.rs` | 实际 E.resolve 后读取真实端点并形成真实 V 位置 |
| `topology/layout.rs` | 唯一 BufferLayout 与三个私有区间起点 |
| `topology/split.rs` | 唯一布局的五段独占切分；Producer 消费，不检查 CSR 内容 |
| `topology/candidate/` | 精确解码、实际Source核验及原值查询；不检查CSR内容 |
| `cost/frames.rs`、`chains.rs`、`query.rs` | 完整类型槽、串行子链和运行期常量查询 |
| `cost/contract.rs` | 独立u128逐槽/逐链参考与实际聚合的未知/溢出反例 |
| `tests/schema_contract.rs` | 来源、退化、布局及未认证读取的crate外行为 |
| `tests/support/`、`resource_contract.rs` | 完整实际单owner宿主、有界复制、完整控制帧及资源不变量 |

Source 的 `n` 是逻辑顶点数，孤立点、平行边、自环及输入边序全部保留。同长外Source的边位置仍返回 `ContractMismatch`。单块依次为 `[n,m,s[m],t[m],offsets[n+1],out_edge_ids[m]]`，字数逐项受检为 `n+3m+3`；空图为 `[0,0,0]`。

Candidate 只核长度、两个头部和可读布局，返回原始整数。重复/漏边、错行、错端点、非单调偏移都不因此获得认证；后继须从实际 Frozen 候选独立检查。当前借用结束后 packed 可复用，不能把借用期间防写等同永久封存。

费用取完整新父帧加实际串行子链最大值；底层只消费 RBF05D 五字段投影。两种 View 端点包装实际直接尾返回，没有新增 `?` 传播 Error 槽，故其 H 为参数、起点与完整返回；这一具名精化已获原定义身份批准（任务§9.4）。Source端点链和其他实际传播槽均完整计入。const规划的任何子链未知、加法或乘法溢出均拒绝完整报价；查询不签发资源准入。

验证入口及原始证据说明见 `scripts/rbf-06a/README.md`。生产/GREEN通过仍需主线核证、原定义实际映射及新独立完整CP4后才可标记本项完成。

首次必要GREEN已经通过，两配置均实际运行新lib、crate外schema行为和实际资源宿主；C06A=1289、C_outer=1631、完整宿主E=2920。metadata取得E0506/E0505目标拒绝及同依赖复用正例0。

RBF06B 新增 `Layout::split_initialized_mut`：精确匹配全初始化块长度后，从尾向前以四次 `split_at_mut_checked` 取得 header/s/t/offsets/out 五片；无写入，长度失配为 CandidateRejected，内部起点矛盾为 IIV，成功五片不重叠且覆盖原块。返回寿命只绑定 packed，不能从 Frozen 获得写权限。四个 Option、四个 let-else pair、八个解构切片、最终 P5/完整 Result 均计入新帧。

当前 schema 整体费用纳入此新入口及标准 checked split 完整接口，不固定为旧06A的1289；上段数值仅为该历史候选证据。新费用独立 u128 参考、短/长/空/孤立切分和旧06A直接受影响宿主费用参考随 RBF06B 脚本核验，原有 Source/Candidate 行为矩阵没有重复运行。

RBF06B 首次必要 Debug/Release 实测 H_split=609、split 完整链=1265，旧 View 链1289仍主导，因此当前整体 G 仍为1289。旧06A直接受影响宿主费用参考真实重跑，C_outer=1631、E=2920保持；相同数值来自新增链后的完整受检计算，没有沿用常量代替新报价。

## RBF07A 源树两列与真实来源视图

`tree/schema.rs` 集中声明私有字段，`schema/layout.rs` 受检形成无头两列，
`schema/view.rs` 建立当前来源绑定并按对象身份核对，`schema/read.rs` 先检查节点
范围再读原始精确 u64。Source沿用 `U64KeySource<K>`，不增加K的trait界或新来源域。
n=0时N=0，否则N=n+(n−1)，唯一载荷为前N字left_or_source、后N字right。

`SourceTreeCandidateView` 只证明形状与可读解释；同长同值外Source返回
`ContractMismatch`，正确长度的坏树仍可解码。构造首先观察取消；节点越界返回IIV。
它同时保活Source及packed的只读借用，不提供可写、复制、默认或认证出口。

`tree/cost/frames.rs` 按完整类型维护十二新H，`parent.rs` 只在const求其和A07A；
`query.rs` 实际依次查询C05与G06A，再受检计算A07A+max(C05,G06A)。旧图报价保持
独立，不包含树报价；不扩旧模块可见性，也不复制其费用公式。
`tree/cost/contract.rs` 独立u128核新槽及最终组合，`tests/tree_schema_contract.rs`
核原值/来源/取消/容量，`tests/tree_support/` 与 `tree_resource_contract.rs` 提供
两真实范围的完整单owner宿主、实际回收及跨256复制→解码组合。copy算法及两帧直接
复用原support，不重旧矩阵；执行入口见 `scripts/rbf-07a/README.md`。

本项候选仍待主线核证、原定义实际映射和新的完整独立CP4；不声明已构造树、
独立Checker、已检结果或静态树/首轮整体完成。

## RBF09A 真实图顶点标量属性借用

`VertexU64PropertyView`关联真实`DirectedGraphSource`与完整`values[n]`；
`PartialVertexU64PropertyView`另借`present[n]`，标记0为None、1为Some原始u64，
Some(0)/Some(MAX)均合法。首次关联只声明本次列与来源绑定，不追认此前业务历史。
来源、端点、值与标记分别保活，无static前件、复制/默认/重绑、可写或认证出口。

| 文件/组件 | 职责与直接消费者 |
|---|---|
| `vertex_property/definition.rs` | 两种视图私有字段及各借用；构造和访问消费 |
| `construct.rs`、`presence.rs` | 先取消、受检形状、完整0/1分步检查及受检u8读取 |
| `identity.rs` | 实际内嵌非ZST顶点域身份比较，空域同样拒外源 |
| `access.rs` | 从Source取长度，先resolve再读原值/缺省标记 |
| `cost/frames.rs`、`parent.rs`、`query.rs` | 十四完整父帧、受检const父和及真实G子查询组合 |
| `presence_contract.rs`、`cost/contract.rs` | 生产步骤的确定性取消边界、独立u128槽参考和严格未知/溢出 |
| `tests/vertex_property_contract.rs` | crate外值oracle、实际身份、形状、257项尾坏标记和入口取消 |
| `tests/vertex_property_support/`、`vertex_property_resource_contract.rs` | 五实际非重叠借用范围、四完整宿主帧与真实账目退出 |

全量构造O(1)，部分构造O(n)、每步最多256项，均额外O(1)、无动态申请。
空部分仍一次空步骤，末非空步骤后直接完成；read不保留token或增加轮询。
读取先实际Domain.resolve，故同长外来源即使缺省也返回ContractMismatch；
形状/标记错CandidateRejected，表示换算错RepresentationCapacityExceeded，
合法视图内部失守IIV。将来Source改成共享/间接域须重审当前身份表示前件。

`vertex_u64_property_control_cost()`实际返回`A14+G`，包括新查询执行；旧G独立保持。
全类型槽和乘加在const中受检，未知包括0倍未知均拒绝，不按优化消除槽。
私有验证宿主按四u64片和一u8片真实长度核B，`D=0`、
`E=Ahost+max(C03E<u64>,G,C_property)`、`L=B+E`、`R=L-shortfall`。
它先规划和new再进入业务取消，helper退出后seal/snapshot；这不是公开SDK入口
优先级。无动态支取/释放，不把Sealed当作owner回收证据，平台栈/OS/CRT另核。

具名执行入口及原始证据见`scripts/rbf-09a/README.md`；候选须经主线核证、
原定义实际映射及全新完整独立CP4。本项不交付迁移、重编号、引用/边属性或发布。

RBF09C：`src/edge_property/`按真实Source边域提供全量/部分u64视图；construct负责形状/0与1标记，identity负责含空真实身份，access先resolve再读取。`src/property_presence/`是Vertex与Edge的唯一标记读取、256步验证及四父来源；Edge费用按实际Edge类型完整十四父加G，不借Vertex数值代价。直接消费者是GraphProducer与独立GraphChecker；成功不签来源历史或发布资格。

## RBF09D 固定原始来源行

`OriginalSourceKind`仅声明本次固定原始出现域R的种类；不建立全局owner/注册表或虚构载荷。`origins/definition.rs`的VertexOriginsView/EdgeOriginsView各只持已检RelationView，图域/R/offsets/targets四寿命独立。construct完整检查所有CSR；binding先实际图域后实际R，含空；access只读完整出现及typed目标。空行、顺序、重复和未引用R均合法，初次关联不证明外部业务真实性或遗漏覆盖。

`origins/cost`登记十三完整父，CS=AS+max(G,RV,RE)，严格传播未知/溢出，复用crate既有算术。消费者为Graph Producer、独立Graph Checker及私有GraphOps资源宿主；新字段不提供重绑/可写或资格签发出口。共享Domain/Relation读取是TCB，H/CS不代表机器栈。

## RBF09E 具名引用属性

`reference_property` 管理全量 `EdgeVertexReferenceView`（E→V）及部分 `PartialVertexEdgeReferenceView`（V→E）的构造、融合范围扫描、双域身份和 typed read。None 不解释载荷，Some(0) 是真实边0；空域及None仍核Source身份。`cost` 保存十五父及共享presence三公式，完整报价为AS+G；构造O(n+m)，读取O(1)，返回Position只借Source。消费者为独立Producer/Checker；不签发字段历史、全部字段保持或拥有发布。

## RBF07F 单块拥有源树 schema

`tree/owned` 定义唯一 `[n,keys,left,right]` 完整布局、同块解码和未认证候选。空源仍有一字头；解码不赋予键保持、全树或发布资格。`owned_source_tree_schema_control_cost` 覆盖新完整父和具名 u64 标准切片链，旧 07A 支持按真实查询取得。消费者为新复制 Producer、联合 Checker 与结果 Reader；边界和验证见 RBF07F 任务包。
# RBF09G 完整图请求与候选

`src/renumbered_graph/` 承担本次真实 Source/R、请求 pV/pE 与八视图的绑定，以及固定23段完整块的受检 Layout 和只读 Candidate。Request 不认证 p 为双射；Candidate 只核精确形状，不签发完整检查或发布资格。段片保留底层寿命，无公开整数段号、可写分片或任意签发出口。

消费者为 GraphOps 的完整构造和 GraphChecker 的同 Frozen 检查/Reader。Schema 完整费用入口是 `directed_renumbered_graph_schema_control_cost()`；全部新父、聚合返回和必要旧来源严格参与，未知和溢出拒绝。控制费用不代表动态载荷、完整宿主或机器栈。

## 树账前静态支持

owned_source_tree_preflight_control_cost::<K>() 提供树创建账前布局和查询执行的保守字节包络。依次从完整固定 marker schema 形成 G0，从 Index 真实 Source 投影形成 G1，再覆盖 owned 布局和查询；所有 H 直接复用所属描述。

K 仅需 Sized；返回 Option<u64> 必须在 const/inline const 中消费。任何必需未知或受检溢出均返回 None，非主导项也不省略，0×None 不变成零。运行期业务 parent/support 的成功不是查询执行支持的前件，错误返回也受覆盖。固定 DAG 为 O(1) 时间与空间，不申请存储、不观察取消、不报告诊断、无生命周期或并发共享。

包络不是最小峰值、机器栈、最终 E0 或存储/认证/发布资格；消费者运行期保留的完整对象仍计入自己的 H。

## 完整图重编号账前静态投影

`renumbered_graph/cost/preflight.rs` 单源复用原布局 H 与六查询 H，完整 Schema 支持先成功，形成 G。`support.rs::usize_get_mut` 是旧标准叶的单源提取；四组件只重导出原 query H，Origins 原完整父数组末项改调原式提取的 query。

上述支持只返回必须在 const/inline const 消费的受控源码控制对象字节包络；未知/受检溢出拒绝，原业务查询、完整来源门槛、布局及签发权限保持。消费者运行期父、输入借用、机器栈和平台内部成本另计。相关有限独立参考与权限证据由 scripts/rbf-graph-preflight 入口执行，不等同最终图 E0 或业务验收。
