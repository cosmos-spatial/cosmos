# cosmos-memory

RBF02 在调用方预备的合法 `&mut [MaybeUninit<T>]` 上维护借用缓冲；RBF03B 增加固定 `std::alloc::System` 的拥有存储及直接借用唯一长度的 LoanBuffer。两条路径共用初始化与取消算法，仅支持封闭的 `u8`、`u32`、`u64` 元素域。Memory 不签发资源准入，账目组合由 Runtime 维护。

`TypedScratch<T>` 为已发布直线段区域交集提供调用内定容暂存，支持借用描述符。它在申请前拒绝零大小或需要析构的元素，按 `Layout::array::<T>` 的完整大小和对齐复用同一个 `System` 申请及配对释放入口。零容量用按 T 对齐的悬空指针提供空切片，跳过申请。暂存仅能借出已经逐项写入的前缀，并与 `OwnedBuffer` 共用前缀操作。所有权、析构与前缀借用约束由 Rust 保持。发布链继续通过三个封闭元素类型的 `Frozen` 和 `SharedBuffer`。

RBF08A 的 `buffer_support_cost` 统一维护上述三元素的实际 Layout/Loan 控制描述；公开查询只绑定 base 的真实叶，故障注入只在私有 Inputs 合同内。三条 Layout 查询分别成功，完整 Loan 必须七字段共同成功。维护者修改 BufferLayout、LoanBuffer、prefix 或封闭元素域时须同步复审描述；Q03B 描述 Runtime 的业务查询，双方变化须同时复核。旧 shared 查询只替换各基础叶，仍逐字段保留 Option。全部费用供 const/inline const 消费，不含运行期报价求值辅助帧，不代表机器栈/ABI/spill、平台内部成本或准入证明；

| 职责/owner | 文件 | 入口与消费者 |
|---|---|---|
| 模块登记与受控导出 | src/lib.rs | Buffer、BufferLayout、OwnedBuffer、LoanBuffer及封闭元素/状态 |
| 封闭轻量元素域 | src/element.rs | BufferElement；后继 limb、位图、索引和图临时数组 |
| 构建与封存标记 | src/state.rs | Building、Frozen；不单独签发缓冲 |
| 初始化前缀及借用访问 | src/buffer.rs | 追加、缩短、分段填充、受检读取、按值封存 |
| 受检完整Layout | src/layout.rs | BufferLayout；Runtime申请前规划 |
| 唯一实际存储释放 | src/raw.rs | 固定System、原ptr/Layout、合法MaybeUninit视图；无公开裸地址 |
| 拥有及类型状态交接 | src/owned.rs | OwnedBuffer；唯一长度、loan、freeze |
| 取得Loan的固定控制链 | src/owned_loan_cost.rs、src/owned_loan_cost_contract.rs | const成本查询；真实私有Raw逐帧u128参考 |
| 三条独立 Layout 控制查询 | src/buffer_support_cost/layout.rs | for_capacity/capacity/allocation_bytes；真实基础叶固定，三条失败集合独立 |
| 完整七字段 Loan 控制描述 | src/buffer_support_cost/loan.rs、record.rs | u8/u32/u64 全字段成功后记录；数值层/Index 的 const 消费 |
| 两块业务查询执行描述 Q03B | src/buffer_support_cost/two_buffer_query.rs | 描述 Runtime/budgeted/cost.rs::two_buffer_control_cost；业务 owner 仍为 Runtime |
| 支持费用验证 | src/buffer_support_cost/contract、tests/buffer_support_const.rs | 独立完整 u128 图、真实私有失败注入、外部 u32 const 读取 |
| 同owner借用写权限 | src/loan.rs | LoanBuffer；同时独占存储和owner长度，无Drop回写 |
| 共用初始化/取消归纳 | src/prefix.rs | Buffer/Loan共用append、truncate、fill及前缀转换 |
| 本轮位图状态与精确位操作 | src/bitmap.rs、src/bitmap_state.rs、src/mark_outcome.rs | Dirty/Ready、完整reset、取消scan及首次/重复标记；index包装消费者 |
| 固定容量LIFO | src/lifo.rs | LoanBuffer<u64>唯一条目数；push/pop/abandon，无增长或完成推断 |
| 真实切片受检窗口 | src/window.rs | 只读/可写子范围及无交叠分割；不签发domain归属 |
| 本轮位图及遍历底座验证 | src/bitmap_contract.rs、tests/traversal.rs | 共用私有步进确定取消，边界/失败保持/forget和真实切片行为 |
| 当前缓冲合同验证 | src/contract.rs | 与生产共用私有 fill_step 的 crate 内合同宿主 |
| 拥有存储合同验证 | src/owned_contract.rs | 真实System、零/null、forget、取消、冻结、布局观察 |
| 独立只读共享结果 | src/shared/buffer.rs、src/shared/count.rs | SharedBuffer、可失败CAS增持、Release/Acquire唯一最后回收 |
| 共享布局与一次初始化 | src/shared/layout.rs、src/shared/prepared.rs、src/shared/inner.rs | 完整SharedInner Layout、PreparedControl、UniqueShared、受检Cattach |
| 共享查询执行报价 | src/shared/query_planning_cost | 完整14项表/迭代器/错误回调的const费用，供后继CSR消费者另行组合父帧 |
| 共享attach与控制布局执行报价 | src/shared/query_planning_cost/attach_query.rs、control_layout.rs | 复用同父私有叶式/frame，完整Result及两布局链均必需；const消费 |
| 共享规划新合同及纯旧布局参考 | src/shared/query_planning_cost/contract/support、src/shared/layout_contract.rs、tests/shared_planning_contract.rs | 新独立u128、真实聚合失败/边界、外部const及原attach/layout单一参考 |
| 位图数值及规划验证 | tests/bitmap_planning_contract.rs、src/shared/query_planning_cost/contract | crate外字节边界、const消费、逐节点独立u128及真实聚合失败 |
| 共享唯一释放与合同验证 | src/shared/release.rs、src/shared/contract.rs | 先payload后control；线程内真实释放观察、小上限计数反例 |
| 借用约束与隔离 RED | tests/fixtures | 编译拒绝、同依赖正例及不读取未初始化字节的错误替身 |

