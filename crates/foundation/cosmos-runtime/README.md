# cosmos-runtime

`BudgetedScratch<T>` 将调用内 `TypedScratch<T>` 绑定实际同一账目。按完整布局锁定费用，再向固定 System 申请和结算。所有者字段先归还存储，费用责任字段再退账。归并、检查和清理共用该路径。区域交集消费它来持有精确重借描述、排列记录和其他短期专用列，外层负责登记固定控制与输入借用。

RBF03F 新增 `resource_entry_static_control_cost::<T>() -> Option<u64>`，直接返回同一私有 `compute::<T>()`，不复制五项聚合或任何 Book/Cell/Loan 公式。原 `resource_entry_control_cost` 的完整运行期函数体、五条必需来源、Result 错误及各私有模块权限保持。新出口适用封闭 `u8/u32/u64`，任何非主导 None、尺寸转换或乘加溢出仍整体失败；是原完整家族上界，不是最小 query 帧或完整 E0。

消费者须真实 const/inline const 求值；本报价不覆盖运行期执行静态计算的辅助帧，所得 Option 的运行期对象与匹配父、消费者长期对象、动态块、返回后 Loan 及机器栈/ABI/spill/平台成本仍另计。仅导出普通数值，不创建 Error、账目、owner 或准入权。原私有合同以独立 u128 逐帧参考同时对照新静态值、原 compute 和运行期值；`tests/entry_static_support_contract.rs` 在 crate 外真实消费 Base 形成报价及三种元素的 const/inline const。具名源码变化须同步复审唯一描述及直接消费者；

RBF08A 仅将 `ledger/entry_cost/ledger_cost.rs` 的 Error.new、native_add、base_add 三叶受限重导出到 base 真实查询，closure/ok_or_else/new/snapshot/seal 和私有 Cell/Book 父链保持。`budgeted/cost.rs::two_buffer_control_cost` 业务仍归 Runtime；其查询执行描述 Q03B 统一由 Memory 的 `two_buffer_query_control_cost` 维护，业务签名、局部或子调用变化须同步复审 Memory 描述与 Index 聚合。未顺带迁移 compact/shared 其他包络，不声明全库公式统一；这些 const 数值不代表机器栈/ABI/spill 或平台成本上界。

RBF03A 建立每次调用独立的唯一数值账目及一次 Pending/Live 费用责任；RBF03B 增加 BudgetedBuffer，RBF03C 增加同来源另块复制的精确容量整理，RBF03D 增加Frozen的可失败共享准备及独立只读结果。组合封闭 Memory 的固定System owner与费用责任，仍不签发几何、结构或完整资源准入。

普通闭区域交使用 `PreparedResult::finish_three_for_return` 将同一具体账目上的三个冻结所有者一起移交。该操作检查账目阶段、待结算量、全部费用责任来源及受检用量等式，成功后只写入一次 `ClosedWithResult`，按原顺序返回三个可独立释放的缓冲。失败时三个所有者和账目均保留，可回收或在纠正前件后重试。调用方另计 `three_shared_results_control_cost`、业务控制及真实动态存储，负责几何核验与最终取消裁决。

