# cosmos-numeric

## 借用二次标量与跨域精确比较

`QuadraticRef::center()/radicand()/sign()` 只读借出已受检的规范分量和分支，
供几何端点共享域及载体关联检查；不提供任意资格拼装或新的数值所有者。

`QuadraticRef::rational` 借用已有规范 `RationalRef`；`QuadraticRef::irrational` 表示
`a±√b`，仅在检查 `b>0` 且非有理平方后成功。其字段私有，`QuadraticBranch` 仅含正、负
两种分支；零、负和平方根内数沿库内前件错误拒绝。平方分类使用已有
`rational_square_capacity`、`classify_rational_square` 三槽合同，返回标量仅借输入分量，
分类存储可立即释放。该计算形式服务库内消费者，不新增持久 owner 或公开几何身份。

`compare_quadratic` 返回 `Result<core::cmp::Ordering>`，覆盖有理混合、正负根、相等和不同
二次域。实现按规范 01 §4.17 定理 J，先判符号，仅同号时平方；负共同符号在最后反序。
有理中间量严格按 `p=a−c`、`v=(p²+b)−d`、`w=2pε`、`w²b` 求值；`2p` 由乘常数 2
取得，常数本身仍沿完整有理规范化形成。`sign_single_radical` 以 Ordering 表示相对零的
符号，允许辅助根内数为平方或零，负根内数返回前件错误；两项异号时才计算 `p²−r`。
两个入口均不物化跨域无理差，也不开放跨域四则、浮点回退或依数值间距反复细化。

`RadicalRef` 是只供 `compare_radical` 使用的比较操作数。其正根内数也允许有理平方，
并可从既有 `QuadraticRef` 借用取得。两比较入口共享定理 J 的符号算法和工作区合同，
识别平方根式与有理值的准确相等。构造 `QuadraticRef` 仍执行其非平方资格检查。

`quadratic_comparison_capacity(L)` 规划九个有理槽各两个 `M=17L+15` 位幅值区及八个
`W=2M+3` 位自然数工作槽，`L≥1` 覆盖初始全部有理分量。通过 `comparison_capacity()`、
`workspace_capacity()` 读取每片数学许可与完整初始化字数；`amplitude_layout()` 返回
`18·ceil(M/32)+8·ceil(W/32)` 个 u32 的受检合计布局。位数、字数及字节布局换算均受检。
例如 L=3 时 M=66、W=135，幅值区共 94 个 u32；输入、容量/槽描述、分支与调用控制、
对齐及其他同时存活存储仍由调用方计入完整受控工作集，布局不是预算准入或实际申请保证。

`QuadraticWorkspace` 借用 `[RationalSlot; 9]` 和 `RationalWorkspace` 八槽。C0～C6 顺序存
`p`、`p²`、`p²+b`、`v`、`2p`、`w²`、`w²b`，C7/C8 为单根式平方与差；C7 也在最后
符号核前暂存规范常数 2。全部 26 片须预先初始化、相互独占且与活输入分离。入口先取消，
再核全部输入数学位前件和 26 片完整长度；每步四则另核实际操作数需要的数学位许可。
失败不返回符号或排序，也不能据此淘汰候选或合并相等点；写前拒绝保持全部片，运行失败
可能改写私有槽，结束失败路径后才开始新调用。结果不借工作区，成功后可立即复用。

实现职责分别位于 `quadratic.rs`（受检输入）、`quadratic_capacity.rs`（位/布局）、
`quadratic_workspace.rs`（借用槽/预检）、`single_radical.rs`（符号核）、
`quadratic_compare.rs`（定理 J）。算术次数有常数界，当前后端保守时间 O(L³)、工作 O(L) 位；
无分配、unsafe、第三方依赖或共享可写状态，同一工作区只供一个调用独占。
`tests/quadratic_comparison.rs` 使用有理隔离区间和整数恒等式核验混合全序、跨 128 位的
异域近邻、负共同符号、准确相等、平方退化、取消、容量拒绝与复用。几何候选点构造、区间
筛选及整调用资源准入留给直接消费者。

## 借用式规范有理四则与准确根值

`add_rational`、`sub_rational`、`mul_rational`、`div_rational` 接受既有 `RationalRef`，
在调用方预备的两个独占输出片及 `RationalWorkspace` 八槽上执行，成功仅借输出返回规范值。
输入只读且可别名，同一输入传给乘法可计算平方；整数幅值沿既有多字原语计算，不限于 `i128`。
`sqrt_rational` 返回 `Result<Option<RationalRef>>`：完全平方返回准确非负根，零为 `0/1`，
负数或任一整数根余量非零正常返回 `None`。它不丢弃需要交付的根值，也不修改既有分类入口。

`rational_arithmetic_capacity` 为四则共用布局规划两个 `f+g+1` 位输出和八个 `f+g+2` 位工作槽；
`f/g` 分别为左右规范有理数的最大分量位数。`rational_sqrt_capacity` 取输入最大分量位长 `K`，
规划两个 `m=ceil(K/2)` 位输出和八个 `m+2` 位工作槽。两者返回 `RationalOperationCapacity`，
通过 `result_capacity()`、`workspace_capacity()` 读取每片完整初始化字数与布局。
所有位数及布局换算受检；布局可表示不代表整调用预算准入。调用方须计量输入、十片存储及实际
控制/对齐成本并完成准备，随后入口只借用，不申请、扩容、建立 owner 或开启后台工作。

各入口先观察取消，再在首次写入前核数学许可和十片完整初始化长度；容量不足沿既有库内前件
错误 `InternalInvariantViolation` 返回，底层其他错误保持。除数非零是几何公式的内部前件，除零
同样返回该错误，已请求的取消优先。`Err` 不交付半成品；运行中输出/工作槽可变，须结束失败路径
后才开始新调用。成功结果不借输入、容量或工作区；工作区可立即复用。R0/R1 为交叉积或两个根，
R2/R3 为原始分子/分母或复用的根余量/阈值，R4～R7 复用既有 gcd 及约分工作链。

实现职责：`rational_operation_capacity.rs` 管位界，`rational_operation_workspace.rs` 管借用存储
合同和共同预检，`rational_arithmetic.rs` 编排四则，`rational_sum.rs` 裁决交叉积符号，
`rational_sqrt.rs` 保留两次整数根并规范化。消费者为库内后续线段/圆弧求交，不承担几何筛选或
整调用提交。直接公共入口验证在 `tests/rational_operations.rs`，覆盖独立小整数、跨 128 位、
准确根值、取消/除零、容量拒绝与工作区复用；本包不新增平台验证器或机器栈声明。

## 有理拥有账前静态执行支持

`rational/owning/cost/preflight.rs` 提供仅在 `rational::owning` 子树可见的 const 出口 `rational_owning_creation_preflight_control_cost`，供后继最终创建入口在 const/inline const 中取得布局形成与 owning 业务费用查询执行链的完整静态支持。`cost.rs` 只私有登记和受控转导，不由 owning、rational 或 crate 根公开。

三父直接复用旧 frames，三个完整门槛保持旧 all_held、static_support 与完整 Loan 尺寸；七条直接来源包含真实 QM→QR、03F 与原查询共用 compute 的 Runtime 静态支持及 Base 原出口。门槛的已知数值不重复计费，任何未知或中间父子和溢出严格拒绝。旧业务查询、报价、所有权与权限保持。

`preflight/contract/reference.rs` 按真实完整类型独立展开三父及 u128 组合；`projection.rs` 验证真实来源、十三未知位置、门槛与边界；`required_gate.rs` 将原 RED 夹具接到真实私有 project。入口为 `scripts/rbf-numeric-owning-preflight/run-contract.ps1`，只运行新窄组及旧 owning 完整费用直接参考。

