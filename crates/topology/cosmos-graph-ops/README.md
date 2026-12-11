# cosmos-graph-ops

有限有向多重图共享准备、调用内已检源树及独立拥有源树创建的组合组件，真实消费者为图结果/源树构造入口和各自完整宿主。生产依赖 base、memory、runtime、index、graph-schema、graph-producer、独立 graph-checker 与 diagnostics；Checker 不反向依赖 Producer 或本组件。沿 no_std，禁止 unsafe，无第三方依赖。

`src/prepare.rs` 只负责单块 Building→Producer→freeze→独立 Checker→共享 Prepared 的编排。传入 layout 是请求事实，各实际步骤仍核自身条件；所有失败 owner 都在返回原错误前回收。输出 `Result<PreparedDirectedTopology<'l>>` 只保留 ledger 寿命，worker 已消化带 Source 的失败 owner；不返回资格可伪造的 parts 或引用。最后取消与发布由 Checker 封闭 Prepared 的 finish 执行。

`src/cost/frames.rs` 实取 worker 全部参数、局部、完整 Result/tuple、返回/传播错误及 Building drop；`query.rs` 受检组合 `C_ops=A_ops+max(C06B,C06C,C_publish,C03E64)`。`arithmetic.rs` 仅编译期消费尺寸与受检和；`contract.rs` 以独立 u128 逐槽核验、覆盖实际聚合的未知及溢出。发布自身的 Q03D 来源由 Checker 直接绑定 06D0 与真实 05D Q03B；本组件不复制低层公式。

有向图结果路径保持 n/m/s/t/offset/out，同一块始终计费，不重编号、不构建树或几何。时间 O(n+m)，n 为顶点数、m 为边出现数；除唯一 CSR 与共享控制外额外 O(1)，长阶段沿既有至多 256 项检查点。平台申请/释放延迟、机器栈/ABI/spill 按规范05边界另核。

验证职责：

- `tests/support/host.rs` 为唯一完整受控宿主 `graph_round_trip`，无 Vec、断言、日志、回调或生产变异；W=0，真实两列 B、完整 D/Q，`E=A_host+C_ops`，全部受检。Source 在 worker 后显式结束，失败先完成 owner 释放再 seal，成功收口后只 snapshot、组装 Outcome、无失败返回。
- `tests/support/cost.rs` 只在 const 实取完整宿主帧，`common.rs` 只观察入口取消。
- `tests/lifecycle_contract.rs` 是宿主外边界驱动，核错 Source/控制预算的同一 Frozen 恢复、最后取消、Pending 拒绝后同 P 重试、输入/Source 结束后 P 仍可发布以及 ledger 结束后 G 仍可读；不把驱动自身当新增资源准入证据。
- `tests/round_trip_contract.rs` 以手列空图、孤立点和自环/平行边/空行样例，以及 n257/m514 闭式 oracle 核真实完整 worker；入口取消与 Source 失败发生在拥有申请之前。
- `tests/resource_contract.rs` 独立 u128 核完整宿主帧，核精确预算、控制缺1、payload缺1的真实终态；真实 n1/m0 Source 搭配请求 n0/n2 分别走 Producer 容量错误和 freeze IIV，确认原错、Building 回收、U=E/P=0、seal 与 D24/40 高水位。

运行 `scripts/rbf-06d/run-green.ps1`，首次登记新成员时加 `-UpdateLock`；仅必要 Debug/Release 和一次编译组，产物 `out/cargo/rbf-06d`，原始证据 `out/validation/rbf-06d`。编译组同依赖正例确认两处寿命解除，P/G 外构造由私有字段拒绝，P 不可逃出 ledger。首次结果保留，已通过组不无理由重跑。历史 RED 不重复执行。

当前仅为底层图组合候选，测试通过不等于独立审查通过、Foundation Freeze 或全库正确；最终 SDK 访问边界未由 pub/publish=false 自动提供。

## RBF07E 调用内已检源树

`src/tree/build.rs` 提供 `build_checked_source_tree`，先观察传入取消，再由真实Source规模规划；`plan.rs` 只委托07A布局及父/源位图字节；`produce.rs` 申请同一ledger的完整u64容量，经07B构造、结束Loan并freeze；`check.rs` 在scratch申请前再次观察同token，随后由07C执行完整检查并返回同一Checked。失败完整拆解归还owner并实际释放，清理不覆盖原错。没有新签发点、复制算法、依赖、unsafe或额外K界；原Source、输入及ledger继续被返回值借用，不是独立共享树。