| 职责/owner | 文件 | 入口与消费者 |
|---|---|---|
| 模块登记与受控导出 | src/lib.rs | ResourceLedger、LedgerState、LedgerSnapshot、PendingCharge、LiveCharge |
| 账目阶段 | src/ledger_state.rs | Open、Sealed、ClosedWithResult |
| 按值数值观察 | src/ledger_snapshot.rs | B/E/U/P/R/H/L 及阶段的脱离快照 |
| 唯一账目与构造/封闭 | src/ledger.rs | 私有 Cell<Book>；new、snapshot、seal |
| 共享入口固定控制查询及静态投影 | src/ledger/entry_cost.rs、src/ledger/entry_cost/ | 原 inline const 与新 const 出口共用 compute；标准Cell链、账目帧、受检组合与真实私有Book参考 |
| 静态支持外部消费合同 | tests/entry_static_support_contract.rs | Base 形成与 Runtime 三封闭元素的 const/inline const |
| 具名单owner完整闭环 | tests/resource_entry_contract.rs | 从已核费用/Layout开始，new→owner/loan→回收→seal/snapshot |
| 一次责任签发与消费 | src/ledger/charge.rs | lock、complete、cancel、release；私有字段只在本模块构造 |
| 拥有块与费用组合 | src/budgeted.rs | BudgetedBuffer、私有PendingGuard/ReleaseAfterOwner；消费者为同步底层编排 |
| 具名控制成本规划 | src/budgeted/cost.rs | 实际类型布局与受检两owner公式，消费者进入前查询 |
| Building容量整理 | src/budgeted/compact.rs | try_compact；固定来源、分段复制、失败原值保持与先释放后退费 |
| 整理控制成本 | src/budgeted/compact_cost.rs | 更新后的E03B+Ccopy+CLayout，逐项受检 |
| 整理行为与成本验证 | src/budgeted/compact_contract.rs、src/budgeted/compact_cost_contract.rs | 同生产步进的确定性取消、边界/故障、独立u128公式 |
| 调用内结果准备与最后返回 | src/budgeted/shared.rs | Frozen try_prepare_shared、PreparedResult、owner先释放再双费用消费 |
| 共享控制成本与验证 | src/budgeted/shared_cost.rs、src/budgeted/shared_cost_contract.rs | E03B+Cprepare+Cfinish+Cshare，实取布局、Cattach与独立u128公式 |
| 共享费用查询执行报价 | src/budgeted/shared_query_planning_cost、tests/shared_planning_contract.rs | const完整四表/Result执行帧，具名外部Q03B及Memory单一来源；独立u128与实际聚合边界 |
| 结果账目收口及故障验证 | src/ledger/charge.rs、src/ledger/shared_close_contract.rs、src/budgeted/shared_contract.rs | crate内close_with_result、ClosedWithResult、错源/保持重试/零值/forget |
| 真实组合合同 | src/budgeted_contract.rs | 真实两owner、失败/预算前检、freeze/取消/unwind及u128成本对照 |
| 数值与生命周期合同 | tests/contract.rs | 边界、失败保持、快照、布局及独立参考序列 |
| 逐笔 u128 参考模型 | tests/support/reference_model.rs | 独立分类求和，保留丢弃/遗忘责任并核对两账目隔离 |
| 隔离 RED 与编译约束 | tests/fixtures | 预算失败前改 P 的错误替身、责任重复消费/寿命拒绝、移动正例 |

Runtime自身保持no_std、forbid(unsafe_code)，依赖base和明确使用std的Memory，不宣称完整组合为no_std。已有lock/complete/cancel/release/普通seal成功语义保持，03D仅新增结果收口和终态；无动态容器、锁、IO或全局状态。组合只调用固定Memory工厂，无公开Provider/用户回调。生产零大小函数项经私有取得接缝调用；测试捕获Cell/ledger的闭包仅用于观察前检/故障，不是生产持有槽或开放后端。

全部字节数为精确u64。初始B+E复用base受检加法，账目后续运算由既有不变量和一次责任证明可表示；Debug/Release保持溢出检查。组合控制操作O(1)，loan填充N元素O(N)；平台申请/释放延迟不设固定界。

RBF03E 新增 `resource_entry_control_cost::<T>() -> Result<u64>`，通过 inline const 形成 ResourceLedger 的 new/snapshot/seal、BudgetedBuffer.loan 和查询自身的具名控制最大值。私有 Book/Cell 在 Runtime 内实取，Owned.loan 只组合 Memory 的 const 单一来源；覆盖 Cell.set→Cell.replace→mem.replace→具名 intrinsic 的完整显式槽。全部尺寸换算、常数乘积和求和受检，任一非主导链不可表示也返回空上下文 RepresentationCapacityExceeded；运行期仅取得固定结果，无项表遍历或新增 unsafe。调用方参数、持有对象、完整 `Result<ResourceLedger>`、返回后 Loan、动态块、完整机器栈/spill 及平台成本仍另计，不签发准入。生产账目、owner 和旧 E03B 行为保持；

