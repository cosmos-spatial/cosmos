# cosmos-index

RBF09B 将既有 `PermutationView::check_domains` 开放为跨 crate 只读核验，仍按真实旧/新域对象身份比较，包含空域；字段及构造继续私有。`permutation_cost/read.rs` 是 `ptr_eq/check_domains/to_new` 的共享单一费用来源，旧 Property 与 Permutation 完整查询的来源门槛保持。`read_support_record.rs` 只定义两字段 `PermutationReadSupportCosts`；`read_support.rs` 先取得完整十一叶及 Domain 四字段，再以同一公式投影 `check_domains/to_new`。生产消费者仅 const 使用，无 K trait/static 前件，不报价构造或完整宿主。必要验证见 `scripts/rbf-09b/run-green.ps1`。

RBF08A 后，`u64_cost/layout.rs`、`loan.rs`、`old_query.rs` 只受限重导出 Memory 的三 Layout 查询、完整七字段 LoanControlCosts 和 Q03B；没有忽略旧 `&Leaves` 的 adapter 或第二公式。六个基础叶直接接 base，Index 自己的包装父帧和完整十一字段 Leaves 成功门槛保留。六 Q03B 消费者、u8/u64 Loan/Layout 和写支持投影均保持先完整成功再取字段；两处旧 error MAX 注入迁入 Memory，Index 的 project/from_loan/from_bitmap(None)、坏 Loan.capacity、read MAX 及 schema error MAX 仍原位验证。旧独立参考保持，执行入口见 RBF08A。

RBF06B 增量为 `loan_write_support_cost/`：具名 `U64LoanWriteSupportCosts` 四字段 capacity/truncate/fill_to/as_mut_slice 直接投影私有 `u64_cost::loan::LoanCosts` 的 capacity/truncate/fill/mut_slice。生产公式只有原有一份，05D 五字段及含义不变。`u64_loan_write_support_costs` 先求完整 leaves/LoanCosts，上游或整体未选中项失败也返回 None；消费者在 const 合成，返回字段不包含 const 求值辅助帧，也不取得存储或准入资格。必要独立参考复用既有排列 Loan u128 四链，另核实际整体 None/溢出传播，执行入口为 `scripts/rbf-06b/run-green.ps1`。

该投影首次必要 Debug/Release 独立参考均通过，当前四字段依次为16/157/383/128字节；无非预期失败或警告。此结果只覆盖具名增量，不重证全部旧 Loan 行为或修改05D投影。

RBF04 提供调用内固定具体域、位置/范围，以及独占位图和固定容量前沿包装。crate 使用 `no_std + forbid(unsafe_code)`，生产只依赖 cosmos-foundation、cosmos-memory；cosmos-runtime 仅用于真实资源组合的测试依赖。未实现图算法、任意旁列绑定、Checker 签发或公开 SDK。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 模块登记和导出 | src/lib.rs | Domain、Position、DomainRange、DomainMarks、Frontier、局部成本查询 |
| 固定具体逻辑域 | src/domain.rs | 精确 u64 长度；按对象身份拒绝错域；K 不变，无复制/重绑 |
| 借域位置 | src/position.rs | Copy/Clone 不要求 K 可复制；只借域，不是持久实体身份 |
| 半开定位范围 | src/domain_range.rs | 先证明差再合成；空末端合法，无存储读写授权 |
| 完整域标记包装 | src/domain_marks.rs | 位数固定 domain.len，P 区分用途；取消完整归还 Dirty |
| 来源前沿包装 | src/frontier.rs | 同源检查后存 u64；pop 的 Position 只借域；无 raw 可写导出 |
| 局部控制规划 | src/cost.rs | 实际类型布局受检组成 C04；规划自身及平台栈另核 |
| 行为与真实组合 | tests/domain_contract.rs、tests/resource_contract.rs | 同/错域、u64 边界、状态、前沿，以及四 owner 与两种独立标记用途 |
| 编译约束与 RED | tests/fixtures | 活跃借用、不同 K、不变性和同依赖正例；RED 错误替身不进入生产 |