## RBF08H 非负gcd候选

公开 `natural_gcd_capacity`、`gcd_natural` 和仅供 const 消费的 `natural_gcd_control_cost`。
K 为两规范输入的最大位长，零的位长计为 1。G 许可 K 位，X/Y/R 共同许可 K+1 位，
分别提供完整初始化容量。输入依原次序参与 Euclid 迭代。Y 非零且任一操作数超过
四个 32 位字时，沿 08G 的仅求余路径处理，完整成功并结束短借用后再轮转三个引用。
双方至多四字时，各装入一次 `u128`，两值均适合 `u64` 后以 `u64` 完成余下轮次。
每轮及短尾写回前观察取消。短尾只读有效前缀，只把结果写回 X 槽的准确前缀。
Y 为零时以 X 结束，故 gcd(0,0)=0。最终复制到独立 G 并经唯一工厂检查，成功只借 G。
失败终止调用，私有工作槽不提供恢复入口。

| 文件 | 职责及消费者 |
|---|---|
| `gcd_capacity.rs` | 唯一K/K+1位界、双容量规划、四片写前许可及完整长度检查 |
| `gcd_copy.rs`、`gcd_prefix.rs` | 初/终复制每≤256字观察取消、准确used前缀规范及位许可完成 |
| `gcd_remainder.rs`、`gcd_work.rs`、`gcd.rs` | 宽操作数仅求余、三角色轮转、独立 G 公开组合 |
| `gcd_short.rs` | 固定位宽精确迭代及规范前缀写回 |
| `cost/gcd.rs`、`gcd_query.rs`、`gcd_contract/` | 十二个计费父路径、十五来源、独立 u128 参考及严格未知 |
| `contract/gcd/{behavior,steps,short}.rs` | 精确字面结果、位许可、256/257 字复制、轮转、短尾与取消 |
| `contract/gcd/resource/{host,run,scratch,split,cost,reference}.rs` | 双owner两Loan、完整初始化后三分、scratch实际释放后G仍可读及独立普通费用 |
| `contract/gcd/resource/{phase_cost,phase_reference,phases}.rs`、`phases/` | 六阶段完整外层、实际取消段、跨段父槽和独立费用 |

普通三输入实际范围与独立state计B，两份完整布局计D；所有used、轮转及借用结束均不退D。十二宿主来源整体成功后才投影Loan字段。M2由旧 `two_buffer_control_cost` 加一份完整Loan尺寸，E=C+max(M2,Krt)，没有扩写Runtime的原前件。`run_scratch`真正归还存储后，外层核Open/P0/U=E+D_G并继续读取G；最后G归还退账，再沿既有唯一finish执行seal优先、原业务错保持、仅成功末取消。

首次必要GREEN在Debug/Release各命中cost/behavior/steps/resource为3/3/3/4项，全部通过且无编译警告。Debug真实依赖build0、metadata正例0；三个负fixture四处目标分别为活G/两scratch/G与scratch的E0499，以及输入输出重叠E0502，均为准确primary span、退出1。没有失败、修复或重跑；首次RED未重跑。

当前 Windows x64/MSVC 的 GCD 固定控制报价为 3,901 B。RBF08H 初验时九父 Q
按 bits/plan/check/copy_step/copy/prefix/remainder/work/public 为
`[193,1097,479,550,703,724,2640,3105,3761]`，总 3,761 B。当时普通路径
std_split/split/scratch/run/H_round/C 为 `[56,1196,4370,4942,1169,6111]`，
六阶段 Q/H_round/C 为 `[708,917,4716,5147,4956,4995,1065,6212]`。
M 为 872，额外 Loan 为 24，M2/Runtime2 为 896，Krt 为 703，故普通 E 为 7,007，
阶段 E 为 7,108。长普通例 B 为 2,057，D 为 4,112，峰值及限额为 13,176。
长 G 初始化取消只取得 D_G 1,028，实际峰值为 9,165，限额为 12,249。
该次所有正常及取消出口均为 Sealed，U 为相应 E，P 为 0。

保守时间 O(K³)，工作区 O(K) 位。固定控制报价的范围为源码对象。
RBF08H 主包
08H 脚本说明

## RBF08F 精确乘法候选

公开 `natural_mul_capacity`、`mul_natural` 和仅供 const 消费的 `natural_multiplication_control_cost`。两输入可共享，输出与活输入排他；结果只借输出。任一空零需1位，非零以受检 U+V 保守许可，数学许可和完整初始化容量分别写前核验。非零实际工作前缀只含 n+m−1 或 n+m 字，许可余尾保持，完整 owner 的 D 持有到实际存储归还。

`mul_clear` 每段真实清零至多256字，不能用 Loan 初始化代替数学清零。`mul_step` 逐 cell 宽化乘加，β=2^32 时 `ab+d+carry≤β²−1`；cell 及独立行尾各计1工作单位，每段至多256，缺末槽仅最后行 carry0 合法。`mul_finish` 最多裁一最高候选零，唯一严格工厂最后观察取消，不逆扫描。Err 不交数学值，调用方结束失败路径；生产无申请、扩容、unsafe 或公开续跑权限。非零时间 O(nm+n+m)、额外空间 O(1)。

| 文件 | 职责及消费者 |
|---|---|
| `mul_capacity.rs` | 唯一位界、容量工厂、完整写前预检三个父 |
| `mul_clear.rs`、`mul_step.rs`、`mul_finish.rs`、`mul.rs` | dirty 清零、二维乘加/独立行尾、唯一规范完成、完整编排 |
| `cost/multiplication.rs`、`multiplication_query.rs` | 七父完整 H/Q；复用旧14叶、write/RangeTo，不复制标准链 |
| `cost/multiplication_contract/` | 按参数/局部/完整返回独立 u128 重建及严格未知传播 |
| `contract/multiplication/{behavior,steps}.rs` | 独立精确积、位许可、dirty/尾保持、真实256边界及退化 |
| `contract/multiplication/resource/{host,run,cost,reference}.rs` | 三真实片及 state、单 owner、完整普通准备及独立费用 |
| `contract/multiplication/resource/{phase_cost,phase_reference,phases}.rs`、`phases/` | 四阶段全部跨调用槽、完整外层、初始化/清零/行内/待行尾/工厂取消 |

普通 H_round3 包含 shortfall 及十八个局部 u64；阶段 H_round2 删 expected_count/pair_count。完整 Result/Option/引用/返回及互斥 Error 按已批三稿逐项列出，不按优化或 ABI 省略。Loan 七字段整体形成成功后才投影 fill/mut_slice/len；E=C+max(M,K)，查询自身另计。全部借用结束、owner 实际归还后退账，再直接沿既有 finish 的 seal 优先、业务错误保持、仅业务成功最后取消。阶段请求位于真实调用段之间，不冒单次生产栈内调度证据。

依据见 RBF08F 任务包 及其三附件。源码对象费用不是机器栈、ABI/spill 或全进程平台成本证明。本候选仍待主线实际映射和新独立 CP4。

本机必要 GREEN 四组在 Debug/Release 各3/3/3/6项通过；Debug 依赖 build0、metadata 正例0、借用负例 E0499/1 与 E0502/1。七父 Q 按 bits/plan/preflight/clear/step/finish/mul 为243/953/507/506/887/807/1375，总1375；普通 Q_run/H_round/C_static 为1800/969/2769，四阶段 Q_fill/Q_clear/Q_step/Q_finish/H_round2/C_static 为1113/1865/1994/2047/865/2912。实际 M=872、K=703、Runtime=872，故普通 E=3641、阶段 E=3784；均为当前真实类型布局观测，不冻结 ABI。

