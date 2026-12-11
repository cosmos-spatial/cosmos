# 有向图 CSR 与静态源树 Producer

本 crate 实现 RBF06B 的受控构造：从真实 `DirectedGraphSource` 向已取得的独占 `LoanBuffer<u64>` 写入 `[n,m,s[m],t[m],offsets[n+1],out_edge_ids[m]]`。`no_std`、`forbid(unsafe_code)`；生产只依赖 base/schema/index/Memory，Runtime 仅为验证依赖。构造成功仅完成未认证 Building，freeze 只结束写权限；独立 Checker 和结果发布由后继任务承担。

## RBF07B 静态源树

`build_source_tree<K>` 读取真实 `U64KeySource<K>::len`，按07A布局向独占Loan
顺序追加完整两列；不读取键值，不增加K的Copy/Clone/Default等界。n=0为空，
非空N=2n−1，前n−1个节点为分支，孩子为2i+1/2i+2；其余叶的源号为i−(n−1)。
重复键仍保留每个出现；不保证DFS输入顺序、几何邻近或空间加速质量。

| 源树文件/组件 | 职责与消费者 |
|---|---|
| `src/tree/build.rs` | 入口先取消，真实布局/容量预检后truncate0并接线 |
| `src/tree/emit_loop.rs`、`emit_step.rs` | 唯一持久进度Loan.len，最多256字一步，允许跨列 |
| `src/tree/word.rs` | 精确闭式单字，先核node范围，再计算孩子或叶源 |
| `src/tree/cost/` | 五个完整新父帧、const受检父和及真实两旧查询 |
| `src/tree/step_contract.rs` | 同状态取消保持256字、decoder拒绝及新完整调用重建 |
| `tests/tree_producer_contract.rs`、`tree_support/oracle.rs` | 手列及514字完整公开入口；逆父、奇偶、全覆盖独立oracle |
| `tests/tree_support/cost.rs`、`host.rs`、`tree_resource_contract.rs` | 单实际输入B、完整真实owner冻结/回收及独立宿主费用 |

入口取消、布局或容量拒绝保持旧前缀；truncate后取消/失败仅保留私有初始化事实。
空步仍观察取消，最后步完成后直接返回，后继检查/提交另行取消裁决。无递归、
回调、unsafe或额外动态工作区；时间O(n)、控制O(1)，完整输出已有容量需2N个u64。

`source_tree_producer_control_cost<K>` 返回 `C07B=A07B+max(C07A<K>,C06B)`。
A07B是build/loop/step/word/query五个完整H之和；两个旧查询均实际执行且失败
原样传播，不把新树并回旧C06B。C07A含C05真实Source与Loan链，C06B含Producer
observe/to_u64及scalar支持；没有复制旧私有费用、开放新投影或改变旧权限。

真实单输入宿主使用 `E=Ahost+max(E03B,C03E,C07B,Khost,Qhost)`、`L=B+E+D`。
完整out帧含14个局部u64与shortfall共15个，run完整保留创建/冻结Result、成功
两个Frozen槽、失败tuple/解构Error/恢复Building及显式drop帧。正常freeze失败
由同一布局与成功build后件排除；未人为传错expected。Frozen不读取、不签发，
真实回收后才seal；精确预算、缺1与入口取消核实际U/H终态。

五H与宿主使用独立u128逐槽核对，实际const聚合覆盖未知、非主导未知、0×None和
受检乘加溢出；最后checked_add/ok_or故障只称叶表达式验证，固定真实query的整体
不可达Err留静态映射审查。费用不等同机器栈/ABI/spill或OS/CRT内部共享成本。
入口与首次证据见 `scripts/rbf-07b/README.md`；当前候选待独立实际映射及全新CP4。

## RBF06B 稳定有向图 CSR

| 文件/组件 | 职责与消费者 |
|---|---|
| `build.rs` | 入口取消、唯一布局和完整容量预检、初始化、四阶段串行接线 |
| `checked.rs`、`access.rs` | 无分配的取消、精确换算/加法和受检读写定位；父帧单独计量 |
| `copy_count.rs` | 按输入边号复制两端点并计度；单项三写槽全部定位后提交 |
| `prefix.rs` | degree 原地受检前缀和，末值必须等于 m |
| `reverse.rs` | 反向边号配合行尾回填，保持每行稳定边号后缀 |
| `restore.rs` | 左移恢复 offsets，并把最后 offset[n]=m 计为一个逻辑项 |
| `cost/` | 完整 H、新父路径 A、具名支持 K、当前 schema G 和完整查询 |
| `cost/contract.rs` | 独立 u128 逐帧/逐路径/最终费用及实际未知/溢出聚合反例 |
| `step_contract.rs` | 同一生产 step 的确定性 256/257、真实 owner/ledger 取消及准确中间状态 |
| `tests/producer_contract.rs` | 手列主例、同源稳定顺序、空/孤立图及预检保持旧值 |
| `tests/support/`、`resource_contract.rs` | 完整单 owner 来源→构造→结束借用→freeze→回收→seal 宿主及独立费用 |