Domain 非零大小，`Position`/`DomainRange` 私存真实域引用，活跃位置阻止域移动、覆盖或销毁。相同类型、寿命或长度不能代替 `ptr::eq`。域仅表达逻辑定位，不能证明任意外来切片属于该域；具体图/属性 schema 仍须私藏域与封存列并完成自己的构造和检查。

DomainMarks 的工厂固定使用完整 domain.len，不接受外来位数，也不提供 restart、重绑或底层可写位图。Dirty 与 Ready 消费式 reset，取消时携带原域及用途返回 Dirty；Ready 扫描取消保持全部标记。Producer/Checker 可共用低层实现，但各自建立私有标记，不能用 Producer 的完成位驱动 Checker。

Frontier 包装固定 LIFO，push 先核同源再核容量，pop 还原的位置只借域，可独立于前沿持有。空前沿、abandon 和全位覆盖均不证明整个遍历或几何检查完成。标记与安排的原子性由后继算法另证。

普通域/范围、单 bit、单次前沿为 O(1)，位图 reset/scan 为 O(ceil(m/8))、额外空间 O(1)，无新增 unsafe、动态申请或用户回调。错误沿用现有 Error，stage/input_index 不填伪上下文。

`traversal_control_cost<K,P,Q>` 逐项对应 RBF04 §6 的布局符号及六条路径，全部转换/求和/常数乘法受检。当前具名组合实得 C04=1752、E04=3416 字节，另逐笔计四块完整容量；E04 是 `E03B<u8> + E03B<u64> + C04`，不代表完整栈、进程或 16 GiB 准入。

RBF04已在具名范围完成独立CP4；原“等待核证”是历史状态，不以该局部通过宣称全库正确。

## RBF05C2 全量u64标量属性

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 完整只读属性及真实来源适配 | src/property/view.rs、source.rs | 只借U64KeySource已有域和原值，不开放任意域加切片工厂 |
| 完整排列适配 | src/property/permutation.rs | 任意新到旧排列直接交既有check_permutation完整检查，无需再次排序 |
| 新版本迁移及有界步进 | src/property/migrate.rs、step.rs | 实际双域核对，拒绝同域，前缀满足a_new[j]=a_old[p[j]] |
| 具名控制费用 | src/property_cost | 完整H+max、旧排列受控保守子链、所有非主导项受检 |
| 必要验证 | src/property/contract.rs、src/property_cost/contract、tests/property_contract.rs | 256/257取消、独立u128逐链、手列迁移和反迁移、错域及预检保持 |
| 完整三owner闭环 | tests/property_support、tests/property_resource_contract.rs | inverse64→marks8→target64，完整规划/new/运行/seal及父帧保留 |

属性标量为位置无关精确u64，0/MAX为普通值，不解释为引用或缺省。读取先核实际域；迁移先观察取消、核映射实际双端及旧新不同、核容量，再清空输出并每步最多256项。预检错误保持原输出，开始后取消保留准确已完成前缀且不发布视图；重试完整重建。时间O(n)、算法额外空间O(1)，需完整n项输出，不申请、回调或引入unsafe。

成功视图只借真实新域与输出，不继续借旧源、order或inverse；活跃结果阻止输出写入及owner移动。结束视图后可复用输出，返回位置只借新域。迁移只形成完整只读候选，不证明业务载体选择、一般旁列初次关联、图属性或独立Checker资格。

本机C05C2=2831，其中scalar104、read288、排列适配2434、双域核对101、step2589、migrate2831；旧C05B=2290保持。完整外层H_plan905、H_run737、C_outer1642，`E=E03B<u64>+E03B<u8>+C03E<u64>+C03E<u8>+C05C2+C_outer=7623`。独立输入B64、三块完整容量32+1+32=65，高水位7752；最后target预算拒绝高水位7720，先归还真实块再退账并seal，pending=0、used=E。该费用不包含平台栈/spill或OS/CRT内部共享成本上界。

必要小组Debug/Release各12项通过，借用metadata五反例实际拒绝、同依赖正例编译/运行0；无变化旧全量矩阵未重跑。

## RBF05D 具名u64 schema低层成本投影