首次 `initial` 只在版本门禁失败：.NET 异步拷贝返回的 VoidTaskResult 混入 PowerShell 返回流；原 rustc/Cargo 查询均0且版本正确，没有执行任何构建或测试。助手仅加 `$null` 抑制该返回值后，全部首次实际验证保存在 `out/validation/rbf-08f/green-20261101-a/initial/attempt-helper-output-fix`，原始失败保留。验证后仅删除两个阶段文件中未用 import，执行语义、H/Q 和测试保持，无重复矩阵。

交还前另加强资源快照判别：业务已结束后，驱动将每个实际 `exit(E)` 直接对到独立普通/阶段 u128 参考及已批 Runtime 叶，避免外层误用两种静态费用却漏检。仅 resource 两配置各6项窄复验通过，保存在 `initial/attempt-resource-e-independent`；生产/H/Q 未变，未重其他组、metadata 或 RED。

## RBF08E 精确左移候选

`natural_shl_capacity`和`shl_natural`共用`required_shl_bits`：空零任意shift均需1位且O(1)，非零以受检`bit_len+shift`规划。写前分别核数学许可和完整初始化容量；shift0仍复制，低q零前缀由本次实际写0，输出尾部不作数学值或提前退D。

`shl_step`从低到高以u64多位carry递推，每段至多256个主体字，零前缀同样占配额。`shift=32q+r`且r<32，`sum≤2^32·2^r−1≤2^63−1`，低字缩窄和新carry准确；`finish_shl`独立接收可达`0x7fffffff`的carry，补至多一字后交唯一严格工厂观察取消。无反向扫描、申请、扩容、unsafe或新Token。返回只借输出，Err不交数学值；受控宿主结束owner且不规范/消费半成品。

| 文件 | 职责、消费者与依赖 |
|---|---|
| `shl_capacity.rs`、`shl.rs`、`shl_step.rs`、`shl_finish.rs` | 唯一位界/预检、完整编排、有界左移和独立规范完成；只复用base/已有numeric原语 |
| `cost/left_shift.rs`、`left_shift_query.rs`、`left_shift_contract/` | 六父完整源码对象槽、旧写入/RangeTo及u64到usize来源绑定、独立u128与严格未知传播 |
| `contract/left_shift/behavior.rs`、`steps.rs` | 手列准确结果、位许可/dirty输出/零退化、真实256字步骤和取消 |
| `contract/left_shift/resource/{host,run,cost,reference}.rs` | 两真实片及state的完整普通准备、单输出owner和独立普通费用 |
| `contract/left_shift/resource/{phase_cost,phase_reference}.rs` | 三阶段参数/跨调用槽及独立E_phase，不用生产子槽抵扣调用方保留槽 |
| `contract/left_shift/resource/phases/{fill,step,finish,outer}.rs` | 真实初始化/主体/完成取消和完整外层；登记父仅在`phases.rs` |

六父实际槽与完整定义对应：bits保留limbs/n/empty/bits/checked/required；plan保留requested/required/planned/capacity；preflight分别核bits_short/slots_short；step保留十二usize、三u32、七u64、十五bool和完整读写/进度引用；finish保留多位carry界、末写、规范前缀和准确位核；shl仅非零分解/转换shift，并共用next/carry/used/完成槽。完整Result/Option/引用/返回及互斥Error均由cost文件逐项列出，不按等宽、优化或ABI省略。

普通外层十六u64为value_count/expected_count/element_bytes/state_bytes/total_count/array_bytes/borrowed/payload/static_control/e03b/entry/runtime_bound/control/fixed/limit/reserved；另有shift和shortfall参数。普通和阶段均保留完整H_round准备槽，两片/state互不重叠，B只计实际范围。三阶段实际P/H独立报价，初始化两fill/两read和before/after均256，主体复用同套进度引用和stepped，完成仅加finish_output/completed且意外Ok(_)不绑定N。最后取消两场景作用域独立，不跨下一业务保留Out/快照/state。真实BudgetedBuffer归还存储后才退账，再沿旧finish的seal优先/业务Err保持/仅成功最后取消。

首次本机必要GREEN四组在Debug/Release各3/4/3/7项通过，一次metadata依赖build0/正例0、权限反例分别E0499/1及E0502/1。六父Q按bits/plan/preflight/step/finish/shl为209/953/355/672/824/1257，总1257；普通run/decide/finish/static为1682/197/461/2555，三阶段fill/step/finish及阶段static为1113/1826/1874/2747。真实Runtime包络872，故普通E3427、阶段E_phase3619独立核算。上述为当前真实类型布局观测，不冻结ABI。

小例B13/D8、零B1/D4、257零前缀B1037/D1032、257源字B2061/D1032，普通峰值L依次3448/3432/5496/6520；阶段后两例峰值5688/6712。所有正常/取消业务结束后均Sealed/U=相应E/P0，短前缀不提前退D；缺1或D时预算拒绝H=B+E，D+1的new失败及超L受检减法失败不伪造快照。没有准备、编译或用例修复及重跑。

必要入口见08E脚本说明，首次原始证据位于`out/validation/rbf-08e/green-20261101-a/initial`。当前候选尚待主线实际映射及全新独立CP4；源码对象费用不代机器栈或首轮后继验收。

RBF08B/08C/08D 的共享精确数值 TCB：严格规范的自然数只读借用、准确位长、可取消三向比较、受检位容量及借用初始化输出的精确加减法。生产依赖仅为 `cosmos-foundation` 与 `cosmos-memory`；`cosmos-runtime` 只供 `cfg(test)` 的真实资源消费者使用。在 RBF08B/08C/08D 的历史时点尚无拥有大整数、商余/gcd/sqrtrem、有理或平方消费者，当时首轮数值线尚未整体完成。

`NaturalRef` 使用低字在前的 u32 切片，解释为 Σa[i]·2^(32i)。空片唯一零，bit(0)=1；非零最高字必须非零。工厂只验证表示，不证明上游算术完成；取消先于空片/高零检查。构造 O(1)，比较最坏 O(n)/额外 O(1)，每步入口观察取消且最多读取 256 对，末步无尾轮询。输入允许共享只读别名，返回不借 token。

`NaturalCapacity` 用 `checked_ceil_div(B,32)` 后调用唯一 `BufferLayout<u32>` 工厂。B=0 为 IIV；规划成功不保证可申请，取整尾部不扩大数学位上限。NaturalRef/NaturalCapacity 不提供 Default、Clone/Copy 或 Ord/PartialOrd。