正常freeze失败由实际同n链排除：plan只委托SourceTreeLayout，07B成功后完整初始化正好element_count，结束Loan后无写入或长度变化，freeze仍传相同布局的element_count。仍保留完整(error,Building)失败解包和回收，不注入错误expected冒充正常分支。

`tree/cost/frames.rs` 独立计build/plan/produce/check/observe/to_u64/add64/query/combine/drop Building的完整10H，包含全部失败tuple、Result、匹配槽、拥有值及普通帧传播Error；const尺寸和乘加不饱和，0×None及非主导未知也拒绝。`C07E=A07E+max(C07B,C07C,C03E64)`：Producer及Source/layout来自C07B，位图/u8 layout和两种实际owner/freeze/释放来自C07C对应支持，Loan取得及ledger new/seal/snapshot来自C03E64，标量错误/转换/算术来自真实scalar子链。并存owner及其控制槽均由新父与真实容量覆盖，不把较大总数当未具名支持。

`tree/contract/` 是私有cfg(test)完整消费：host负责outer/run/拥有式consume/final finish，scan连续读取全部节点并每段至多256节点观察同token，readback经Source位置精确读取原键并受检核对原输入，cost计另10H。绑定核验只用packed_for，不读裸列；07C已证叶双射与本次连续扫描推出全部源出现被消费，不增加DFS、前沿或覆盖位图。owner实际释放后才seal，成功在seal后作最后取消观察，已有业务错误保持；随后只有不可失败快照及组装。宿主内无断言、Vec、日志、回调或运行期费用项表。

完整宿主 `E=Ahost+max(C07E,C07D)`，B为全部借用键字节，D64/D8为完整实际Layout容量，`L=B+E+D64+D8`、`R=L-shortfall`全部受检。driver及各测试文件的Vec、手列候选、断言/u128和日志位于宿主之外。人工不平衡合法树及坏候选仅用于真Checker/私有失败接缝，不冒称正常Producer产出坏树。

首次两配置各15项通过，生产10H为 `[440,313,680,728,57,120,128,168,153,56]`，A07E=2843、C07E=9346；宿主10H为 `[849,240,176,298,308,169,80,88,440,24]`，Ahost=2672、E=12018。n2精确峰值12083；缺1真实拒第二块，缺D8+1真实拒首块，回收后U=E/P=0再seal。必要范围还包含n0/1/129与等键、独立不平衡树、同state各边界取消、首次入口取消优先、真Producer及Checker失败清理、错Source拥有式消费和最终成功取消/已有预算错误保留。

本机固定整体query的Err不可达：实际K仅出现在Phantom/借用布局，不存放K值；尺寸及十帧受检和为2843，旧查询实际分别3356/6503/703，最终2843+6503=9346可表示。查询仍逐个执行并传播失败，独立参数的实际combine验证最终加法溢出；const测试在真实父表各位置注入None，另核非主导/0×None/乘加边界，不将这些接缝冒充固定整体query的动态失败覆盖。

运行 `scripts/rbf-07e/run-green.ps1`；只跑当前cost/hostcost/behavior/resource/lifecycle及一次新组合metadata，首次日志位于 `out/validation/rbf-07e/green-20261031-a/initial`，构建位于 `out/cargo/rbf-07e/green`。同依赖非静态/不可复制K正例通过，Source逃逸、ledger逃逸及活节点drop分别由E0515/E0515/E0505拒绝；旧权限矩阵不重复。本次候选待原定义实际映射与全新完整CP4，不扩展为机器栈、Foundation Freeze或首轮整体通过。

RBF09C：`src/u64_columns_contract/`仅cfg(test)登记，host串起最终Source、两真map、六Loan构造/四新view/独立保持；九真实BudgetedBuffer由五Layout规划，十二实际输入片及独立CancellationState计B。host_cost计十三完整父与两型Loan.slice、两Q03B，行为/资源/生命周期及独立u128参考消费真实宿主。所有借用结束后逆序释放、seal，只有成功业务最后检查取消。

## RBF09D 私有完整来源资源宿主

`src/origins_contract`仅cfg(test)登记，不增加公开Ops包装。host接十个互不重叠实际完整u64输入片及独立CancellationState，计B；R实际本体计控制H，不虚构原始载荷。qV/qE/bitmap/VO/VT/EO/ET为七真实owner及七Layout，动态D逐份实际allocation_bytes受检相加；空图两个offset仍各1。