`U64SchemaSupportCosts`与`u64_schema_support_costs<V,E>`只由crate根导出；实现模块保持私有。记录的scalar/domain/layout/loan/two_buffer_cost_query分别覆盖具名整数及取消叶、两个实际Domain四链、u64 Layout三查询、u64 Loan三操作和旧双缓冲报价查询本身。准确边界见各字段rustdoc，不覆盖新父帧、申请/释放活动、owner、账目或完整入口；记录不是资源准入或认证凭据。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| Domain四链单一表达式 | src/u64_cost/domain.rs | 原Source及新支持投影共同引用，不改变Domain/Position行为 |
| 共用规划七项 | src/u64_cost/planning_leaves.rs | 原property_cost/planning.rs重导出同一实际函数/类型；query不加入新scalar |
| 完整capacity查询帧 | src/u64_cost/layout.rs | 保留两个usize操作数及完整返回，旧for_capacity/allocation_bytes不改 |
| 记录、实际输入及受检聚合 | src/schema_support_cost | 所有候选先受检，任一None拒绝完整投影；不饱和或改零 |
| 必要验证 | src/schema_support_cost/contract、tests/schema_support_contract.rs | 逐链独立u128、两个实际marker、实际聚合逐槽未知、受检合成及真实crate外const |

具名生产消费者须在const/inline const中组成最终费用，运行期仅读常量。Rust的const fn仍能在运行期调用，求值辅助表和帧不包含在返回报价内。每个新父帧独立增加H+max，多个同时存活对象不能重复挪用同一费用槽。查询为O(1)，无动态分配、unsafe、回调或全局状态。

本接口用于低层受控成本投影，适用域按用途和对象合同定义。

## RBF05A 整数键索引

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 实际键来源 | src/u64_source.rs | 私藏新Domain与只读键切片，按具体来源核位置 |
| 排序成功视图 | src/sorted_indices.rs | 仅完整排序形成，秩恢复为借source的原位置 |
| 稳定归并与步进 | src/stable_sort.rs、src/merge_cursor.rs | 双loan、等键取左，整轮完成后换角色，步进最多256项 |
| 完整二分查询 | src/u64_search.rs | lower/upper/equal_range，空视图也观察入口取消 |
| 最大等键组 | src/group_offsets.rs | 首0末n，空输入[0]，结果同时借视图与输出 |
| 精确前缀和 | src/prefix_offsets.rs | 每项先checked_add再写，MAX成功、溢出拒绝 |
| 受检叶操作 | src/u64_common.rs | 转换、n+1、实际切片读取及取消，无隐式申请 |
| 编译期控制成本 | src/u64_cost | 叶链/Loan/Source/算法/Layout/旧查询分别组成H+max，运行期仅读取泛型inline const结果 |
| 重要行为验证 | tests/u64_algorithm_contract.rs、src/u64_steps_contract.rs | 独立严格前驱秩oracle、边界、容量保持、确定性取消和重试 |
| 独立成本与资源组合 | src/u64_cost/contract、tests/u64_resource_contract.rs | 独立u128逐帧参考、非主导路径、三owner预算/拒绝/取消清理及H保持 |
| 扫描预检 | tests/u64_scan_preflight.rs | 分组保守n+1容量、空扫描入口取消和原前缀保持 |

设n为键数，归并时间O(n log n)，另需两个完整n项工作槽；查询O(log n)，分组及前缀扫描O(n)，扫描输出按n+1项预备。全部固定u64比较或受检加法，无用户比较器、标准sort、动态申请或新增unsafe。预检失败保留原槽；开始工作后取消/失败保留准确初始化前缀，不返回成功视图，重试重建。

来源不允许用外来域和任意同长旁列拼装。SortedIndices在外部不能构造或可写导出，视图寿命约束两个loan及source；它不签发业务关联或结构资格。实际借用反例已验证活跃视图禁止写工作槽/移动source，同loan双借用被拒绝，同依赖正例可在视图结束后复用工作槽并继续持有借source的位置。

`u64_index_control_cost<K>`依据实际完整类型逐帧受检组成C05，运行期不建项表或反向依赖Runtime。编译期辅助结构仅用于const求值，查询保留Option值、匹配值及完整返回/错误。独立测试用u128按参数/局部/返回/子帧重新建图，并分别核对较小子链，算术一致不能代替实际帧覆盖审查。

