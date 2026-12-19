# COSMOS C ABI v1

把 `cosmos.h` 加入头文件搜索路径，链接 `cosmos.dll.lib`，运行时把 `cosmos.dll` 放在可执行文件旁。产物目标为 Windows x64 / MSVC。编译以下示例使用 `cl /std:c11 /utf-8 example.c cosmos.dll.lib`。

`cosmos_v1_rational_calc` 接收并交付规范有理值，分子和分母各至多 20 个低位在前的 32 位字。四则在固定栈暂存上完成，其中每个中间结果及四则暂存槽各 41 字。输入可在同一次调用中重复，输出须分离。调用不占上下文槽，结果超出 20 字或发生除零时保留调用方原有输出。

`cosmos_v1_from_curves` 从已给定的解析载体和有理端点发布开闭线支撑或严格定向区域。端点仍须落在每轴 ±1 m 内。载体系数（包括解析弧心）按有理容量、精确相容性和拓扑前件核验。原 `cosmos_v1_region_exact`、`cosmos_v1_wire_exact` 的圆心物理范围仍为每轴 ±1 m。

```c
#include "cosmos.h"

int main(void) {
    cosmos_context *ctx;
    cosmos_handle a, b, result;
    if (cosmos_v1_open(&ctx) != COSMOS_OK) return 1;

    if (cosmos_v1_rectangle(ctx, (cosmos_point){0, 0}, (cosmos_point){10, 10}, &a) ||
        cosmos_v1_rectangle(ctx, (cosmos_point){5, 0}, (cosmos_point){15, 10}, &b) ||
        cosmos_v1_union(ctx, a, b, &result) ||
        cosmos_v1_release(ctx, result)) {
        cosmos_v1_close(ctx);
        return 1;
    }
    return cosmos_v1_close(ctx) != COSMOS_OK;
}
```

坐标和距离以纳米为单位。`point_set`、`point_set64`、`region` 和 `wire` 接受整数。`region_exact` 和 `wire_exact` 接受以 32 位小端字保存的有理载体及端点。严格造面的轮廓按顺序闭合，材料在左。`fill` 支持奇偶和非零绕数规则。

平台可以用 `rational_calc` 计算规范有理数，再用 `from_curves` 提交已恢复的解析载体。此入口检查每轴 ±1 m 的端点，圆心按精确载体系数核验。`region_exact` 和 `wire_exact` 对直接提交的圆心也执行 ±1 m 检查。

`union`、`intersection`、`difference`、`xor` 按操作数支持域执行精确运算。`buffer` 和 `buffer_diameter` 支持点集与线集，直径为奇数时仍保留半纳米半径。`offset` 和 `inset` 返回可继续参与布尔和净距的代数区域。`as_region` 返回 `0` 表示当前边界无法无损转换为普通区域。

净距输出 `0` 句柄表示存在空操作数。接触时获得可与阈值 0 精确比较的有效距离句柄。网格采用显式纳米原点及格距，输出整格号，圆弧和端点量化标记见头文件。