| 文件 | 唯一职责及消费者 |
|---|---|
| `natural.rs`、`capacity.rs` | 规范表示形成与只读访问、位容量规划，供后继数值原语使用 |
| `common.rs` | 新数值路径的取消、安全受检读取及初始化元素写入 |
| `compare.rs`、`compare_step.rs` | 外层完整比较及降序单步不变量 |
| `cost/arithmetic.rs` | const 严格 None 与受检乘加组合 |
| `cost/standard.rs` | 当前标准 len/get/leading 的具名完整链 |
| `cost/common.rs`、`natural.rs`、`compare.rs`、`capacity.rs`、`accessors.rs`、`query.rs` | 按同名业务责任列完整父槽，绑定真实叶并严格聚合 |
| `cost/contract/` | 独立 u128 新帧参考与私有 None/MAX 接缝 |
| `contract/behavior.rs`、`steps.rs` | 手列位权行为及真实单步推进/取消 |
| `contract/resource/host.rs`、`copy.rs`、`finish.rs` | cfg(test) 完整单 owner 消费、分段复制和 seal/最终裁决 |
| `contract/resource/cost.rs`、`reference.rs` | 六个宿主父帧报价及独立 u128 参考 |
| `add_capacity.rs`、`add.rs`、`add_step.rs`、`add_finish.rs` | 唯一加法位界/预检、完整编排、有界逐字进位及规范完成 |
| `cost/addition.rs`、`addition_standard.rs`、`addition_query.rs` | 七父完整槽、新 get_mut/RangeTo 链及旧来源单一引用 |
| `cost/addition_contract/`、`contract/addition/` | 新成本独立 u128 参考、行为/步骤及真实单输出资源消费者 |
| `sub_capacity.rs`、`sub.rs`、`sub_step.rs`、`sub_finish.rs` | 左值位界/预检、写前完整比较、有界借位及末借位/规范完成 |
| `cost/subtraction.rs`、`subtraction_query.rs`、`subtraction_contract/` | 五父完整槽、旧来源复用及独立u128/未知传播验证 |
| `contract/subtraction/` | 减法行为、步骤、普通真实owner及有独立费用的阶段驱动 |

成本与算法的准确映射由主任务及三附件维护。生产 `natural_representation_control_cost` 为纯 const Option，覆盖完整构造/比较/容量及五访问器；每条链等于完整父槽加最深串行子链。互斥错误复用一个 Error 槽，循环复用槽；完整 Option/Result、具名引用和匹配值不按优化/ABI减计。任一必需 None，包括非主导 None/0×None，均使总报价未知。消费者须 const/inline const 求值；不报价运行调用报价函数的辅助帧。

新标准链实据为本机 Rust 1.99.1 的 `share/doc/rust/html/src/core/`：`slice/mod.rs.html` 原行116～118、572～576，`slice/index.rs.html` 179～189，`ptr/metadata.rs.html` 100～102，`num/uint_macros.rs.html` 153～155、`num/mod.rs.html` 1289～1294，`intrinsics/mod.rs.html` 938～962、1893、3242。len→metadata→ptr_metadata；get→usize SliceIndex::get→受检后 slice_get_unchecked；leading_zeros→ctlz。指针仅作 size_of 描述，COSMOS 没有新增裸指针执行或 unsafe；intrinsic/工具链为具名 TCB，此源码对象模型不替代机器栈、ABI/spill 或平台成本。

完整宿主借两真实独立输入和独立 CancellationState，B 计实际两片与 state 一次。完整 Loan 费用组先整体成功，再投影；E=C_static+max(M03B32,K32)，D 为真实单左块完整容量，L=B+E+D/R=L−shortfall。复制全成功且 Loan.len 正确后才构造左视图。所有正常/错误/取消出口结束视图与 Loan，BudgetedBuffer 字段顺序先实际归还 System 再退账，因此 finish 前为 Open/U=E/P0。seal 成功保持业务 Err，只对成功业务做最后取消观察；seal 失败优先返回实际 IIV/真实可能 Open 的快照。无结果 owner、forget、第二动态块或全局账目。

08C 的实现及证据如下，仍须主线实际映射及全新独立 CP4，不能用既有08B审查替代。

本次实现的具名槽映射如下，作为任务附件 H 的源码定位，不另设规则。每个完整返回及共用错误槽仍由对应 `cost` 文件列出；下面只列父函数实际参数和保留量。

| 实际路径 | 参数及具名保留量 |
|---|---|
| `common::observe` | cancel；cancelled |
| `common::read_u32` | slice/index；found/value |
| `natural_from_canonical_limbs` | limbs/cancel；observed，n/i，empty/invalid_top，top_read，top/leading/high，converted/product/sum，i64/high64/prefix/bits，assembled；空/非空 assembled 互斥共用 |
| `compare_step` | left/right/next/cancel；observed，left_len/right_len/start/count/stop/index，length_less/length_greater/small/active/value_less/value_greater/finished，left_read/right_read，a/b，返回的 Ordering/Option |
| `compare_natural` | left/right/cancel；left_limbs/right_limbs，next/cursor，stepped/progress/order |
| `NaturalCapacity::for_max_bits` | max_bits；invalid/rounded/limbs/planned/allocation/assembled |
| `NaturalCapacity::limb_capacity` | self；具名 allocation 引用和 usize 返回；其他四访问器为 self 与完整返回 |
| `copy_step` | source/loan/next/cancel；observed/appended，n/start/remaining/count/stop/index/new_next，bad_start/small/active/finished，read/value |
| `copy_left` | source/loan/cancel；next/cursor/stepped/finished |
| `run_owned` | ledger/left/right/layout/token；allocation/owner/loan，owner_ref/copy_loan/read_loan，copied/copied_len/expected_len/inconsistent/copied_limbs，left_constructed/right_constructed，left_natural/right_natural，left_ref/right_ref/comparison |
| `decide` | business/cancel；order/observed |
| `finish` | ledger/business/cancel；sealed/snapshot/final_result，以及完整 Out 返回 |
| `natural_round_trip` | left/right/state/reserve_shortfall；token/observed，nl/nr/element_size/state_size/limb_capacity，单一复用 checked/query_result，empty/too_small/runtime_larger，planned/capacity/layout，created/ledger/ledger_ref/run_result/output |

`natural_round_trip` 的18个 u64 保留量依次为 left_count、right_count、element_bytes、state_bytes、left_bytes、right_bytes、array_bytes、borrowed、max_bits、payload、static_control、e03b、entry、runtime_bound、control、fixed、limit、reserved。显式 match 成功值对应接收变量，互斥错误使用同一 Error 槽；没有新增运行解包助手。

首次本机 GREEN 中，两配置均核得完整 NaturalRef/NaturalCapacity 各24字节、其 Result 各32字节。observe/read/construct/step/compare/capacity 报价依次为92/253/515/486/632/793，五访问器为24/16/16/72/24，严格总报价793。宿主 copy_step/copy/run/decide/finish/C_static 依次为477/598/1274/197/461/2021；真实 M03B32=872、K32=703，故 E=2893。这些是当前真实类型布局的观测结果，不是固定 ABI 或额外数学位宽限制。

原始证据位于 `out/validation/rbf-08b/green-20261101-a/initial`：四组 Debug/Release 分别3/4/2/8项通过；Debug真实依赖构建及metadata正例退出0，两个权限反例分别以1准确命中E0502/E0451。无准备、编译或测试修正。257最低差异完整宿主 B=2057、D=1028、E=2893、H=R=L=5978；空左仍真实规划D=4。正常结果均Sealed/U=E/P0；shortfall1真实拒绝的H=B+E，Pending故障保留Open/IIV后由驱动显式撤销再清理。机器栈及首轮后继数值消费者仍未由本次验证关闭。

## RBF08C 精确加法候选

`natural_add_capacity` 与 `add_natural` 共用 `required_add_bits`，保守需求为 `checked(max(bitL,bitR)+1)`，没有零特例。数学 `max_bits` 与完整初始化 limb 数分别写前检查；相同取整容量不能替代数学许可。`add_natural` 不分配、扩容或读旧输出，输入可只读别名，结果仅借输出。所有 n 个 digit 完成后写最终 carry，used 确定唯一规范前缀，无反向扫描；初始化尾部继续属于 owner，不能作为值或据此退账。