当前本机候选C05=1604，E05=2*E03B<u64>+C05=3348字节。已批准宿主形参和五种结果槽按完整实际类型计入；第二份E03B入口D覆盖helper的ledger引用，组合模块编译期核S(&ResourceLedger)<=S(ResourceLedger)。两份E03B的4W+2M覆盖三个owner、一个活动取得/释放和唯一顺序复用的申请结果槽，不将费用覆盖描述为物理复用。

真实三owner组合中两份5项索引槽各40字节、扫描槽6项48字节，独立keys/lengths借用B=64字节，总高水位3540字节。成功、预算前拒绝、部分取得后失败、取消后重试及prefix溢出均归还实际存储后退账，H保持。所有Layout和成本规划发生在ledger建立前，组表借用结束后才复用扫描槽。Memory仅将Layout捕获闭包改为显式match，并通过直接尺寸边界回归。

上述控制费用不代表完整平台栈、编译器spill、进程或OS/CRT内部共享成本上限。

## RBF05C1 一般关系结构

本接口用于低层受控成本投影，适用域按用途和对象合同定义。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 私有一般关系及双域查询 | src/relation/view.rs | 先核实际源域，返回位置只借实际目标域；出现顺序/重复保留 |
| 完整检查与两个有界步进 | src/relation/check.rs、offsets_step.rs、targets_step.rs | 首尾/长度/全部单调性与目标值；每步最多256项，无分配 |
| 取消与拒绝游标 | src/relation/contract.rs | 两段各256后确定性取消、游标保持、失败项不推进及完整重试 |
| 关系子链固定费用 | src/relation_cost | 完整H+max、非主导溢出传播，运行期仅读泛型inline const结果 |
| 独立逐链参考 | src/relation_cost/contract | u128按参数/局部/返回重建全部新链，逐项比较；前缀复用单一公式 |
| 结构与完整资源组合 | tests/relation_contract.rs、tests/relation_resource_contract.rs、tests/relation_support | 手列行序列/错域/边界；真实单owner、完整规划/new/运行/seal及外层保留帧 |

`check_relation_structure`依次观察入口取消，受检n+1和机器长度，再核offsets恰有n+1项、首0/末L、全部边界不降且不超过L、全部target<m。空行、重复、未覆盖目标和自关系均合法；结构失败为CandidateRejected、尺寸不可表示为RepresentationCapacityExceeded。时间O(n+L)、额外空间O(1)，不申请、回调或增加unsafe，所有输入只读。结构成功不证明来源业务真实、完整或允许删除。

`RelationView`没有公开拼装、重绑或可写导出入口。查询先核具体源域，错域ContractMismatch；出现号越界为IIV，不表示无关联。返回目标位置只借目标域，视图结束后两表和源域可以结束使用；目标位置不由此保留在旧关系内的成员资格。一次metadata小组实际拒绝两表写入及两域移动，同依赖正例验证两表复用、源域结束后继续持有目标位置及合法只读别名。

`relation_control_cost<S,T>`仅返回Index算法与规划子调用覆盖C05C1，不包含外层保留帧或完整入口额度。具名测试外层先规划、建立账目并取得一个offsets owner，再依次prefix/check/query，业务失败仍先退出owner后seal。规划/new失败为外层Err，封账后的业务失败为内层Err；seal失败IIV。外层预算可能先于取消失败，不代表未来公开PointSet入口。

当前本机C05C1=750、H_plan=720、H_run=410、C_outer=1130，完整组合`2E03B<u64>+C03E<u64>+C05C1+C_outer=4327`。独立两输入共B=64字节、offsets完整容量4个u64共32字节，实际高水位4423；正常/坏目标/取消/前缀溢出均归还实际块后退账并封闭，预算拒绝保持无活动块。E03B/C03E沿用共享入口单一来源，Index没有复制私有Book/Raw或新增Runtime生产依赖。

前缀费用由`u64_cost/algorithm.rs::prefix_cost`单一表达式供05A和关系查询共用；旧C05A=1604保持。上述费用不是平台栈/spill或OS/CRT内部共享成本上限，也不签发独立Checker资格。