RBF06D0新增`shared_result_query_planning_control_cost(two_buffer_query)`，覆盖原共享业务费用查询自身的四张完整项表、表达式、成功整数、完整费用Result、sum与返回/错误槽。Q03B参数必须来自当前元素类型的真实E03B查询执行报价；当前06D为u64_schema_support_costs成功值的two_buffer_cost_query，来源None必须传播。Runtime不依赖Index，另两项直接取Memory的attach/读取查询执行报价，按size/sum同结构支配关系组合；数值本身不验证来源。消费者须const/inline const求值，另核E03D业务费用、动态块、借用输入及完整父帧。所有必需项/非主导None、0×None和乘加溢出均整体None，无新owner、unsafe或共享状态。参考、真实聚合与最小外部const消费见RBF06D0脚本；完整06D来源接线和发布仍属后继。

Book 是唯一可写事实。ResourceLedger 不具备 Default/Clone/Copy；Cell 使它不具备 Sync。责任的来源借用不能跨账目寿命或发送到另一线程，字段私有且没有任意构造入口。普通 move 交接同一责任；无活跃借用时账目可以原生移动。公开 crate 入口供后继受审组合使用，`publish=false` 不构成权限证明。

lock 先核阶段与正数，再核完整预算，失败保持整个 Book。complete 将同一 q 从 P 转到 U，总占用与 H 不变；cancel/release 只消耗相应一次责任，H 不回退。二者必须分别在无留存副作用、真实存储已交还后调用；complete 必须在实际取得且能够接管后调用。类型只封闭数值责任，物理前件必须由后继 Owner 封闭维护。

责任没有 Drop 自动退费。drop/forget 后未显式消费的逻辑责任继续计入 U/P，不能靠遗忘扩大额度；seal 因而拒绝。seal 仅接受 Open、P=0、U=E，保留 B/E 等固定覆盖。快照没有修改账目或签发权限的能力。本次数值构造允许全零，但未知成本不能因此填零，也不能将当前通过外推为 16 GiB 准入、真实分配释放或 Foundation 完成。

BudgetedBuffer的私有字段严格先owner、后release；wrapper无自身Drop。Rust字段声明顺序使Memory Raw完整配对归还后，ReleaseAfterOwner才消费Live.release。RBF03C后PendingGuard为固定ledger引用加Option<PendingCharge>，失败无owner时撤回；complete将真实来源直接转交ReleaseAfterOwner的ledger/live字段，不另取账目。零请求不lock(0)，仍核Open且保存实际ledger引用。freeze两分支保留同一release；移动/交换/截短不减q。COSMOS清理链无新申请/日志/回调；平台TCB同Memory README，不以RSS为释放oracle。普通Error、取消和允许unwind均沿同一字段Drop链清理，不把未知panic映射为普通Error。

成本查询逐项实现任务包§5的公式，所有size到u64、加法和常数乘积受检。当前u32实际布局如下（两状态均已观察，数值不作ABI承诺）：

| 具名类型 | 字节size / align |
|---|---|
| D ResourceLedger、J LedgerSnapshot | 各64 / 8 |
| X BufferLayout | 16 / 8 |
| A RawAllocation、O OwnedBuffer | 24 / 8、32 / 8 |
| W BudgetedBuffer、L LoanBuffer | 56 / 8、24 / 8 |
| P Pending、V Live、Option<Live> | 各16 / 8 |
| G PendingGuard、R ReleaseAfterOwner | 各24 / 8 |
| MP、MO、RO | 24 / 8、32 / 8、56 / 8 |
| MF、RF、Z Error | 56 / 8、80 / 8、24 / 8 |

加入真实来源引用后，本机得到 C_entry=184、C_allocate=552、C_freeze=256、C_release=264，E_min=872字节，替代前轮832的当前布局观测。测试以独立u128求和对照，另核成本加法/乘法溢出拒绝。E覆盖任务包具名消费者的最多两个owner、一个loan和一次转换；同wrapper内Live不再重复加入2W，零请求及seal后E仍保持。测试宿主断言、计数器、catch_unwind及输出不是受控产品调用成本的一部分，不把整个测试进程开销当作872字节。

规划/栈单列路径：`two_buffer_control_cost → size_of/checked_usize_to_u64 → checked_add/checked_mul`，无递归、动态局部数组或分配，使用固定u64局部与Error/Result；在消费者入口前计算。普通取得的Memory Layout形成仍在入口前独立处理，主组合测试先形成两布局再建立ledger。这两项规划峰值须由未来完整编排入口另外组合，872不覆盖它们，不是完整线程栈或进程RSS上界；编译器栈帧/spill和平台调用栈尚未量测。本项只是可组合低层机制，没有签发完整准入。