入口及每256字段前取消，末规范工厂另观察取消。Err 不返回加法视图，编排立即退出 owner，不重解释半成品；成功结果不借输入、capacity 或 token。机器上界、低位和不变量、写后才推进 next/carry/used 及退化合同见各函数中文 rustdoc。

| 七父 | 实际保留量与源码位置 |
|---|---|
| `required_add_bits` | 两输入引用；left_bits/right_bits/left_larger/largest/checked/required |
| `natural_add_capacity` | 两输入引用；requested/required/planned/capacity及完整返回 |
| `check_add_output` | 两输入、output、capacity；requested/required/max_bits/bits_short/planned_limbs/actual_limbs/slots_short |
| `common::write_u32` | output/index/value；write_view/found/slot及完整返回 |
| `add_step` | 两输入、output、三个可变进度引用、cancel；observed，九usize、十bool、两完整读取Result、a/b/low、七u64、write_view/written及完整返回 |
| `finish_add` | output/n/carry/used/max_bits/cancel；has_carry/carry_limb/write_view/written/after_carry，final_view/range/found/prefix/constructed/natural/natural_ref/bits/too_wide |
| `add_natural` | 两输入、output、capacity、cancel；observed/preflight_view/checked/max_bits/left_limbs/right_limbs/next/carry/used，step_output/next_ref/carry_ref/used_ref/stepped/finished，finish_output/completed/natural |

新标准链直接核对本机 Rust 1.99.1 `share/doc/rust/html/src/core/`：slice/mod.rs 原行600～604、572～576；slice/index.rs 194～200、475～480、335～344、83～91；num/uint_macros.rs 1086～1097；num/mod.rs 1450～1456；intrinsics/mod.rs 917、955～962、2184、3231～3233。get_mut 止于 slice_get_unchecked；RangeTo 经 Range、checked_sub、长度检查及 get_offset_len_noubcheck 到 offset/aggregate_raw_ptr。沿08B唯一len来源，未新增unsafe；源码对象费用不代表机器栈/ABI/spill。

加法宿主 `add_round_trip` 真实规范化三个不重叠输入与独立 state，B 只计实际三片及 state。18个u64依次为 left_count/right_count/expected_count/element_bytes/state_bytes/pair_count/total_count/array_bytes/borrowed/payload/static_control/e03b/entry/runtime_bound/control/fixed/limit/reserved，复用checked和query_result；保留三完整工厂Result/值/引用、容量Result/值/引用、layout/引用、账目Result/值/引用、业务Result及Out/完整返回。

`run_owned` 的 allocated/owner/owner_ref/loan/target/fill_loan/filled/read_loan/filled_len/inconsistent/write_loan/output/added/sum/sum_ref/compared逐项由H_run覆盖。Loan七字段先整体Some，再投影fill/mut_slice/len。旧finish/decide及make_token/decide/finish成本直接复用，只有三个旧文件内具名模块/入口的最小祖先可见性变化，旧body/H/Q保持。所有出口先实际归还存储再退账，最后seal；seal失败优先，只有业务Ok才最终取消。

阶段驱动在 `contract/addition/resource.rs` 内使用相同 E，无新泛化设施。阶段前tuple已解构；跨调用三片/state、NaturalRef、capacity、layout、ledger属H_round；allocated/owner/owner_ref/loan/target/filled/output及相关Loan引用属H_run。两次初始化显式复用完整 `filled:Result<()>` 与 `filled_len:usize`，前后都为256；fill_loan/read_loan分别在各块结束，第二次不保留另一套len对象。分段加法的next/used占H_add两usize，carry/max_bits占两u64，left_limbs/right_limbs占两L，step_output/finish_output和三个进度借用各占原M/Uμ/Dμ；第一轮完整stepped与匹配finished占原R(bool)/bool，第二轮显式复用stepped，子借用在块尾结束。完成阶段completed占原R(N)槽，Err只转业务错误，不compare。

首次实测 H_round/H_run/H_add 分别969/425/369，Q_step=683、Q_finish=809；阶段调用受969+425+369+max(683,809)=2572支配。初始化只需969+425+Loan.fill≤2572；完整Loan来源及Q_run已严格验证。这里H_add替代驱动进度父位，未把驱动进度与add_step参数混为同一槽。实际Runtime包络另加872，E=3444。

首次 Debug/Release 新标准链报价依次32/153/185/24/65/24/32/96/226/282/322，七父Q依次177/953/323/293/683/809/1178，C_addition=1178。宿主Q_run/decide/finish/C_static=1603/197/461/2572，M03B32=872、K32=703。上述数字为真实类型布局观测，不冻结ABI。小例B17/D8/L3469，零例B1/D4/L3449，257字长进位B2065/D1032/L6541，均真实H=R=L、Sealed/U=E/P0；缺1时H=B+E、真实拒绝，new及受检减法失败不伪造快照。

首次四新组每配置3/4/3/7项通过；一次metadata依赖build0/正例0，活结果冲突准确E0499/1、输入输出重叠准确E0502/1。没有准备、编译或测试修正/重跑。原始证据位于 `out/validation/rbf-08c/green-20261101-a/initial`，本候选尚待原定义实际映射及全新独立CP4。

## RBF08D 精确非负减法候选

`natural_sub_capacity(left)`唯一使用`left.bit_len()`，包含零1，不加一。`sub_natural`依次执行入口取消、位许可/完整初始化长度预检、完整比较、分段借位和规范完成；负差为写前IIV，容量不足优先，已确认错误不被迟到取消覆盖。相等也核左值容量；33位`2^32−0`成功，`2^33−2^33`仍要求34位，33/64位相同取整槽不能互换许可。

β=`2^32`，每个低字步骤保持`A_i−B_i=O_i−borrow·β^i`。`b+borrow`完整保留在u64，可等于β；比较分支保证两个减法非负且结果小于β，写成功才推进next/borrow/used。完整比较的非负前件推出末borrow0；完成先拒绝末借位/used错误，再严格工厂最后观察取消。返回只借输出，输入可共享只读别名；Err无结果，库内消费者结束owner，不重解释半成品。

| 五父 | 实际参数及保留量 |
|---|---|
| `natural_sub_capacity` | left；required/planned/capacity及完整返回 |
| `check_sub_output` | left/output/capacity；required/max_bits、planned_limbs/actual_limbs、bits_short/slots_short |
| `sub_step` | 两输入、output、next/borrow/used可变引用、cancel；observed/written、n/right_len/start/remaining/count/stop/index/new_next、十bool、两完整读取Result、a/b/low、a64/b64/old_borrow/sub/augmented/low64/new_borrow、write_view |
| `finish_sub` | output/n/borrow/used/max_bits/cancel；bad_borrow/bad_used/too_wide、final_view/range/found/prefix、constructed/natural/natural_ref/bits |
| `sub_natural` | 两输入、output、capacity、cancel；observed/preflight_view/checked/max_bits、compared/order、left_limbs/right_limbs、next/borrow/used、step_output/next_ref/borrow_ref/used_ref、stepped/finished、finish_output/completed/natural |

五父和完整返回/共用错误槽在`cost/subtraction.rs`对应；`subtraction_query`沿既有08B表示/比较/容量链和08C写入/RangeTo来源，未复制旧公式或新增标准链。独立u128参考重新按参数/局部/返回重建五父，既有08B参考与08C参考只复用已批旧链；不读取新生产总价作为expected。所有必需None、非主导None、0×None、尺寸及乘加溢出严格传播，只供const消费，非机器栈/ABI。