crate 为固定 System 明确使用 std，依赖 cosmos-foundation；保留 `deny(unsafe_code)`、`deny(unsafe_op_in_unsafe_fn)`，只在下表具名边界局部允许 unsafe。RBF02 的合法外借切片行为保持，新增拥有路径不再声称整个 Memory 为 no_std。

`new` 建立长度 0；追加和填充先写合法值再扩长，缩短只收窄可读前缀。只读及可写视图的寿命绑定本次 `self` 借用，子范围与不相交分割直接使用标准受检切片接口。`freeze` 长度不符时返回错误及完整 Builder，相符时按值移交为 Frozen，后者没有写入口或解封操作。封存只表达不可变性，不代表结构、几何检查或公开发布。

`fill_to` 每步先观察取消再核参数，每段最多写 256 项；取消保留准确完成前缀，最后一段完成即成功，不额外轮询。256 是标量工作步数界，不是固定响应时延。普通查询、读取、追加、缩短及封存为 O(1)，填充 N 项为 O(N) 时间、O(1) 额外空间；上述借用/前缀操作无动态分配或 panic。

Buffer 无 `Copy`、`Clone`、`Default` 或 `Drop` 修复责任，普通移动完整交接借用与长度。合法结束或 `forget` 后重借不会继承旧初始化长度；仍在使用的视图继续受借用规则约束。错误上下文的 stage/input_index 均为 None。

OwnedBuffer 仅保留一份 RawAllocation 和一份 initialized，无自身 Drop 或自引用。LoanBuffer 同时借用 owner 的存储和长度，追加先写合法 T 再直接更新该长度，forget 后 owner 仍立即可读准确前缀。freeze 成功/失败均完整转交同一 Raw 与长度，无申请、拷贝或释放；不导出拆离 owner/裸地址能力。NonNull 保持拥有块 !Send/!Sync，没有 unsafe Send/Sync 实现。

RBF03E 新增 `owned_loan_control_cost::<T>() -> Option<u64>`，按真实私有 Raw、Owned、Loan 及标准 Layout/指针/切片类型核算完整取得链。消费者须在 const 中使用；Rust 语法仍允许运行期调用，该调用自身成本不在本查询覆盖内。尺寸转换、常数乘积和加法均受检，非主导项的 None 同样传播，不以 max 吞掉未知量。没有新增申请、unsafe、运行期 Registry 或存储行为；完整机器栈/spill、平台共享成本和调用方保留值仍另计。必要脚本及逐帧映射见 RBF03E，实际执行状态由对应日志与正式任务记录决定。

RBF06C0将原位图字节计算直接命名并导出为`bitmap_storage_bytes(bits)`；所有Bitmap调用仍使用同一商余式，没有包装或第二公式。只返回有效位所需最小字节数，不形成Layout、申请存储或清零，不授予Dirty/Ready。该数值入口及Index六字段位图支持报价供后继树叶覆盖等候选评估，当前没有06C检查接线。

`shared_query_planning_control_cost() -> Option<u64>`报价当前共享读取报价查询本身的执行，保持原`shared_query_control_cost::<T>`入口、业务count及返回费用。新执行结构没有T值，涵盖14项完整表/表达式、sum的for迭代器与held_total、完整Result/Error及capacity回调。消费者须在const中求值，另计父帧及共享prepare/finish；运行期调用该const fn的求值辅助帧不在返回值内。后继CSR消费者仍须按自己的完整路径组合；本项没有创建Checker或签发资源准入。

RBF06D0新增`shared_attach_query_planning_control_cost()`与`shared_control_layout_control_cost::<T>()`：前者覆盖旧attach业务费用查询的执行，后者按完整类型取工厂/字节查询两条链最大值；保留既有业务费用与动态块字节入口。两条链及所有必需项均须已知，非主导None、0×None或受检乘加溢出整体返回None。当前适用封闭u8/u32/u64元素域，消费者须const/inline const求值；不含求值辅助帧、消费者父帧、动态控制块或平台完整成本。