| 需要读取的内容 | 调用入口 |
|---|---|
| 几何种类、最高维和记录数 | `shape` |
| 精确顶点、解析边及系数 | `exact_point`、`exact_edge`、`scalar_info`、`scalar_words` |
| 普通交、真边界交和完整内缩的各维结果 | `intersection_all`、`intersect_boundaries`、`inset_all`、`take_parts` |
| 精确净距、选择端点和有序点对 | `distance`、`distance_between`、`compare_distance`、`distance_pair`、`distance_node` |
| 可再次作为点输入的普通最近点对 | `distance_ordinary`、`ordinary_pair` |
| 直接圆盘外扩的资格和源根量测 | `offset_radius`、`offset_distance`、`offset_pair` |
| 关系、点定位和全部最近见证 | `relate_regions`、`intersection_dimension`、`contour_relation`、`locate_batch`、`locate_components`、`nearest` |
| 多输入区域运算与变换 | `boolean_many`、`region_chain`、`mixed_region_chain`、`transform` |
| 按覆盖层数选面与边界来源 | `region_coverage`、`trace_region_coverage`、`coverage_span`、`coverage_source`、`take_coverage_region` |
| 有序链成品边与两侧赋值 | `trace_mixed_region_chain`、`mixed_chain_span`、`mixed_chain_source`、`take_mixed_region` |
| 精确投影、投影间距与有证面积、长度 | `project`、`project_algebraic`、`projection_reframe`、`projection_compare_gap`、`projection_closest_span`、`measure` |
| 有向线面经过、原始来源和端点命中 | `trace_wire_visits`、`wire_visit_summary`、`wire_visit_range`、`wire_visit`、`wire_visit_hit`、`location_piece` |
| [轮廓开闭和有向接点](../../scripts/bridge/wire-junction.c) | `wire_visit_contour_count`、`wire_visit_contour`、`wire_visit_junction` |
| 按经过范围与材料归属累计长度 | `measure_wire_visits`、`measure_words` |
| [原轮廓连续行程、反查和单项长度](../../scripts/bridge/wire-runs.c) | `wire_runs`、`wire_run_memberships`、`measure_wire_run` |
| 精确游走与分量 | `walk_info`、`walk_edges`、`component_info`、`component_members` |
| 线网、组面与分割 | `network`、`face`、`polygonize`、`split`、`part` |
| 圆盘、异宽线弧材料与圆端直段批量 | `round_union`、`disk_union`、`disk_contacts`、`compare_round`、`round_clearances`、`round_boundary_gaps` |
| 三角网、集合和及凸专用运算 | `delaunay`、`constrained_delaunay`、`minkowski`、`convex_offset`、`convex_inset` |
| 平台显示 | `display_edges`、`display_pair` |
| 限距内全部真边与首尾归属 | `trace_round_boundary`、`round_boundary_summary`、`round_boundary_row`、`round_boundary_hit` |
| 两批异宽材料的正则布尔及完整普通交 | `round_boolean`、`round_intersection_all` |
| 单批成品边界来源 | `trace_round_union`、`round_trace_span`、`round_trace_sources` |
| 双批成品边界来源与方向 | `trace_round_boolean`、`round_boolean_span`、`round_boolean_sources` |
| 从上述两类报告移交区域 | `take_round_region` |
| 两批普通交的余曲和孤点来源 | `trace_round_intersection`、`round_contact`、`round_contact_sources`、`take_round_intersection` |
| 平台网格、来源及同格点索引 | `export_grid`、`grid_info`、`grid_rows`、`grid_points_at` |

使用 `scalar_info` 确认表示，再用 `scalar_words` 读取每项分数的全部位。标量定位符随原对象失效。`take_parts` 成功后原报告失效，新句柄各自持有对应维度的结果。显示和网格供平台消费，精确句柄仍可用于后续计算。

每个上下文独占 4,096 个槽，同一线程串行操作。对象可提前释放，关闭回收同一上下文内所有在用对象。跨上下文、过期和类别错误的句柄返回 `COSMOS_BAD_HANDLE`。`COSMOS_LIMIT` 表示输入、表示或目录容量已达上限，`COSMOS_BUDGET` 表示受控工作集不足，`COSMOS_ALLOCATION_FAILED` 表示平台实际分配失败。非成功时输出保持原值。输入内存须满足头文件的有效范围、对齐和借用合同。

用 `cancel_open` 创建可选取消源，再用 `set_cancel` 绑定到上下文。其他线程可用 `cancel_request` 请求停止，也可将同一源显式绑定到多个独立上下文。已绑定引用可在 `cancel_close` 关闭源后继续存活。计算观察到取消时返回 `COSMOS_CANCELLED` 并保留原输出。已发布结果仍可读取、移交和释放。产生独立区域的 `face` 和 `part` 是可取消的计算。

圆端批量净距采用直中心段。约束三角化和 Minkowski 集合和采用含严格内孔的简单直边区域。线弧布尔、关系和净距使用其各自的解析几何合同。

Bridge 以申请容量和控制对象计量，使用 Windows 上 Rust `System` 的成对申请与释放。16 GiB 工作集计入同一上下文仍活的 Bridge 目录、载荷以及本次输入、转换、内核暂存和结果。同一物理载荷被多个句柄共享时计一次，最后一个持有者释放后归还额度。输入 C 数组计入实际借用范围。支持的运行环境为通常的 Windows x64 进程线程栈。

## 静态场景

用 [cosmos_scene.h](../../include/cosmos/cosmos_scene.h) 声明的 `cosmos_v1_query_scene` 提交带业务标识的普通和代数材料，按原号指定规则。对象表与规则表各至多 `COSMOS_MAX_POINTS` 项，两个只读区间和独占输出须互斥。相同几何句柄可以有不同业务标识。结果占一个场景槽。读取关联、规则及九格无需新槽，提取一组已记录的最近点对另占一个距离槽。读目录不受预取消影响，创建与提取观察取消。参见[五件材料的独立 C11 示例](../../scripts/bridge/scene.c)。

## 异宽圆端材料