`sub_round_trip`真实规范化三个不重叠输入并借独立state；普通H_round的十八u64及全部Result/值/引用与完整宿主附件逐项一致。`run_owned`保留allocated/owner/owner_ref/loan/target/fill_loan/filled/read_loan/filled_len/inconsistent/write_loan/output/subtracted/difference/difference_ref/compared，只消费减法Ok，初始化长度与D维持完整容量。既有finish及make_token/decide/finish报价仅引用；全部出口先归还存储再退账，seal优先，业务Err保持，只有业务Ok在最后观察取消。

`resource/phases.rs`的初始化/借位/完成驱动有自己的H_phase与E_phase。初始化保留两次fill/shared Loan引用、target/len_before/len_after及复用filled；借位保留完整owner/Loan及fill/read/write借用、output/复用step_output、preflight/左右片、filled/checked、max_bits/borrow、target/filled_len/next/used、复用进度引用、compared/order/stepped/finished和业务Result；完成额外保留finish_output与完整completed，不匹配命名NaturalRef。三片/state、N、capacity/layout/ledger由完整H_round保守覆盖。最终取消的两场景显式独立作用域，前一Out/快照/state不跨第二次业务，不保留额外J。准备/断言/请求/日志在被测调用段外，不是同栈内部取消注入。

首次实测五父Q依次921/202/675/758/1152，C_subtraction=1152；普通Q_run/decide/finish/C_static=1577/197/461/2546。阶段Q_fill/Q_step/Q_finish/C_phase_static=1065/1618/1666/2635；Runtime包络872，故普通E=3418、E_phase=3507分别报价。257字例B=2057/D=1028，普通H=R=L=6503，阶段H=R=L=6592；差仅256字仍保留257字D直到释放。正常与取消出口均Sealed/U=相应E/P0；shortfall1真实H=B+E，负差真实申请/初始化后回收。上述数字只是当前类型布局观测，不冻结ABI或宣称机器栈验收。

首次四组Debug/Release各3/4/3/8项通过，metadata依赖build0/正0、两个反例准确E0499/1及E0502/1。原始证据为`out/validation/rbf-08d/green-20261101-a/initial`。首次通过后自核发现最终取消驱动两场景作用域可能多保留前一快照，已明确分隔，仅resource组两配置各8项窄复验通过，保存在`initial/phase-lifetime-recheck`，没有重RED/metadata/其他组。首次准备文件写入缺目录的失败及修复另在验证目录如实记录。候选等待原定义实际映射和新完整CP4，不表示首轮整体完成。

## RBF08G 非负自然数精确商余候选

仅新增 natural_div_rem_capacity、div_rem_natural、natural_division_control_cost 三个公开入口；现有规范表示与旧算术保持各自合同。div_rem_capacity 负责唯一位界和完整写前许可；div_rem_clear/shift/compare/sub/remainder/quotient 分别负责有界清零、R原地移位、规范前缀比较、完整借位、余数位轮和降序商位；div_rem_work 共用可选商核心，div_rem_finish 只在工作完成后构造规范值，div_rem 共同交付两个输出。

非零规划Q为U位、R工作为D+1位；0/d各1位、两个work为0，0/0先拒。R原地承载2r+c，每次完整移位或减法起点一次重置used，u64完整保留b+borrow=2^32；None商模式不物化Q，q_used=0表示未物化。所有写前失败保持两输出；任何后续Err不签发单独结果或半成品续跑资格。每个长阶段至多256字/对字后再次观察取消。

cost/division.rs 逐父列全十四H，division_query 复用旧十四来源并直接取已有ceil与u64到usize两来源；strict None、0×None和受检乘加保持。独立参考重新按实际参数/局部/完整返回构造u128，不取新生产报价作为expected。源码对象模型只供const消费，不代表机器栈、ABI、spill或全进程费用。

contract/division/resource 使用一个真实BudgetedBuffer及一个Loan，全容量MAX初始化后标准split_at_mut_checked分成完整Q/R两片；不调用Memory::split_window。标准二分完整Option/tuple、十二宿主来源、完整Loan支持、普通四片/阶段两片和独立state的B、完整owner的D、普通/七阶段的E均进入报价。返回或错误前结束视图/片/Loan，owner真实归还后退账，再由既有唯一finish执行seal及只覆盖业务成功的末取消。阶段驱动不是完整核心任意指令间的回调注入。

当前候选验证入口为 scripts/rbf-08g/run-green.ps1；既有隔离RED不重跑。实际执行结果及证据见该目录README，最终仍需主线实际映射与新的独立CP4。

## RBF08I 整数平方根余量候选

公开入口为 `natural_sqrt_rem_capacity`、`sqrt_rem_natural`、`natural_square_root_control_cost`。规范非负n共同返回S/R，满足n=S²+R及0≤R<2S+1；任一失败不交单结果或续跑资格。输入只读，S/R/C互斥，返回分别只借S/R。非零N位、m=ceil(N/2)，三许可为m/m+2/m+1；最终R界m+1，零三许可1、work均0。数学许可及完整初始化容量先核，额外dirty尾不读写。

`sqrt_rem_capacity`维护唯一需求及写前检查；`sqrt_rem_threshold`从旧S构4S+1，`sqrt_rem_shift`原地扩R为4R+c；`sqrt_rem_pair`先精确比较/必要减法再更新S，`sqrt_rem_work`高到低取二位组，`sqrt_rem`在核心和两个规范工厂共同成功后交付。每分段≤256字/对，used仅每完整阶段入口清一次，u64保留宽进位及b+borrow=β。六个真实08G父继续保持原合同和权限。

`cost/square_root`列九个新父完整H，查询复用 `division_query::{Inputs,inputs,parents}` 的实际十六来源及parents[4,5,6,7,8,12]，未复制私有叶或六依赖公式。新父/六依赖/全部来源的None、完整类型尺寸和乘加严格传播；独立u128参考分别按参数、局部、完整返回重建，六依赖引用08G既有独立模型。源码对象费用仅供const消费，不代表机器栈或平台内部总成本。

`contract/square_root/resource`以完整SR同输出owner、C独立owner建立真实宿主。两块均完整初始化，输出标准受检二分；取C时仅输出Loan，双Loan业务段只含Loan/numeric，C Loan结束并真实释放退账后才snapshot核Open/P0/U=E+Dout，随后仍消费两个输出。输出最后真实归还后唯一旧finish维持seal优先、原错保持及成功末取消。十二宿主来源及两完整Loan对象均计，E为完整宿主价加原max(M,K)；不将原M冒称任意双Loan段总价。

八个真实取消父对应fill/clear/threshold/shift2/compare/sub/root_shift/finish，五seed由真实核心推进至合法中间状态，513字输入及257字工作域来自准确数学构造。验证入口为 `scripts/rbf-08i/run-green.ps1`，仅四能力组两配置和有限Debug metadata；实际结果见脚本README及原始证据，候选等待主线实际映射与新独立终审。

2026-11-01首次四组两配置各3/3/3/4项通过，metadata依赖build0/正例0及六个准确借用/owner目标均成立，驱动0。独立阶段参考删除一处未使用局部后，仅resource两配置各4项窄复验通过且无告警；未重其它组、metadata、RED或旧矩阵。C_sqrt=2572、普通/阶段C为5148/5353、M872/K703，E=6020/6225；实值及原始输出在 `out/validation/rbf-08i/green-20261101-a/{initial,attempt-1}`，不作为ABI或机器栈证明。

## RBF08J 有符号整数借用桥接候选