host_cost登记outer/borrowed/column/plan/query/run/maps/origins/finish/drop64/drop8/observe十二完整父，E全加新父再取完整旧串行峰值；支持表整体成功后投影，显式计Loan64.slice、两个Q03B及Qtoken。with_maps复用同位图重新prepare/reset；with_origins四Loan构造、四初始化片、最终new Source/R新view及独立Checker同时真实存活。全部借用结束后逆序实际释放，Runtime随后退账；finish先seal，原业务错保持，仅成功末取消。源码控制报价不代机器栈或拥有发布。

## RBF09E 私有资源宿主

仅cfg(test)的`reference_columns_contract`：八u64片/一u8片完整实际分离范围及独立state计B，四Layout、六真实owner计D=2dv+2de+db+dp，十三完整宿主父加完整旧支持峰值计E。先旧Source/Schema，后申请qV/qE/位图/presence/Vtargets/Etargets；双map同活且位图两次完整reset。完整生产后共同建新视图并独立核查；借用结束逆序释放，实际存储归还后退账，再seal，成功末取消。该宿主没有公开Ops入口或拥有发布能力。

## RBF09F 两轮端点构造私有宿主

`endpoint_columns_contract` 仅 cfg(test) 登记。`host.rs` 四个实际非重叠完整 u64 输入片及独立 CancellationState 本体计 B；三真实 Layout 对应 qV/qE/位图/sources/targets 五 owner，D=dv+3de+db，全部容量持续计费。先完整旧 Source，后逐个申请；generate 在临时双域完整检查两排列并调用真实 Producer，返回时临时域/map/q Loan 全结束。完整两列才建最终 Source，final_check 使用同 p 与同 q/位图 owner 在最终真域重新初始化/重建两 map，再由09B按旧边序独立核交换律。不通过长度或逆表数值相同重绑身份，不返回自引用拥有对象。

`host_cost.rs` 计 outer/borrowed/column/plan/query/run/construct/generate/final_check/finish/drop64/drop8/observe 十三完整父，完整来源后投影 K，E=Ahost+max(C,C9,PV,PE,E64,E8,J64,J8,K)。五长期 owner 与两轮串行局部都进入父和，旧 C05B/E03B/J 只支配实际子链，不继承旧宿主准入。全部借用结束后逆序真实释放，再 seal；seal 失败外 Err，已有业务错保持，成功仅在 seal 后最后取消。独立 u128 逐 H/Q/B/D/E、实际预算拒绝与清理、两轮脏工作区和最终绑定在私有驱动验证，不作为机器栈或完整图发布证明。

## RBF07F 独立源树准备组合

`tree/owned` 的 `prepare_owned_source_tree_result` 最先观察取消，然后规划并生成旧临时树、复制最终完整块、真正释放临时 owner、freeze、申请独立 marks、联合检查、回收 marks并准备共享控制。返回 Prepared 仅借 ledger，最终一次 finish 由调用方执行。真实释放顺序给出 `D_final+max(D_temp,D_marks,D_control)`，空结果仍保留头。

`owned_source_tree_operation_control_cost` 消费五条实际旧/新支持查询和全部新父，独立 u128 参考逐父核对。具名发布宿主与读取宿主各自建立完整 B/D/E，不在 ClosedWithResult 后进行可失败消费；必要验证入口为 `scripts/rbf-07f/run-green.ps1`。当前验收状态以 RBF07F 任务包为准，不等于 Rust 首轮整体或机器栈完成。
# RBF09G 完整图独立拥有准备

`prepare_directed_renumbered_graph_result` 是 `src/renumbered_graph/` 唯一生产组合入口。临时域、暂存 Source、最终 Frozen Source 共六次真实排列检查；旧 Producer 依序生成完整端点、CSR、标量、来源及引用，阶段输出全成功才复制。十二 owner 的三个阶段串行，端点和五 scratch 均在共享 control 取得前真实释放；最终同块 Checker 成功后，只用同一 Request prepare，finish 留给外层最后执行。

`directed_renumbered_graph_operation_control_cost()` 计本组合全部实际父和完整串行子链。新有限合同位于 `tests/owned_renumbered_graph_contract.rs` 和 `tests/support/owned_renumbered_graph/`：普通十父宿主按完整实际 B、分阶段 D 与 E 执行；最终块变异/恢复另用完整阶段 E，不套普通宿主报价。worker 返回先清理 owner，再统一 seal；成功 finish 后仅快照和 Outcome。独立 u128 类型表与旧来源递归审计四生产查询和两宿主费用。