RBF03D在既有Frozen载荷之外，单独取得完整SharedInner控制块；零载荷仍有控制块。PreparedControl仅拥有未初始化控制块，attach先移入ManuallyDrop，完整建立AtomicUsize与局部SharedInner，再一次ptr::write后交UniqueShared。Cattach查询覆盖两个完整inner值及两个原子值。UniqueShared保持!Send/!Sync，只读且无克隆；into_shared在最后无失败段形成最终SharedBuffer。最终句柄不借原调用、账目或取消，只有它具名unsafe Send/Sync，元素限sealed且Send+Sync+'static。

try_clone先检查isize::MAX上限，再Relaxed CAS；竞争失败使用观察值重试，超限返回RepresentationCapacityExceeded且本次不增持，不采用先fetch_add再abort。Drop用Release减计数，只有旧值1执行Acquire fence及唯一最后回收。先drop完整payload，再按原System/ptr/Layout归还控制块；无Weak、可写出口、COW、原始恢复或生产清理回调。safe forget只保留计数和真实存储，不能提前释放。新Shared/Unique的allocation_bytes表示载荷加完整控制总量，payload_allocation_bytes/control_allocation_bytes可分项查询；原OwnedBuffer语义保持。

共享unsafe只在prepared的System取得/归还及一次write、Unique/Shared活跃持有下inner解引用、release唯一最后drop/dealloc、最终Send/Sync内局部允许，并逐处给出Safety证明。测试观察仅cfg(test)线程内Cell，不增加SharedInner布局；跨线程最后释放在该线程内比较两块各一次，并在控制释放处观察载荷已释放，排除其他测试干扰。

共享查询控制链通过shared_query_control_cost在Memory内部实取SharedInner/Raw等私有引用布局，Runtime仅组合受检数值。green-20261030-a的Debug/Release共享四个分组均通过：完整布局/私有null/Cattach与查询成本、Unique及零payload释放、跨创建函数与线程的最后副本两块各释放一次，以及独立Atomic小上限保持/CAS失败观察值重试。本机SharedInner为40字节，Cattach96、Memory查询覆盖507；数值不作ABI承诺，完整平台栈和共享内部费用不据此归零。

| unsafe边界 | 具名位置 | 前件及生命周期 |
|---|---|---|
| System取得 | raw::RawAllocation::try_allocate | 非零合法完整Layout，null不建立owner；成功立即形成唯一Raw |
| System归还 | raw::RawAllocation::drop | 同System/原ptr/原Layout恰好一次；所有访问结束，零容量跳过 |
| 共享原始切片 | raw::RawAllocation::storage | 同一存活块、非空对齐、完整字节<=isize::MAX且地址不回绕；返回绑定&self，允许多个共享读取且禁止冲突写入/释放 |
| 独占原始切片 | raw::RawAllocation::storage_mut | 同一块及相同地址/范围前件；返回绑定&mut self，存续期排除冲突访问/移动/释放 |
| 初始化共享前缀 | prefix::as_slice | 来源已是合法MaybeUninit切片，唯一长度不超过容量且逐槽先写后扩长；只转换前缀 |
| 初始化独占前缀 | prefix::as_mut_slice | 同一初始化归纳及独占来源，安全T写入保持有效性，不导出尾部 |

零容量用按 T 对齐的非空 dangling，形成零切片仍满足原生指针前件，不调用 System.alloc/dealloc。库自身完整清理仅执行唯一配对释放，不申请、格式化、日志或回调；cfg(test) 线程内计数只用于观察真实System调用，不进入生产路径。

本机平台TCB为 rustc 1.99.1（58cf8f9c3）、x86_64-pc-windows-msvc、Windows x64、MSVC 14.50.35717、正常有效进程堆及固定 System 配对合同。白名单元素对齐为1/4/8，申请参数为完整 count×size(T)，不经过宿主默认全局分配器；本机System来源与采用位置见任务包§9。平台内部共享费用/释放内部行为依规范05登记，不称为零；不承诺堆损坏恢复、任意Windows异常捕获、固定释放时延或RSS立即下降。

Layout规划路径为 `BufferLayout::for_capacity → checked_storage_extent → checked_mul/checked_align_up/checked_u64_to_usize → Layout::from_size_align`，无递归、动态局部数组、申请或外部回调，均为固定控制值。规划中的 Layout/StorageExtent 在本机各16字节、对齐8，另有Error/Result及标量转换槽；它发生于具名两布局消费者入口前，不能暗含为E_min内的免费步骤。编译器栈帧/spill与平台栈须由组合入口另行核验，此处登记固定路径和显式类型，不声称已测出整个调用栈上限。

2026-10-29 `green-20261029-a`：Memory Debug/Release各17项通过，包含受影响的RBF02十项。三种元素均有同时存活的真实两块；零/非法Layout无System调用，私有null接缝共用生产结算；forget/取消/冻结均保持前缀。当前u32的BufferLayout/RawAllocation/OwnedBuffer/LoanBuffer分别16/24/32/24字节、对齐均8，两状态Owned相同；原始布局见memory-debug.log。未安装或运行Miri、sanitizer、压力或全局allocator监测；独立CP4及正式批准由主线登记。