设 d_v 为源为 v 的边数，P_v 为更小源顶点的 degree 和。copy 后 offsets[v+1]=d_v；prefix 后为 P_v+d_v。reverse 从 e=m−1 递减，先减对应行尾再放 e，保持 offsets[v+1]=P_v+该行剩余边数，每行已写后缀递增；结束得到 offsets[v+1]=P_v。restore 从低位向高位左移，写低位不覆盖后续未读位置，最后写 m。孤立点、自环、平行边与每个边出现全部保留，无排序、去重或重编号。

四个长阶段每次调用同一生产 step，先观察取消，再完成至多256个逻辑项；空阶段也观察取消。单项必要定位/数值检查全部成功后才写，不设中途取消。restore 共 n+1 项；n=0 仍写唯一边界0。最终 restore 成功后不追加迟到取消。时间 O(n+m)、额外控制 O(1)，最终单块外无动态 scratch。容量/布局预检失败保持旧 output；开始初始化后取消/失败不交付完整图，`len=T` 仅代表初始化事实。

`directed_topology_producer_control_cost` 返回 `C06B=A+max(G,K)`。G 每次查询当前 schema 完整报价，包含新五段独占切分；K 由 RBF05D scalar/domain、具名四字段写 Loan 投影及标准 get_mut 完整接口组成。Domain.resolve 的真实链包含 Position.index，故域组结构性覆盖该访问。Loan 四字段引用 index 私有既有唯一公式，没有复制；任一整体未知、非主导路径未知或受检加乘溢出均拒绝报价。

所有 H 保守计完整参数、具名局部、完整 Result/tuple/Position 及真实 `?` 传播 Error，不抵扣被移动或优化消除的槽。schema split 使用四个 Option、四个 let-else 匹配 pair、八个解构切片和最终 P5；let-else 避免额外 match 返回 pair。宿主完整保留创建 Result、FreezeResult、成功匹配与最终 Frozen、失败 tuple/解构 Error/原 Building，以及显式 `drop` 的 Bld 参数和 unit 返回。`_frozen` 名称只避免未使用警告，仍完整持有并真实析构。

单 owner 宿主先按两条实际独立输入计 B，唯一 Layout 计完整载荷 D，`E=Hout+Hrun+Hdrop+max(E03B,C03E,C06B,HOST_K,HOST_Q)`。helper 先建立真实 Source，再取得 owner/loan、构造，结束全部写借用后 freeze；成功 Frozen 直接析构，失败完整原 owner 显式 drop。外层保留业务 Result，无条件在 helper 回收后 seal，返回封账快照；不读取 Frozen，不 prepare_shared 或 finish。底层 E03B 的冗余容量槽不转借给本项父帧。

费用是受控工作集的字节上界，标准基础操作采用已批准完整接口 TCB；不是 ABI/spill、标准库或平台完整机器栈、OS/CRT 共享内部成本的证明。测试断言/打印/夹具分配位于验证驱动，未伪装成受控生产宿主。执行入口、首次失败及原始证据见 `scripts/rbf-06b/README.md`。

首次必要 Debug/Release 均通过，无非预期失败或编译警告。实际 A=1230、G=1289、K=383，C06B=2519；Hbuild=505、Hcopy_loop=145、Hcopy_step=492、Hprefix_step=260、Hreverse_step=364、Hrestore_step=237、Hquery=145。宿主 Hout=817、Hrun=776、Hdrop=56，HOST_PARENT=1649、HOST_K=640、HOST_Q=436，E=4168；主例 B=96、D=216、H=4480，实际释放后 seal，P=0、U=E 且峰值保持。未知/溢出、源错、提前取消、真实预算拒绝及四阶段取得后取消均按重要用例通过。

256项边界用例的首 step 已返回 complete；测试随后主动发起的新 step 仍先观察取消，这不是完整 loop 追加迟到轮询。257项用例则在首步后未完成，取消保留真实 cursor/sum、复制前缀、反向已写后缀或恢复中的混合 offsets，均不 freeze。一次 metadata 借用反例以唯一 E0505 阻止活跃写视图期间冻结，同依赖借用结束正例退出0；实际冻结/销毁由资源宿主另行执行。

RBF09C：`src/u64_columns/build.rs`核真实双map及四旧view，六容量全预检后重建输出；vertex/edge_step分别至多256实体，emit按新位置经to_old取原值。Some写1及原值，None写0及实际初始化0。`cost/`计六完整父及实际Schema/Map/Loan子链。六Loan构造结果供最终Source上的Schema绑定和独立Checker消费，成功只完成本次四类标量列。