`IntegerSign` 仅有 Negative/Zero/Positive 并最小派生 Copy/Clone；`IntegerRef` 私有持有符号和既有 NaturalRef，无默认、复制或任意字段构造。四个业务函数为 sign、magnitude、integer_from_parts、compare_integer。工厂先观察取消，严格检查 Zero 当且仅当空幅值，不一致返回空上下文 IIV；成功只借原 limb backing，不借取消状态或工厂栈槽。magnitude 返回的共享引用受 self 限制。

比较先观察取消，完整九种符号组合按数学域排序，同正/同负只调用一次真实自然数比较，同负显式三向反序；所有错误原样传播，没有尾观察覆盖确定结果。工厂及快速符号分支 O(1)，同号非零最坏 O(n)，额外空间 O(1)，无分配或 unsafe。

`cost/integer.rs` 对应四父全部参数、局部、完整返回及互斥 Error 槽，包括工厂 magnitude_view、比较完整 signs 元组及 magnitude_order/order。`integer_query` 以六个实际来源严格组合四父及完整旧 natural_representation_control_cost，不删除非主导容量来源；只供 const/inline const 消费，不代表机器栈或 ABI。D_new=0 仍须由真实消费者计入输入 backing 和控制峰值，本桥接不另造申请释放宿主。

必要验证入口为 `scripts/rbf-08j/run-green.ps1`，仅行为与费用两组 Debug/Release，以及先正例后 E0451/E0502/E0515 的 Debug metadata。独立 u128 参考按实际四父重建，旧链复用既有独立模型；完整旧 ceil 未知继续传播。实际结果执行后记录于脚本 README，候选仍待主线实际映射核证与新的独立 CP4。

2026-11-01首次费用/行为两配置各3/4项通过，metadata依赖构建与正例0、三个准确primary目标E0451/E0502/E0515均退出1，驱动实际0，无告警、修复或重跑。四父H为9/16/180/143，Q为9/16/272/775，完整旧支持793仍支配总793；六来源未知和旧ceil未知均严格传播。证据为 `out/validation/rbf-08j/green-20261101-a/initial`，数值仅为当前类型布局观测，不冻结ABI或机器栈。

## RBF08K 有理规范化候选

`RationalRef` 私有持有规范 `IntegerRef` 分子和正 `NaturalRef` 分母。`rational_normalization_capacity` 规划 Qn/Qd/G/XYZ 四容量，`normalize_rational` 完整检查六片后调用真实 gcd、双商余和整数工厂，两次余数都实际判空，统一得到互素与唯一零 0/1。入口先观察取消，分母零及位许可/完整初始化长度不足返回空上下文 IIV；预检失败六片保持。Z 顺序复用为双余数，没有第七槽；结果只借 Qn/Qd，输入可共享只读 backing。两个访问器受 self 借用限制，不提供任意 pair 构造、复制、排序或拥有入口。

七父完整 H/Q、十三来源和严格未知/溢出在 `cost/rational_normalization*`；独立 u128 参考按参数、局部与完整返回重建。`contract/rational/resource` 普通双 owner/Loan 宿主真正释放 G/XYZ 后核 Open/P0/U=E+Dout，再读取双商，最终释放输出后通过旧 finish 保留 seal 优先、原错及成功末取消。四片或两片输入与 state 的 B、两完整动态块 D、十四宿主来源及 max(M+额外 Loan,Krt) 完整计入。五阶段只证明真实接缝，不冒称完整规范化栈内取消注入。

必要验证入口为 `scripts/rbf-08k/run-green.ps1`，仅本包四组两配置及八个准确 metadata，既有隔离 RED 和旧矩阵不重跑。本包不交付最终独立拥有有理数、机器栈、比较或平方能力。

2026-11-01首次四组Debug/Release各2/4/2/4项通过，8metadata先正例0，再准确E0451/E0499/E0502/E0515拒绝1，外驱29456实际0，无告警、失败、修复或重跑。独立u128吻合规范化C=4640、普通/阶段C=7932/7580、Runtime2=max(872+24,703)=896，E=8828/8476；真实双owner预算峰值、临时先释放后读取、五阶段及错误优先均成立。原始证据为 `out/validation/rbf-08k/green-20261101-a/initial`；当前布局实值不代ABI、机器栈或最终有理拥有交付。

TG1有限整改纠正初始取消验证的判别缺口：fill/after_gcd/after_numerator/after_denominator受测调用意外Ok改IIV，真实Err保持；旧finish保留IIV，使原Cancelled断言能够拒绝意外成功。生产、finish、完整H/Q及初始证据保持，仅新attempt-1复验resource两配置；初始最终Cancelled观测不再被解释为已独立排除了受测调用意外Ok。

2026-11-01 10:48，attempt-1实际仅resource Debug/Release各四项通过，无告警或运行失败；外驱28036真实0、无超时，参数记录确认 `[resource]` 与 `[debug,release]`。普通/阶段C及E保持7932/7580、8828/8476，四分支实际差异与源码判别链保存在该attempt目录。

## RBF08L 有理精确比较候选

`rational_compare_capacity` 规划两个自然数交叉积，`compare_rational` 先取消及完整双容量预检，再覆盖九符号组合；同正精确比较 P/Q，同负显式反序，Equal 保持。两积同时存活，错误原样传播，返回仅标量且无新分配、排序 trait 或拥有接口。`rational_compare_capacity.rs`、`rational_compare_products.rs`、`rational_compare.rs` 分别负责规划/共同预检、双积及符号编排。

`cost/rational_comparison*` 列四父完整 H/Q 及五个必需完整来源；规范化家族报价仅作为访问器保守上界。独立 u128 验证完整 Result/tuple/绑定、非主导未知及受检乘加。`contract/rational_comparison/resource` 的固定夹具在规范化借出前记录四个真实 backing 长度，一个 owner/Loan 容纳完整 P/Q；MAX 初始化、受检二分、真实释放后退账与唯一 finish 均纳入十二来源及完整宿主报价。该宿主不覆盖前置规范化全过程，也不代最终数值 owning 或机器栈验收。

必要入口为 08L 脚本说明：仅三组有限 Debug/Release、同依赖正例和两个重叠拒绝 metadata；保留已成立隔离 RED，不重旧算术矩阵。本候选仍待主线实际映射及新的独立完整 CP4。

2026-11-01 11:08 首次 `initial`：三组 Debug/Release 分别各 2/5/4 项通过，无告警；metadata 依赖构建与正例 0，两重叠第 19 行准确 E0499/1。独立 u128 四父 H 为 `[296,224,320,311]`，Q 为 `[4936,4864,1695,5175]`，五来源 `[793,793,4640,1375,92]`，总 5175；普通宿主 `[std_split,split,run,H_round,C]` 为 `[56,1059,5688,1041,6729]`，Runtime 包络 872，E=7601。外驱 27700 真实退出 0，无失败、修复或重跑；原始证据位于 `out/validation/rbf-08l/green-20261101-a/initial`。这些是当前布局观测，不代 ABI、机器栈或完整 CP4。

## RBF08M 规范有理完全平方候选

square_classification.rs 只定义 Square/NonSquare；rational_square_capacity.rs 复用既有整数平方根逐槽最大需求并完整写前预检；rational_square.rs 组合两次整数平方根余量并返回不借任何参数的分类。生产只接受真实规范 RationalRef，不提供原始 pair 或有理根旁路。

cost/rational_square*.rs 维护五父十一来源及严格未知传播；对应独立 contract 在 cost/rational_square_contract。contract/rational_square 下 behavior 负责真实规范化集成、独立数学参考、容量保持；resource 的 host/run/split/finish 分别负责固定输入计量、真实单 owner 执行、受检三分和原错保持，phase 文件负责三个必要取消接缝及独立费用。