## RBF05B 双域排列

借用取得的控制开销由主导路径计入。适用范围为固定规划和已有账目上的具名辅助操作，调用外层的完整控制链按其入口独立核算。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 私有排列表示与双向定位 | src/permutation/view.rs | p按新位置存旧位置，q按旧位置存新位置；查询先核对应具体域 |
| 完整双射检查与安全逆写 | src/permutation/check.rs | 等长、范围及首次标记后写q；逆表完整初始化，256项步进 |
| 确定性取消验证 | src/permutation/contract.rs | 257项段边界取消、游标保持、拒绝不推进和从头重试 |
| 真实排序适配 | src/sorted_indices.rs、src/u64_source.rs | 直接借真实source已有域与只读order，再完整检查；不绑定任意旁列 |
| 编译期具名控制成本 | src/permutation_cost | Bitmap、Loan填充、检查/适配/查询及固定规划/宿主的H+max |
| 独立宽整数参考 | src/permutation_cost/contract | 复用既有独立叶参考，按参数/局部/返回重建新链；分别比较非主导子链 |
| 行为与四owner组合 | tests/permutation_contract.rs、tests/permutation_resource_contract.rs | 独立原像搜索、错域/域长/容量、真实适配及清理高水位 |

`check_permutation`先取消，再核两域长度、p长度、逆表和位图容量；之后清零位图、完整初始化逆表并扫描p。重复或越界为CandidateRejected，域长度不等为ContractMismatch。预检失败保持工作前缀；开始后取消或拒绝不发布视图，重试完整重建。n个范围内互异位置是n元有限域上的双射，不把初始化零值当作存在逆像的证据。空集合法但仍观察取消，同一具体域可表示自同构。

`PermutationView`无外部拼装或可写导出入口，借住p/q和两域；标记借用不进入结果寿命。`to_old`返回值仅借旧域，`to_new`返回值仅借新域，原生借用阻止活跃视图期间写映射或移动对应来源。映射完成不证明真实新图、属性或业务版本已成立，独立Checker仍须从实际封存结构重算。

新查询`permutation_control_cost<K>`仅在inline const内计算；u8/u64的Loan及Layout分别使用实际完整类型。共享u64_cost公式只作crate内部可见性及类型化扩展，05A数值1604保持。当前本机C05B=2290，Cplan=952、Crun=2290；E=2E03B<u64>+2E03B<u8>+C05A+C05B=7382字节。每种T的首份M覆盖活动申请/释放链，第二份M独立覆盖调用方完整申请结果槽；不同时挪用一个M。两个E64的4W覆盖实际三个u64 owner，两个E8的4W覆盖实际一个u8 owner，冗余费用不增加真实存储。

成功宿主同时持有排序p/q、inverse、marks四owner；排序另一槽不能作为逆表。五项键输入B=40字节，三块u64各40字节、位图1字节，实测高水位7543字节；清理后pending=0、used=E且H保持。直接候选拒绝宿主只借实际order和一个自同构域，仍持有四owner，不制造SortedIndices或额外keys。两种调用分别核算B。预算反例是BudgetExceeded，未模拟System AllocationFailed。

## RBF06C0 位图检查支持报价

`u8_bitmap_check_support_costs()`在const内投影既有唯一计算，返回`U8BitmapCheckSupportCosts`的bytes、prepare、reset、mark、layout和two_buffer_cost_query。前四字段直接取完整BitmapCosts，Layout仅取`for_capacity::<u8>`与`allocation_bytes::<u8>`的max，最后字段复用旧查询执行式。先核完整Loan/Bitmap成功，再选字段；任何未知或受检失败都拒绝完整记录，非主导Layout的None也不例外。未选中项不因本次投影而免核，原05D五字段、06B写Loan及旧业务费用含义保持。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 可读报价记录 | src/bitmap_support_cost/record.rs | 六字段无owner、类型状态或认证权限 |
| 唯一式收集与聚合 | src/bitmap_support_cost/inputs.rs、aggregate.rs、query.rs | 固定u8、完整整体失败传播；const消费，无Runtime生产依赖 |
| 原参考复用 | src/permutation_cost/contract.rs、u64_cost/contract/leaves.rs、schema_support_cost/contract/reference.rs | u8 Loan/Bitmap与按真实T实例化Layout、旧query的独立u128参考 |
| 聚合及外部const验证 | src/bitmap_support_cost/contract.rs、tests/bitmap_support_contract.rs | 每Option未知、两Layout分别主导、上游整体失败及crate外六字段读取 |