验证入口为 `scripts/rbf-09g/run-green.ps1`，只运行新直接相关单元/集成的 Debug、Release 与一个配置的 metadata；已成立 RED 保留。该组件不实现 Shared Diagnostics 或最终业务入口，不代表 Foundation Freeze 或机器栈验收。

## 树账前静态支持

树 owned::cost 内的 preflight_control_cost::<K>() 为 owned 后代提供私有 O 包络，覆盖旧 checked 辅助、旧/owned 查询及布局和位图规划；来自 G/P/C、Runtime R64 和完整 bitmap，全部 H 复用原所属描述，不公开再导出。

K 仅需 Sized；返回 Option<u64> 必须在 const/inline const 中消费。任何必需未知或受检溢出均返回 None，非主导项也不省略，0×None 不变成零。运行期业务 parent/support 的成功不是查询执行支持的前件，错误返回也受覆盖。固定 DAG 为 O(1) 时间与空间，不申请存储、不观察取消、不报告诊断、无生命周期或并发共享。

包络不是最小峰值、机器栈、最终 E0 或存储/认证/发布资格；消费者运行期保留的完整对象仍计入自己的 H。

## 最终独立源树创建候选

`create_owned_source_tree<K>` 与 `create_owned_source_tree_with_cancellation<K>` 接受普通键切片/可选State，内部形成真实B并集、E/D/R/L及唯一账目。完整u64域、重复occurrence及合法空输入保持；K无Copy/Clone/'static额外约束，成功结果不借输入、Source、State或账目。当前接入Diagnostics正常依赖，因此支持目标为Windows x64 MSVC动态UCRT；机器栈仍待具名验收。

`borrowed_bytes` 现有树两槽及图十八槽消费者，共十九父/五const：安全地址闭区间、排序前全部验证、固定槽并集。`range.rs` 负责u64/u8及可选State范围，`union.rs` 复用相同验证/排序/合计，`arithmetic.rs` 负责受检标量，cost子树负责同源H/Q；地址并集只计存储，不提供Source/Domain/Request身份。

`tree/owned/failure.rs` 仅传可靠有限事实；原prepare/produce/check保留唯一生产链并完整消费恢复owner。`terminal` 分别承担输入/规划、发布、真实seal后快照与一次报告；成功发布直接返回。cost子树的31父/16来源与完整E分开，真实首句inline const约束账前执行；测试局部Cell/阶段及寿命读取各有独立费用，不把创建E用于后续读取。

本候选实施/验证记录位于最终入口主包；必要GREEN已实际通过，首次完整审查要求补强观察首条记录断言并澄清模块说明。

## 完整图重编号账前静态投影

`renumbered_graph/cost/preflight.rs` 按十五条真实运行期查询边形成 O，完整 Schema/bitmap 均先成功再取 QB64/QB8；仅以 `pub(in crate::renumbered_graph)` 数值重导出，不从 crate 根公开。

上述支持只返回必须在 const/inline const 消费的受控源码控制对象字节包络；未知/受检溢出拒绝，原业务查询、完整来源门槛、布局及签发权限保持。消费者运行期父、输入借用、机器栈和平台内部成本另计。相关有限独立参考与权限证据由 scripts/rbf-graph-preflight 入口执行，不等同最终图 E0 或业务验收。

## 完整图重编号最终终止入口候选

`renumber_directed_graph` 接受n/r、十七完整片及可选取消State，共二十参数。入口先取消，再真实借入并集、完整D/E/R/L及唯一账目；内部Source/R、八视图和Request保持真实身份，结果独立于全部输入和State。

七个私有组合父在失败时只记录首条可靠有限事实，原Error保持唯一权威；公开prepare签名不变。完整恢复owner归还后才seal、snapshot和一次真实报告，清理错优先但事实保留原错。正常取消静默，成功finish后直接返回。25父/24静态来源同源提供E0与完整E，测试观察/阶段另计；H/Q不等同机器栈。

必要有限验证由`scripts/rbf-graph-terminal/run-green.ps1`按Entry/Order/Observed/Cost/Borrowed及Debug metadata准确过滤。当前为实施候选，实际结果和独立审查以最终入口主包为准，不提前声明首轮完成。