本项验证入口为 scripts/rbf-08m/run-contract.ps1，三组 Debug/Release 与有限公开 metadata；完整规范化资源前阶段、owning 有理、诊断及机器栈不由此标量消费者替代。生产候选仍待主线核证和本项独立审查，不据此声明本包或首轮完成。

## RBF08N 独立有理拥有候选

`rational/owning` 负责真实规范化后的有效段 pack、同一最终 Frozen 与来源的精确迁移检查、共享准备和唯一生产 finish。`sealed` 内的 CheckedPacked/PreparedRational/Rational 私有字段绑定同一 owner；`as_ref` 从已检查不可变值受控重借规范 RationalRef，显式 `try_clone` 不复制载荷或控制块。Numeric 的 Runtime 依赖由 dev 移至生产，不新增 crate 或无 ledger SDK。

`workspace` 维护两布局与 scratch 生命周期，`prepare` 保证 scratch 真释后 pack、out 真释后取得 control；`pack` 分段最多复制 256 字。`sealed/{check,prepare,finish,read}` 分别负责同块精确检查、完整恢复 owner 的准备、最后取消与唯一发布、读取与共享。`cost` 维护十四完整生产父、包装/释放、完整旧来源与查询自身；`sealed/contract` 分别组织创建、阶段、读取、消费、最小比较/平方集成及独立 u128 参考。

K 的二/四分区只有 `rational_workspace.rs` 一个生产函数体；旧测试仅受控导入。M 的三区分区只在 cfg(test) 的 `contract/numeric_partitions.rs` 共用原体，保留较长 threshold 尾段接纳；旧费用、参考、finish 权限与筛选保持，L 原二分不迁移。

必要 Debug/Release、独立 u128 费用、阶段恢复/取消、真实输入销毁与 clone 末释放、最小算术集成及有限 metadata 已执行；首次编译和两次 overlay 准备失败均保留原始证据，实际过程见脚本说明。C_O=18761，创建/读取/集成 E=46394/27187/24810，仅为当前工具链布局观测。原定义实际映射与新独立完整 CP4 继续待，已成立 RED 未重跑；诊断/E0、机器栈和首轮整体收口分别验收。

两路完整审查的三项费用覆盖整改已落地：新成功拆解去第三具名值，复制取消复用已有分子长度，标量 finish 共用唯一快照/tuple；费用公式、独立参考、API/权限与旧分区不改。

上段待审描述保留整改交付时点；最终诊断/E0及机器栈继续后继验收。
# i128 输入适配候选

`rational::owning::create::input` 私有承载零分母检查与固定 i128 借用适配；`owning.rs`、`create.rs` 只登记模块，尚无最终创建 API。完整 i128 域通过受界加一/取负/转型/加一形成精确幅值，包括 MIN 的 2^127。四个初始化槽全部覆写后取受检前缀，再依次调用真实 Natural/Integer 严格工厂，成功只借数组；失败不交付半值，预取消不写数组。

分母检查先观察取消；原始零分母为 `ContractMismatch/Some(InputValidation)/None`，非零负分母保留原号，底层工厂 IIV 合同保持。固定四字段为 O(1)，无申请、unsafe 或单独取消参数；结果存活时数组不可覆写。

`cost/i128_input.rs` 列四父完整 H；`i128_input_query.rs` 复用完整旧自然数/整数支持和六条实际子来源，八来源及所有父子和严格传播未知或溢出，仅导出 crate 内 const 支持。`cost/integer_contract/i128_input` 按参数/局部/完整返回独立 u128 重建，并读取既有旧能力独立参考；`input/contract` 验证完整输入域边界、dirty 尾、真实工厂接缝、零分母及同一 MIN 目标。入口 `scripts/rbf-numeric-i128-input/run-contract.ps1` 只执行新窄组与三项真实源码借用 metadata，旧 RED 保留。完整 E0、预算、诊断、最终发布与机器栈另行验收，本候选待实际映射和新完整 CP4。

## 有限根式求值与指定二次域主根

`FieldStorage` 供借用式构造暂存。调用方提供完整初始化字缓冲、每个有理槽单幅值宽度，
以及八个算术自然数槽的共同宽度。`FieldArithmetic` 逐步从实际操作数取得位许可，短槽返回
`RepresentationCapacityExceeded`。跳过的分支可用零宽槽。成功有理值只借独立输出的
有效前缀，输入保持只读，临时槽可重借。调用方同时计量控制对象、输入、输出及存储所有者。

`multiradical_sign` 按正根的实值解释至多三变量的掩码系数表，允许根式相关。
前七槽按深度给平方差表，后六槽复用做乘加。零或同号分支只读已给系数。
`quadratic_main_sqrt` 先核正非平方根基，以完全平方和准确的系数恒等式确定主根。
该路径复用十个有理槽和八个算术槽，区分实主根域外、无实根和受控失败。
两个入口供三点定向和圆弧中点等库内消费者使用，无持久代数值、自动分配或签发权限。

`FieldCell` 将已规范有理值复制到调用方独占槽并保存有效前缀描述，供固定矩阵等
需原位覆写的有限算法使用。初始槽和成功写入的零不访问幅值，失败后禁止读取，
新的成功赋值可重新建立前缀。读取 O(1)，结果借自该槽并防止活跃借用期间覆写。

`RadicalTable` 在相同次序的至多三个正有理根基中维护按掩码排列的规范有理
系数。加减逐项进行，乘积按掩码异或归约，共同位乘相应根内数。两个乘积可直接
合成一个输出，供圆弧中点与比例点核验中的复乘、点积和叉积复用。形式系数允许
依赖相关根。真实判号和判零均调用 `multiradical_sign`。每次只访问有效掩码，
工作与输出区由调用方初始化并独占，短槽及取消沿现有错误传播。

## 固定 i128 域的最终创建入口候选

`create_rational_from_i128` 及 `create_rational_from_i128_with_cancellation` 共用私有create编排，接收两个完整i128标量，不要求业务传入limb、预算或ledger。内部以精确值转换并复用08N，先观察取消，再拒原始零分母；MIN/-1可得到正2^127。成功值独立拥有，不借调用内数组、取消状态或账目。计算不经过浮点或网格吸附；制造输出的显式网格舍入属于后继独立能力。

`create/{api,run,preflight,resources,types,facts,transfer,termination,cost}` 分别承担公开包装、单次编排、账前输入、真实规划、值型事实、有限投影、拥有转移、终止和费用。原 `input` 四父与08N保持单一来源；P17返回前结束source描述，P18失败消费完整恢复owner后才进入一次seal/snapshot/report。正常取消由共享机制静默，真实seal错误优先但保留原错，成功发布后只移动和返回。Diagnostics是正常生产依赖；测试观察仅cfg(test)，不替换reporter。

静态门禁使用自由unit常量、匿名锚点及P03引用；22新H与15真实来源唯一const合成，P15运行期只查询真实owning业务报价。当前工具链观测HΣ=14813、K=8527、E0=23340、E=33574；这些是受控源码对象费用，机器栈另核。

实际过程见本包脚本说明：首次Debug测试断言编译失败已保留；仅修新测试枚举匹配后，Debug/Release各10新语义目标、最小metadata及两配置两个真实终止场景通过。保护的Diagnostics两项告警、新预算字段dynamic_peak未读及复用验证辅助告警均保留。本候选仍待源码实际映射、集中机器栈和完整独立终审，上文“尚无最终API”描述的是输入子包交付时点。