`cosmos_v1_round_union` 接收一批点、非零直段、有向圆弧和整圆周。每个正直径图元贡献其支撑的闭圆盘邻域，整批只生成一次材料并集。空批与零径项的检查、行字段和整圆内孔见 [SDK 输入表](../../include/cosmos/README.md#整批构造异宽圆端材料)。返回自持的代数区域，不附带来源目录。参见 [C11 的造面、解析读回和区域裁剪](../../scripts/bridge/round-union.c)。

[两批输入直接布尔](../../include/cosmos/README.md#两批走线和焊盘直接做布尔)沿用同一行格式。按左右两批各自的并集选面，`round_intersection_all` 返回与两份代数区域求普通交相同种类的分维报告。每次只需一个结果槽，拆分时再预留三个槽。见 [C11 双批示例](../../scripts/bridge/round-batches.c)。

双批成品可[按左右批查原号与方向](../../include/cosmos/README.md#查找成品边上的两批来源)。成品以材料在左为正向。相对于这个方向，每个输入批的材料可在任一侧。读取接口需匹配报告类型，见 [C11 双批追溯](../../scripts/bridge/round-boolean-trace.c)。

需要追查仅共边或外切的图元时，按[余曲和孤点的来源](../../include/cosmos/README.md#追溯共边和孤点的原始图元)分别读取两列原号。该报告的 `edges`、`points` 只统计接触余部。用 `take_round_intersection` 取得完整普通交后再求距或拆分。见 [C11 接触示例](../../scripts/bridge/round-contact.c)。

单批需要来源时用 [成品边界追溯](../../include/cosmos/README.md#从成品边界查回焊盘和走线)。报告把原号绑定到规范边上的正长子片。标量只借自当前报告，移交后原号与切点目录销毁。不得将旧片号用于后续布尔的结果。见 [C11 的批读和移交](../../scripts/bridge/round-trace.c)。

## 正交投影与参数区间

`cosmos_v1_project` 将每个点 P 映射到 Q = O + t d，其中 t = ((P − O) · d)/(d · d)。锚 O 以纳米表示，方向 d 非零。按 `ox, oy, dx, dy` 输入四个规范有理数。调用只借用源句柄，投影成功后可释放或拆分原报告。参考[完整 C11 示例](../../include/cosmos/README.md#从共边普通交量取投影占用)。

| 输入句柄 | 直接投影 | 直接用 `measure` 求面积或长度 |
|---|---|---|
| 单点、整纳米点集 | 可以 | 不支持 |
| 普通区域、线集 | 可以 | 区域给面积和边界长，线集给支撑长 |
| 两普通区域、线线及线与普通区域的普通交报告 | 各维投影取并 | 先拆出所需分项 |
| 上述普通区域交和线交拆出的有效分项 | 可以，含孤点表 | 区域或曲段可测，孤点表不可测 |
| 代数区域，含已拆出的代数区域分项 | `project_algebraic` | 面积及边界长 |
| 含代数区域的交报告、真边界交与内缩报告、代数余曲及孤点表 | [`project_algebraic`](../../scripts/bridge/projection-parts.c) | 代数余曲可测，整体报告和孤点表不可测 |
| 凸内缩给出的独立代数点或闭线段 | [`project_algebraic`](../../include/cosmos/README.md#投影凸内缩的可行中心) | 不支持直接测量，可测投影的占用总长 |
| 已签发的直线投影 | 不支持再次投影 | 只给实际占用总长 |

`cosmos_v1_projection_info` 给出实际帧和区间数。普通投影按从零开始的序号用 `cosmos_v1_projection_interval` 读取递增的闭参数区间，相接或重叠者已合并。独立单点有 `is_point` 标记。帧和端点标量借自投影句柄。两个对象的投影相交不能据此认定原对象接触。

[代数投影](../../include/cosmos/README.md#读取代数投影的高次端点)由 `cosmos_v1_project_algebraic` 生成。用 `algebraic_projection_interval` 与 `algebraic_projection_node` 查阅高次端点，用 `algebraic_projection_compare` 或 `algebraic_projection_compare_integer` 精确判序。[C11 示例](../../scripts/bridge/algebraic-projection.c)覆盖原材料释放、反向换帧与端点读取。

[实际直线截面](../../include/cosmos/README.md#量取穿过圆孔的实际截面)使用 `cosmos_v1_section_on_line`。普通和代数区域都交付精确的代数参数集。直线穿过孔时仍可读到孔内的空隙，孤立相切保留单点。见 [C11 示例](../../scripts/bridge/line-section.c)。

[最小宽度判限](../../include/cosmos/README.md#定位最窄铜段和内部间隙)使用 `cosmos_v1_projection_compare_minimum_width` 读取普通或代数投影。输出为独立的内联记录，不占用新句柄。

[让普通走线和代数铜区共用投影](../../include/cosmos/README.md#让普通走线和代数铜区共用投影)使用 `cosmos_v1_projection_to_algebraic` 无损转换普通投影。新句柄独立持有代数投影，原句柄仍可读取。见 [C11 示例](../../scripts/bridge/projection-lift.c)。

[统一投影帧并合并占用](../../include/cosmos/README.md#统一投影帧并合并占用)使用 `cosmos_v1_projection_reframe` 显式改变同一直线的参数化。两份同类同帧投影可直接参与 `union` 和 `intersection`。只有端点相接也保留为交集单点，不支持差和异或。见 [C11 示例](../../scripts/bridge/projection-sets.c)。

[投影净距与最近段](../../include/cosmos/README.md#判断两个投影之间的净距)要求两个投影的锚和方向逐分量相等。即使直线相同，方向只差一个比例也须先统一帧。比较可在槽已满时调用。最近段另占一个槽，可在输入释放后独立读取。相交时取最小公共参数，分离而并列时取较小端参数最小的一段。交换输入不改变选择，反转参数方向可能改变并列选择。完整用法见 [C11 实例](../../scripts/bridge/projection-gap.c)。

## 面积、边界长与占用总长

`cosmos_v1_measure` 接受普通区域或代数区域，结果含面积和全部边界长。传入线集、普通交接触曲段或代数余曲时，结果只含支撑总长。投影句柄给出 Σ(b − a)‖d‖ 纳米，每个非退化参数区间 [a,b] 只计一次。空投影和纯孤点均返回精确零。普通交或内缩报告先用 `cosmos_v1_take_parts` 取得分项，按需测量二维项或一维项。仅有孤点时，一维空集的长度为零。零维项和整份报告不能直接用于这个入口。

结果句柄的种类是 `COSMOS_KIND_MEASURE`，可在释放源几何后用 `cosmos_v1_measure_words` 读取。长度单位用 `COSMOS_NANOMETRE`，面积用 `COSMOS_SQUARE_NANOMETRE`，只含长度的结果请求面积返回 `COSMOS_RANGE`。先用空指针和零容量读概要，再按上下界的总字数提供缓冲。各分子乘以 `2^-fraction_bits` 得到界值，区间宽度至多为相应单位的 `2^-width_bits`。使用配套头文件与 DLL。

自持经过报告的[指定行程计长](../../scripts/bridge/wire-visit-length.c)使用 `cosmos_v1_measure_wire_visits`。范围按实际经过号给定，材料归属取自同一报告，重复经过分别计长。结果只提供纳米长度。直接对线集调用 `measure` 则只计算去重支撑。

## 量测点集、普通交与内缩分项

`cosmos_v1_distance_between` 的两侧都可以用 `COSMOS_OPERAND_SET`，也可以与已有的单点、边端或整对象选择器混用。`index`、`member` 和 `end` 均填 0。使用含该选择器的头文件与配套 DLL。

```c
cosmos_operand left = {sites, 0, 0, COSMOS_OPERAND_SET, 0};
cosmos_operand right = {intersection, 0, 0, COSMOS_OPERAND_SET, 0};
cosmos_handle pair = 0;
cosmos_status status = cosmos_v1_distance_between(ctx, left, right, &pair);
```

[有序混合布尔链](../../scripts/bridge/mixed-chain.c)按指令次序处理普通和代数区域，只发布一份代数区域。`region_chain` 限定普通区域，返回普通区域。[成品追溯](../../scripts/bridge/mixed-trace.c)分别读取正长共段来源和两侧最后一次强制赋值。

[按覆盖层数选面](../../scripts/bridge/coverage.c)接受混合区域，按位置计层，成品子片可读双侧层数和正长共段来源。

[九格空间关系](../../scripts/bridge/region-relation.c)与闭交维度接受普通和代数区域任意配对，结果直接写入调用方存储。

区域普通交允许普通与代数区域任意配对。至少一侧为代数区域时，报告种类为 `COSMOS_KIND_ALGEBRAIC_INTERSECTION`，整集距离包含面外的共边与孤点。参见 [C11 混合维度示例](../../scripts/bridge/algebraic-intersection.c)。

这里的 `sites` 是点集句柄，`intersection` 是 `cosmos_v1_intersection_all` 返回的普通交报告。完整报告中的所有维度共同参与。也可选 `OBJECT` 已支持的几何、完整内缩或 `take_parts` 移交出的任一有效分项。线线、线与普通区域的普通交移交线集。线与代数区域的普通交及 `intersect_boundaries` 都移交解析曲段和孤点表，需两个空槽。参见[线面求交](../../scripts/bridge/algebraic-wire.c)。移交后父句柄失效。线交缺省的二维句柄 0 不能作为输入。

两侧都须有效。成功后 `pair == 0` 表示至少一侧为空。接触或包含会得到有效的零距句柄，仍可调用 `cosmos_v1_compare_distance`。释放输入后距离结果仍有效，用完以 `cosmos_v1_release` 释放。失败保持输出不变。`distance`、`distance_at` 和 `COSMOS_OPERAND_OBJECT` 沿用各自的输入范围。普通数域和外扩专用量测不接受 `SET`。

## 定位孔与材料分量

[线面经过报告](../../include/cosmos/README.md#按走线原方向读取铜区和孔壁)按实际来源顺序保留开段和两端归属。报告独占同次核验后移入的曲段及目录，输入可立即释放。表 21 的标量按完整经过号和字段重借，进入相反方向时端点次序相反。只读和释放不占新槽，预取消仍可读。见 [C11 往返和孔壁示例](../../scripts/bridge/wire-visits.c)。

[连续行程](../../include/cosmos/README.md#按原轮廓找出每段连续行程)按报告、轮廓及材料条件计算。`wire_runs` 与 `wire_run_memberships` 都在本次调用中生成临时目录，批量取值和查数量均观察取消，无需空槽。`measure_wire_run` 需要一个结果槽，按单项整体控制长度区间宽度。

普通和代数区域都可用 `locate_batch` 直接取三态，不占结果槽。需要区分无界外部和孔时，用 [`locate_components`](../../scripts/bridge/component-locations.c) 建立独立报告。报告按原序保留点位、边界命中片号及逐片分量目录，释放输入后仍可读取。编号只在本报告内有效，报告不包含几何。重复点逐项保留。取消后仍可读取、释放已发布报告。

[`select_region_at_points`](../../scripts/bridge/seed-selection.c) 在原区域上直接按点选取开分量闭包、闭材料或孔，亦可保留原材料并填入指定孔。仅取闭材料允许边界点。指定填孔的空批保持原材料，全填模式不接收点。交付独立代数区域。定位报告不能代替原区域。

## 量到区域边界的距离

[`round_boundary_gaps`](../../scripts/bridge/round-boundary-gaps.c) 对普通或代数目标直接接收与 `round_union` 同格式的异宽输入。按原序分别输出整体包覆类型和最小边界间距，完整形状包含槽身和两端。无点对、整数确值、严格开区间和超限各有专用码。限值为整纳米，含等号。空批仍检查目标，成功无需结果槽，失败保留整批输出。[径向余量示例](../../include/cosmos/README.md#检查孔盘和走线的包覆与间距)

[`trace_round_boundary`](../../scripts/bridge/round-boundary-report.c) 返回自持的限距原片报告，按原序和行内位置查片号、两侧分量、最小间距及进入位。每个原片在同一行仅列一次。整个报告可直接用四个定位读取函数查询支撑端点和原片归属。限值为零时保留全部相遇原片。报告不保存几何，用完需 `release`。

`COSMOS_OPERAND_BOUNDARY` 供 `cosmos_v1_distance_between` 的任意一侧使用。它选择普通区域或代数区域的全部真实边界，包括孔壁和岛边。其余三个字段填 0。以下示例中 `region` 是区域句柄，`wire` 是线集句柄。

```c
cosmos_operand wall = {region, 0, 0, COSMOS_OPERAND_BOUNDARY, 0};
cosmos_operand path = {wire, 0, 0, COSMOS_OPERAND_OBJECT, 0};
cosmos_handle pair = 0;
cosmos_status status = cosmos_v1_distance_between(ctx, path, wall, &pair);
```

线集完全位于材料内部时，到边界可以有正距离。选择 `OBJECT` 或 `SET` 量到该材料时距离为零。交报告或内缩报告如需单独量其面积边界，先用 `cosmos_v1_take_parts` 取得有效的区域句柄。空集、取消、失败输出与点对释放规则同上。普通数域和外扩专用量测不接收 `BOUNDARY`。请配套使用包含此常量的头文件和 DLL。

## 构建和分发

在项目根目录运行 `scripts/bridge/verify.ps1` 可生成 Debug 与 Release 产物，运行独立 C11 消费者并校验导出表。当前头文件与 DLL 配套提供 165 个 v1 符号。分发时配套复制完整的 [include 目录](../../include/cosmos)、导入库及 DLL。应用从 `cosmos.h` 引入公开声明。产物与原始命令日志保存在 `out/bridge/verify`。