## RBF09D 固定来源行构造

`origins/build.rs`在真实最终old/new Source、两map、同一R及旧V/E来源上，四输出完整预检后清前缀，按新序to_old搬运，R编号不经q。vertex/edge_step每段行头及出现共至多256；head负责行长及空行offset，emit负责单次目标及末offset。末目标成功即推进唯一targets前缀和出现状态；末offset失败保持row未完成及occurrence=length的仅Err退出态，私有step拒续跑，公开重试全预检重置。只保留准确未完成前缀，不构view或发布。

`origins/cost`为入口、V/E各step/head/emit及query八父全和，加完整Schema、两map读取及七字段Loan支持的串行最大链。未知/溢出拒绝，未使用字段未知仍不能投影。四输出排他，旧图/R/列/p/q只读保活；O(n+m+LV+LE)/O(1)控制，无生产分配/unsafe/回调。消费者为私有资源宿主；独立Checker不依赖本crate。

## RBF09E 引用列生产

`reference_columns` 按新载体序用p读取旧字段，使用目标种类q转换引用并在真实新目标域resolve，写入三条Loan。写前完整预检保持旧前缀；None实际写0/0。部分列双append后次失败保留不齐前缀，不回滚或续算。六完整父加Schema、双向map及两型Loan完整来源峰值；O(n+m)，每步最多256实体，无分配或公开发布。

## RBF09F 原始端点列生成

`endpoint_columns/build.rs` 提供 `build_directed_renumbered_endpoints`：真实 old Source、目标双 Domain、两完整 PermutationView 与两个独占 Loan；写前依序核取消、四端身份、边数换算、两容量和再次取消，之后才清前缀。`step.rs` 每次最多256边、空步先取消、末步无尾观察；`item.rs` 按新边序以 pE 取旧边，再以 qV 转换两端，在真实目标 V resolve 后依次 append。次 append 失败只留真实不齐前缀与未推进 next，直接续步 IIV，完整入口重建。不申请、不构 Source、不签发认证或拥有发布；自环、平行边、孤立点及全部边保持，目标允许同域自同构。

`endpoint_columns/cost/` 为 build/step/item/query 四完整父全和，加 Schema G、V.check_domains/to_new 与 E.check_domains/to_old，以及 Loan64 len/capacity/truncate/append 串行峰值。先完整取得两个 read 记录及七字段 Loan 来源，未选字段未知同样拒绝；V.to_old 没有生产消费者，未增加其依赖。所有支持和父尺寸只在 const 求值，未知、零倍未知及加乘溢出均严格传播。费用是受控工作集控制上界，外层 owner、动态块、输入及机器栈另核。

消费者为 GraphOps 的 cfg(test) 五 owner 宿主。行为/step/独立 u128 费用及 metadata 由 `scripts/rbf-09f/run-green.ps1` 分组执行；实际运行与独立审批以 RBF09F 任务包为准。

## RBF07F 完整块复制

`tree/owned` 的 `build_owned_source_tree` 核真实 Source 与临时 View 后，逐原出现复制键和两树列到同一 Loan；每段至多256字。成功只完成未认证 Building，不移贴临时树认证。`owned_source_tree_producer_control_cost` 取得新 schema 与旧 Producer 的真实支持，并计全部新父/查询槽。52源的真实复制边界与同状态取消由具名合同驱动。

## 树账前静态支持

owned_source_tree_query_planning_control_cost::<K>() 提供 J06B、J07B 与 owned Producer 查询执行的保守字节包络；复用 Schema G 和所属 query/combine H，不执行扫描或写入，不新增 Runtime 依赖。

K 仅需 Sized；返回 Option<u64> 必须在 const/inline const 中消费。任何必需未知或受检溢出均返回 None，非主导项也不省略，0×None 不变成零。运行期业务 parent/support 的成功不是查询执行支持的前件，错误返回也受覆盖。固定 DAG 为 O(1) 时间与空间，不申请存储、不观察取消、不报告诊断、无生命周期或并发共享。

包络不是最小峰值、机器栈、最终 E0 或存储/认证/发布资格；消费者运行期保留的完整对象仍计入自己的 H。

## 完整图重编号账前静态投影

既有根 `cost/preflight.rs` 保持原树 J06B 路径，并追加本图五查询 P；四组件只重导出原 query H。原树 contract 正文原样迁入 `cost/preflight_contract.rs`，原名称/断言保持，再追加本图独立参考。

上述支持只返回必须在 const/inline const 消费的受控源码控制对象字节包络；未知/受检溢出拒绝，原业务查询、完整来源门槛、布局及签发权限保持。消费者运行期父、输入借用、机器栈和平台内部成本另计。相关有限独立参考与权限证据由 scripts/rbf-graph-preflight 入口执行，不等同最终图 E0 或业务验收。