该报价与Memory位图字节入口供后继树叶覆盖等候选评估，未声称06C已经使用位图，也不建立占位调用。Memory新增共享查询执行报价仍可供后继CSR实际消费者组合；每个新消费者须独立加入自己的完整父帧、同时存活存储及准入证据。六字段不包含test/all_marked/restart、DomainMarks或u8 Layout.capacity，运行期调用const fn的求值辅助成本同样不在字段报价内。原定义。

RBF09C：`src/permutation_cost/read.rs`提供to_old/to_new及两端绑定的唯一费用单式，algorithm完整查询回接同一to_old。`to_old_support.rs`提供Producer所需的最小const报价，完整Leaves及Domain四字段先成功，再投影真实新到旧读取；09B两字段只读来源保持独立完整门槛。此费用不赋予图域身份或业务资格。

## RBF09D 来源行消费者

`relation/view.rs`新增先源后目标的实际双域`check_domains`，零实体/零出现仍核身份；`total_target_count`按真实targets片长受检返回出现次数，保留重复。`relation_cost/read.rs`维护两个读取父，复用既有`permutation_cost/read.rs::ptr_eq`单源；algorithm/query保持完整旧支持门槛并将新增链纳入严格最大值。直接消费者为Graph Schema的两OriginsView。只窄复验新增读义务及两项受影响独立费用参考，不重旧关系矩阵。

## Source 账前静态支持

`u64_source_preflight_control_cost<K>() -> Option<u64>` 仅返回 Source 创建（显式包含完整标准 slice.len 链）、Source.len 及原 u64_index 薄查询执行的保守控制费用。具名消费者须在 const/inline const 中求值；运行期保留的最终 Option/匹配值由消费者自己的父帧计入，本函数的普通运行期计算辅助帧不在返回价内。

完整十一字段 Leaves、四字段 Domain 和十三字段 Source 必须先成功，才能投影 Source.new/len；未选中来源失败也拒绝。Source.new 沿用原单一公式，再受检加上标准 len 的三层完整支持；聚合与 Source.len、同一薄查询执行描述取严格最大值。任一未知、非主导未知或受检溢出返回 None，不饱和、不默认零。旧 C05 薄查询和新投影共用 query.rs 的同一执行描述；Property 的原查询保持独立。

| 职责 | 文件 | 消费者与边界 |
|---|---|---|
| 最小公开 const 数值出口与私有完整门槛 | src/u64_cost/preflight.rs | 最终入口的静态支持；不构造 Source、Domain 或资源/认证凭据 |
| 同一薄查询执行描述 | src/u64_cost/query.rs | 原 C05 与新投影共用；原运行期 body、完整旧门槛及费用数值保持 |
| 三层标准 len 描述 | src/u64_cost/preflight.rs | 分别计 ptr_metadata intrinsic、metadata 和 slice.len 的完整参数/局部/返回；不新增指针操作 |
| 逐项独立参考与实际拒绝接线 | src/u64_cost/contract/preflight.rs、preflight_gate.rs | 完整字段、三类 K、三层 len、未知/溢出；原 read=MAX 夹具改接实际私有入口 |
| crate 外真实 const 消费 | tests/source_preflight_support_contract.rs | 通过根导出在 const 中匹配并受检组合一个测试消费者父值 |

费用单位为字节，按每种实际完整类型受检取尺寸。K 仅有隐含 Sized，不增加 Copy、Clone、Default 或静态寿命约束。新支持不包含借入 keys、调用者长期对象、排序/扫描/position/read 的公开报价、动态存储、ledger、完整 E0、机器栈或平台内部共享成本，不改变来源身份及权限。