`try_compact(self,cancel)` 只属于Building：入口取消优先；capacity==len原样返回；否则在同ledger取得len容量新块，原块继续完整计费。复制每段最多256元素，直接维护新owner唯一长度；失败先释放新块再归还完整原值，H不回滚；完成先释放原块再交新值。最后一段完成不额外轮询取消。零前缀可归还旧载荷，新的零owner仍保存原来源；已sealed的零owner仅在无需申请时原样成功。Frozen无compact/thaw，没有增加realloc、公开allocator或unsafe。

整理的内部Layout形成由CLayout具名覆盖；`compact_control_cost`自身仍在调用前独立规划。当前Ccopy=480、CLayout=904，E03C=872+480+904=2256字节；所有类型/返回槽均实取布局，三种sealed元素的独立u128求和相符。len到u64的局部转换依赖唯一前缀len<=capacity及capacity来源于受检u64 Layout的保持证明，不能推广为一般usize可截断。动态峰值另计原完整容量+新完整容量，未将规划栈或平台共享费用称为零。

`green-20261029-a`首次Memory Debug/Release各17项、Runtime各6项全通过，四项编译拒绝匹配E0505/E0505/E0599/E0597，同依赖正例编译运行0。测试中的下游panic由catch_unwind按预期捕获，账目回到E，不是开发失败。既有RBF03A参考模型及完整矩阵未重跑；其测试Vec不参与生产。独立CP4及正式完成状态由主线登记。

RBF03C脚本 的B轮本项6+直接03B6在两配置通过，受影响RBF04只重跑两项资源组合并实得E04=3496（C04仍1752），没有固化旧832。两项compact生命周期/状态拒绝及同依赖正例成立。随后依据长度表示证明去除表外Option槽，仅重跑compact行为/成本两配置各6项通过；A轮成本oracle调用笔误的编译失败完整保留。正式完成等待主线与新独立CP4。

RBF03D的try_prepare_shared只取完整控制块，原payload始终由同一ledger完整计费。预算/null失败连同完整Frozen返回；成功在无失败段complete控制费用并attach原payload。PreparedResult的owner字段先于ReleasePrepared，放弃、取消或下游unwind先完整释放载荷和控制，再消费仍持有的两笔Live。零payload没有payload责任，但始终有control责任和控制申请。

finish_for_return只用于实际入口最后无失败返回段。crate内close_with_result显式核Open、P=0、control存在、两个具体ledger身份及受检U=E+payload_q+control_q等式；全部判断通过才take两Option，设ClosedWithResult。成功不release、不减U/H；记录保留最终历史量且拒绝后续lock/seal/再收口。随后UniqueShared无失败转SharedBuffer，无ledger、Workspace或cancel借用。完整检查与最终取消裁决仍由具体入口完成，资源收口自身不签发这些结论。

共享固定规划为实际E03B+Cprepare+Cfinish+Cshare+Cquery。Cattach由Memory查询私有完整类型；第三份PreparedControl覆盖Runtime匹配绑定。CAS步进、只读查询及显式close的引用/切片/Option返回槽和两个Ordering参数按定义增量计入；私有类型不导出。当前实得872+1120+946+444+523=3905字节，Cattach96已含于Cprepare，Memory查询链507加Runtime引用16为Cquery523。独立u128公式在三种sealed元素上相符，并核受检加法/乘法溢出拒绝；动态payload+control、规划自身、真实栈/spill及平台共享成本仍另核，3905不代表完整栈或进程上限。

RBF03D脚本 的green-20261030-a首次整体退出0：Debug/Release各Memory共享4、Runtime本项及直接03B/03C共21、旧ledger6通过。三组编译拒绝实为E0597/E0277/E0277，最终Shared的Send+Sync及跨ledger/线程正例编译运行0。日志中03B及PreparedResult的panic均由catch_unwind预期捕获；无开发性编译或测试失败。未重复隔离RED、04矩阵或压力测试，完整CP4与正式完成由主线另行登记。

主线只读指出最小返回消费者的载荷Layout规划应在ledger建立前；已定点前移，green-return-20261030-a仅精确重跑该消费者Debug/Release各一项，均退出0。
