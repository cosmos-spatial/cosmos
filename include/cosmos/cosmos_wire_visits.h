#ifndef COSMOS_WIRE_VISITS_H
#define COSMOS_WIRE_VISITS_H

/* 通过 cosmos.h 引入。所有编号均从零开始，在同一份报告内解释。 */
typedef struct cosmos_wire_visit_summary {
    uint64_t sources, visits, wire_edges, rows;
    uint64_t pieces, interiors, closed, holes;
} cosmos_wire_visit_summary;

typedef struct cosmos_wire_visit_range {
    uint64_t first, count;
} cosmos_wire_visit_range;

typedef struct cosmos_wire_visit {
    cosmos_scalar coordinates[4], carrier[3];
    cosmos_component_location middle, endpoints[2];
    uint64_t source, row, wire_edge, subinterval, piece;
    uint32_t kind, reversed, material_on_left, reserved;
} cosmos_wire_visit;

/* 输入一份线集和同系普通或代数区域。结果 COSMOS_KIND_WIRE_VISIT_REPORT 自持，
 * 输入可释放。空线保留分量目录，空材料的经过均在无界外部。shape 只标识种类。
 * 读取无需空槽，预取消仍可用。失败保持输出，越界返回 COSMOS_RANGE。 */
COSMOS_API cosmos_status cosmos_v1_trace_wire_visits(
    cosmos_context *ctx, cosmos_handle wire, cosmos_handle region, cosmos_handle *out);
/* sources 是线集的展平来源数。visits 计实际经过，rows 计按来源切口划分的规范行。
 * 重走可以共用同一规范行。pieces 是材料规范片数。逐片归属用 location_piece 读取。 */
COSMOS_API cosmos_status cosmos_v1_wire_visit_summary(
    cosmos_context *ctx, cosmos_handle report, cosmos_wire_visit_summary *out);
COSMOS_API cosmos_status cosmos_v1_wire_visit_range(
    cosmos_context *ctx, cosmos_handle report, uint64_t source, cosmos_wire_visit_range *out);
/* i 是全局经过号，属于某来源的 [first,first+count)。坐标为行进方向的起终点 x,y。
 * 载体依次为直线 a,b,c 或圆心 x,y 和平方半径。kind 给实际弧向。标量随报告失效。
 * reversed 相对规范线边，反向为 1。middle 表示去掉两端的开段，端点各有独立归属。
 * 开段沿材料边界时，piece 为唯一原片号，material_on_left 表示沿本次行进材料在左。
 * 其余情况分别为 COSMOS_ABSENT 和 0。辅助切口不一定改变开部归属。 */
COSMOS_API cosmos_status cosmos_v1_wire_visit(
    cosmos_context *ctx, cosmos_handle report, uint64_t i, cosmos_wire_visit *out);
/* end 为起点 0 或终点 1。按 endpoints[end].piece_count 逐项读严格递增的原片号。 */
COSMOS_API cosmos_status cosmos_v1_wire_visit_hit(
    cosmos_context *ctx, cosmos_handle report, uint64_t i, uint32_t end, uint64_t hit, uint64_t *out);

/* 按开段归属选择实际经过。反向和重走均计正长，不在来源之间添加连接线。 */
typedef uint32_t cosmos_wire_length_scope;
enum {
    COSMOS_VISITS_ALL = 0,
    COSMOS_VISITS_INTERIOR = 1,
    COSMOS_VISITS_BOUNDARY = 2,
    COSMOS_VISITS_COMPLEMENT = 3,
    COSMOS_VISITS_MATERIAL = 4,
    COSMOS_VISITS_INTERIOR_COMPONENT = 5,
    COSMOS_VISITS_CLOSED_COMPONENT = 6,
    COSMOS_VISITS_COMPLEMENT_COMPONENT = 7
};

/* 量测本报告全局经过号 [first,first+count)。scope 前五项的 component 必须为 0。
 * 后三项用本报告的开内部、闭材料或补集编号，补集 0 为无界外部，正数为孔。
 * 仅接触孤点的长度为零。空范围仍核编号。无效模式或未用字段非零 BAD_ARGUMENT，
 * 经过或分量越界 RANGE。结果为独立 COSMOS_KIND_MEASURE，按 COSMOS_NANOMETRE 读取
 * measure_words 的上下界，宽度至多 2^-width_bits nm。失败保留输出和报告。 */
COSMOS_API cosmos_status cosmos_v1_measure_wire_visits(
    cosmos_context *ctx, cosmos_handle report, uint64_t first, uint64_t count,
    cosmos_wire_length_scope scope, uint64_t component, uint32_t width_bits, cosmos_handle *out);

/* 轮廓声明的开闭独立于端点坐标。来源与经过均为全局连续范围。 */
typedef struct cosmos_wire_visit_contour {
    uint64_t first_source, source_count, first_visit, visit_count;
    uint32_t closure, reserved;
} cosmos_wire_visit_contour;

typedef uint32_t cosmos_wire_transition;
enum {
    COSMOS_WIRE_START = 0,
    COSMOS_WIRE_END = 1,
    COSMOS_WIRE_CONTINUE = 2,
    COSMOS_WIRE_ENTER = 3,
    COSMOS_WIRE_EXIT = 4,
    COSMOS_WIRE_BEGIN_BOUNDARY = 5,
    COSMOS_WIRE_FOLLOW_BOUNDARY = 6,
    COSMOS_WIRE_END_BOUNDARY = 7,
    COSMOS_WIRE_INTERIOR_CONTACT = 8,
    COSMOS_WIRE_INTERIOR_CHANGE = 9,
    COSMOS_WIRE_COMPLEMENT_CONTACT = 10,
    COSMOS_WIRE_COMPLEMENT_CHANGE = 11
};

typedef struct cosmos_wire_visit_junction {
    uint64_t incoming, outgoing;
    cosmos_wire_transition transition;
    uint32_t reserved;
} cosmos_wire_visit_junction;

COSMOS_API cosmos_status cosmos_v1_wire_visit_contour_count(
    cosmos_context *ctx, cosmos_handle report, uint64_t *out);
/* closure 为 COSMOS_CONTOUR_OPEN 或 COSMOS_CONTOUR_CLOSED。闭合接缝不重复计行。 */
COSMOS_API cosmos_status cosmos_v1_wire_visit_contour(
    cosmos_context *ctx, cosmos_handle report, uint64_t contour, cosmos_wire_visit_contour *out);
/* 查询全局经过 i 的起点 0 或终点 1。incoming、outgoing 为实际相邻的经过号，
 * 开放起点缺入行，开放终点缺出行，缺项为 COSMOS_ABSENT。只有声明闭合的轮廓首尾接续。
 * BEGIN、FOLLOW、END_BOUNDARY 区分开始、持续和结束共边。接点在边界且两侧
 * 都是开内部或都是补集时，CONTACT 表示同一分量，CHANGE 表示切换分量。
 * 接点的位置与全部原边用 wire_visit 及 wire_visit_hit 按同一经过和端号读取。 */
COSMOS_API cosmos_status cosmos_v1_wire_visit_junction(
    cosmos_context *ctx, cosmos_handle report, uint64_t i, uint32_t end, cosmos_wire_visit_junction *out);

/* 单条原轮廓按行进顺序的极大连续部分。条件同时作用于接点和开段。
 * 使用 measure_wire_visits 的 scope 和 component。只在声明闭合时回接首尾。
 * 含原起点的项排第一，其余按首次遇到的顺序。编号属于同一报告、轮廓与条件。 */
typedef uint32_t cosmos_wire_run_kind;
enum {
    COSMOS_WIRE_RUN_POINT = 0,
    COSMOS_WIRE_RUN_SPAN = 1,
    COSMOS_WIRE_RUN_CYCLE = 2
};

/* POINT 用 point_visit 全局经过号和 point_end 标记一个接点，优先取出行起点 0，
 * 仅开放末端取入行终点 1。其余类型 point_visit 为 COSMOS_ABSENT，point_end 为 0。
 * SPAN 的 first 非空，跨缝后还有正长经过才有 second。两范围均按全局经过号读取。
 * start_included、end_included 指示两端是否包含，取 0 或 1。其余类型两位均为 0。
 * CYCLE 的 first 覆盖完整闭合轮廓，若仅缺一个接点仍为 SPAN。未用范围均为 {0,0}。 */
typedef struct cosmos_wire_run {
    cosmos_wire_visit_range first, second;
    uint64_t point_visit;
    cosmos_wire_run_kind kind;
    uint32_t point_end, start_included, end_included;
} cosmos_wire_run;

/* 起点、开部、终点各自所属的项号。未入选为 COSMOS_ABSENT。 */
typedef struct cosmos_wire_run_membership {
    uint64_t start, span, end;
} cosmos_wire_run_membership;

/* 以下三个函数均执行计算，含查数量，预取消返回 COSMOS_CANCELLED。
 * 两个批量入口无需空槽。out=NULL 且 capacity=0 时仅写 count。否则 capacity 以记录为单位，
 * 输出数组与 count 互不重叠。容量不足返回 COSMOS_RANGE。失败时所有输出不变。 */
COSMOS_API cosmos_status cosmos_v1_wire_runs(
    cosmos_context *ctx, cosmos_handle report, uint64_t contour, cosmos_wire_length_scope scope,
    uint64_t component, cosmos_wire_run *out, uint64_t capacity, uint64_t *count);
/* 按本轮廓的经过次序返回 visit_count 项。偏移 i 对应 first_visit+i，即使没有连续部分
 * 也为每行返回一条记录。每个有效编号对应同条件下 wire_runs 数组的下标。 */
COSMOS_API cosmos_status cosmos_v1_wire_run_memberships(
    cosmos_context *ctx, cosmos_handle report, uint64_t contour, cosmos_wire_length_scope scope,
    uint64_t component, cosmos_wire_run_membership *out, uint64_t capacity, uint64_t *count);
/* 从报告重建目录量测第 index 项，越界 RANGE。孤点精确为零，跨缝按两段总和验宽。
 * 成功返回可独立读取的 COSMOS_KIND_MEASURE，区间宽度至多 2^-width_bits nm。 */
COSMOS_API cosmos_status cosmos_v1_measure_wire_run(
    cosmos_context *ctx, cosmos_handle report, uint64_t contour, cosmos_wire_length_scope scope,
    uint64_t component, uint64_t index, uint32_t width_bits, cosmos_handle *out);

#endif
