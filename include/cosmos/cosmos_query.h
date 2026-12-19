#ifndef COSMOS_QUERY_H
#define COSMOS_QUERY_H

typedef int32_t cosmos_dimension;
enum {
    COSMOS_DIM_EMPTY = -1,
    COSMOS_DIM_POINT = 0,
    COSMOS_DIM_CURVE = 1,
    COSMOS_DIM_AREA = 2
};

typedef uint8_t cosmos_location;
enum {
    COSMOS_INTERIOR = 0,
    COSMOS_BOUNDARY = 1,
    COSMOS_EXTERIOR = 2
};

/* 两个区域各自的内部、边界和外部两两相交。cells[左位置][右位置] 给出最高维度。
 * 位置沿用 COSMOS_INTERIOR、COSMOS_BOUNDARY、COSMOS_EXTERIOR。布尔值为 0 或 1。 */
typedef struct cosmos_region_relation {
    cosmos_dimension cells[3][3], intersection_dimension;
    uint32_t intersects, touches, covers, covered_by, contains_in_interior, same_set, overlaps;
} cosmos_region_relation;

/* 任意普通或代数区域配对。covers 允许贴边或右侧为空。contains_in_interior 要求右侧非空
 * 且完全在左侧开内部。overlaps 指有共同内部且互不覆盖。两空同集。失败保持整份输出。 */
COSMOS_API cosmos_status cosmos_v1_relate_regions(
    cosmos_context *ctx, cosmos_handle left, cosmos_handle right, cosmos_region_relation *out);

/*
 * 两个区域（普通或代数）或两个线集的闭交。非空即相交。两区域的非空低维交表示仅接触。
 * 线集的点交可以来自穿越或端部接触，原始轮廓查询可细分这些经过。
 */
COSMOS_API cosmos_status cosmos_v1_intersection_dimension(
    cosmos_context *ctx, cosmos_handle first, cosmos_handle second, cosmos_dimension *out);
/* 提取普通区域的自持线集，包括所有孔边界。 */
COSMOS_API cosmos_status cosmos_v1_boundary(cosmos_context *ctx, cosmos_handle region, cosmos_handle *out);
/* 单点及批量均支持普通与代数区域。批量按原序保留重复项，不占结果槽。
 * count 至多 COSMOS_MAX_POINTS，空批检查区域，失败保留整批输出。 */
COSMOS_API cosmos_status cosmos_v1_locate(
    cosmos_context *ctx, cosmos_handle region, cosmos_point point, cosmos_location *out);
COSMOS_API cosmos_status cosmos_v1_locate_batch(
    cosmos_context *ctx, cosmos_handle region, const cosmos_point *points, uint32_t count, cosmos_location *out);
#include "cosmos_locations.h"

/*
 * 每条原直边轮廓隐式首尾相接，相邻顶点不同。目录连续分割全部顶点。
 * 显式采用 COSMOS_FILL_EVEN_ODD 或 COSMOS_FILL_NON_ZERO。允许自交和回折。
 * 几何按原输入决定，查询结果按原序写入 count 个位置。空查询仍核验轮廓。
 */
COSMOS_API cosmos_status cosmos_v1_locate_contours(
    cosmos_context *ctx, const cosmos_point *vertices, uint32_t vertex_count,
    const cosmos_contour *contours, uint32_t contour_count, uint32_t fill_rule,
    const cosmos_point *points, uint32_t count, cosmos_location *out);

typedef uint32_t cosmos_relation_scope;
enum { COSMOS_SELF_RELATION = 0, COSMOS_CROSS_RELATION = 1 };
typedef uint32_t cosmos_relation_kind;
enum {
    COSMOS_NO_RELATION = 0,
    COSMOS_CROSSING = 1,
    COSMOS_CONTACT = 2,
    COSMOS_OVERLAP = 3
};
typedef uint32_t cosmos_passage_kind;
enum {
    COSMOS_NO_PASSAGE = 0,
    COSMOS_FRAGMENT_INTERIOR = 1,
    COSMOS_ORDERED_JOIN = 2,
    COSMOS_OPEN_START = 3,
    COSMOS_OPEN_END = 4,
    COSMOS_OVERLAP_SOURCE = 5
};

typedef struct cosmos_fragment_position {
    uint64_t contour, fragment;
} cosmos_fragment_position;

typedef struct cosmos_passage {
    cosmos_passage_kind kind;
    uint32_t reserved;
    cosmos_fragment_position fragments[2];
} cosmos_passage;

typedef struct cosmos_relation {
    cosmos_relation_kind kind;
    uint32_t reserved;
    cosmos_passage passages[2];
} cosmos_relation;

/*
 * 读取两次真实经过或两个重叠原片段。轮廓号和轮廓内片段号从零起算。
 * ORDERED_JOIN 的片段依次为前段和后段，包括闭合处的末段与首段。
 * 其他有效经过只用 fragments[0]。未用编号为 COSMOS_ABSENT。
 * 两次经过之间无顺序保证。无关系时两次经过均为 NO_PASSAGE。
 */
COSMOS_API cosmos_status cosmos_v1_contour_relation(
    cosmos_context *ctx, const cosmos_fragment *fragments, uint32_t fragment_count,
    const cosmos_exact_contour *contours, uint32_t contour_count, cosmos_relation_scope scope, cosmos_relation *out);

typedef uint32_t cosmos_nearest_target;
enum { COSMOS_NEAREST_MATERIAL = 0, COSMOS_NEAREST_BOUNDARY = 1 };

typedef struct cosmos_nearest_row {
    cosmos_point query;
    uint32_t has_material, reserved;
    cosmos_scalar squared_distance;
    uint64_t points, arcs;
} cosmos_nearest_row;

typedef struct cosmos_nearest_arc {
    cosmos_scalar endpoints[4];
    uint32_t full_circle, reserved;
} cosmos_nearest_arc;

/*
 * 按原查询次序签发普通区域的最近报告。空材料的 has_material 为零，
 * 无平方距或见证。材料内部查询在 MATERIAL 模式下返回零距和查询点。
 * 点为所有独立并列最近点。弧为所有最大闭弧，从起端沿逆时针到止端，
 * 圆心为 query，平方半径为 squared_distance，单位 nm²。整圆无端点。
 * 行和见证编号从零起算，全部标量在报告句柄释放前可用 scalar_words 读取。
 */
COSMOS_API cosmos_status cosmos_v1_nearest(
    cosmos_context *ctx, cosmos_handle region, const cosmos_point *points, uint32_t count,
    cosmos_nearest_target target, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_nearest_row(
    cosmos_context *ctx, cosmos_handle report, uint64_t row, cosmos_nearest_row *out);
COSMOS_API cosmos_status cosmos_v1_nearest_point(
    cosmos_context *ctx, cosmos_handle report, uint64_t row, uint32_t witness, cosmos_scalar out[2]);
COSMOS_API cosmos_status cosmos_v1_nearest_arc(
    cosmos_context *ctx, cosmos_handle report, uint64_t row, uint32_t witness, cosmos_nearest_arc *out);

typedef uint32_t cosmos_boolean_op;
enum { COSMOS_UNION = 0, COSMOS_INTERSECTION = 1, COSMOS_DIFFERENCE = 2, COSMOS_XOR = 3 };

typedef struct cosmos_region_step {
    cosmos_handle operand;
    cosmos_boolean_op operation;
    uint32_t reserved; /* 填 0。 */
} cosmos_region_step;

/* 重复操作数按逻辑出现次数计算。空并和空异或返回空区域，空交返回合同错误。 */
COSMOS_API cosmos_status cosmos_v1_boolean_many(
    cosmos_context *ctx, cosmos_boolean_op operation, const cosmos_handle *operands, uint32_t count, cosmos_handle *out);
/* 种子和每步均限定为普通区域。按指令次序执行，返回普通区域。空链保留种子几何。 */
COSMOS_API cosmos_status cosmos_v1_region_chain(
    cosmos_context *ctx, cosmos_handle seed, const cosmos_region_step *steps, uint32_t count, cosmos_handle *out);

/*
 * 种子和每步可分别是普通或代数区域，返回自持的代数区域。按原序做二维正则布尔，
 * DIFFERENCE 为当前材料减去右侧区域。重复句柄和空操作数各按所在位置参与。
 * count 至多 COSMOS_MAX_POINTS，空链可传 NULL，结果保留种子几何。reserved 必须为 0。
 * 只需一个空闲结果槽。失败时输入句柄继续有效，输出保持原值。
 */
COSMOS_API cosmos_status cosmos_v1_mixed_region_chain(
    cosmos_context *ctx, cosmos_handle seed, const cosmos_region_step *steps, uint32_t count, cosmos_handle *out);

/*
 * 有序混合链的成品边界。位置 0 为种子并入，位置 i+1 为 steps[i]。
 * 每一侧分别统计覆盖该侧开面的输入位置数 depth，含种子和重复输入。
 * has_write 为 1 时，input 和 operation 是最后一次强制赋值的位置与操作。
 * 并入真写 1，交假或减真写 0。无赋值时 has_write、input、operation 均为 0，初值 0。
 * inverted 表示其后有效异或次数为奇数，无赋值时统计整条链。结果左侧为 1，右侧为 0。
 */
typedef struct cosmos_chain_side {
    uint32_t depth, has_write, input;
    cosmos_boolean_op operation;
    uint32_t inverted;
} cosmos_chain_side;

typedef struct cosmos_chain_span {
    cosmos_scalar coordinates[4]; /* 起点 x、y，终点 x、y */
    cosmos_scalar carrier[3];     /* 直线法向和偏移，或圆心和半径平方 */
    uint64_t walk, next, span_count, source_count;
    uint32_t kind, reserved;
    cosmos_chain_side left, right;
} cosmos_chain_span;

typedef struct cosmos_chain_source {
    uint32_t input;
    cosmos_boolean_op operation;
    uint32_t edge;     /* 此位置原区域的局部规范片号 */
    uint32_t reversed; /* 原片与成品有向子片反向为 1，同向为 0 */
} cosmos_chain_source;

/* 与 mixed_region_chain 同一输入合同。报告自持，shape 的 edges、walks 计成品规范片和游走。
 * 成功后原料可释放。空报告维度 -1，否则为 2。失败保持输出。 */
COSMOS_API cosmos_status cosmos_v1_trace_mixed_region_chain(
    cosmos_context *ctx, cosmos_handle seed, const cosmos_region_step *steps, uint32_t count, cosmos_handle *out);
/* 各编号从零开始。piece 为规范片，index 为片内正长子片，walk 和 next 属于规范片。
 * 标量随报告移交或释放失效。读越界返回 RANGE，出错不写回。 */
COSMOS_API cosmos_status cosmos_v1_mixed_chain_span(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, cosmos_chain_span *out);
/* 按位置严格递增列出与该子片正长共段的原边。仅端点相接不计。来源可与双侧赋值位置不同。 */
COSMOS_API cosmos_status cosmos_v1_mixed_chain_source(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, uint64_t source, cosmos_chain_source *out);
/* 需一个空槽。成功交付同份代数区域并使报告失效，失败保留报告和输出。预取消仍可读取和移交。 */
COSMOS_API cosmos_status cosmos_v1_take_mixed_region(
    cosmos_context *ctx, cosmos_handle report, cosmos_handle *out);

typedef uint32_t cosmos_coverage_rule;
enum { COSMOS_COVERAGE_AT_LEAST = 0, COSMOS_COVERAGE_EXACTLY = 1, COSMOS_COVERAGE_ODD = 2 };

/* 普通和代数区域可混合，按输入位置计覆盖层数。重复句柄重复计层。仅在边界相接不增加面积。
 * 选择至少 threshold 层、恰好 threshold 层或奇数层的开面，返回其并的闭包（代数区域）。
 * 前两种 threshold 须为正，奇数层须填 0。空族或阈值超过项数得到空区域。
 * count 至多 COSMOS_MAX_POINTS，空数组可传 NULL。失败时输入和输出保持不变。 */
COSMOS_API cosmos_status cosmos_v1_region_coverage(
    cosmos_context *ctx, const cosmos_handle *regions, uint32_t count,
    cosmos_coverage_rule rule, uint32_t threshold, cosmos_handle *out);

typedef struct cosmos_coverage_span {
    cosmos_scalar coordinates[4]; /* 起点 x、y，终点 x、y */
    cosmos_scalar carrier[3];     /* 法向与偏移，或圆心与半径平方 */
    uint64_t walk, next, span_count, source_count;
    uint32_t kind, reserved;
    uint32_t left_depth, right_depth; /* 沿成品方向左侧入选，右侧未选 */
} cosmos_coverage_span;

typedef struct cosmos_coverage_source {
    uint32_t input, edge, reversed; /* 输入位置、该输入的规范片号、原边方向是否与成品相反 */
} cosmos_coverage_source;

/* 参数同 region_coverage。报告自持成品与来源。shape 给出规范片数和游走数。
 * 所有编号从零开始，越界返回 RANGE，失败不写回。原料在构造后即可释放。 */
COSMOS_API cosmos_status cosmos_v1_trace_region_coverage(
    cosmos_context *ctx, const cosmos_handle *regions, uint32_t count,
    cosmos_coverage_rule rule, uint32_t threshold, cosmos_handle *out);
/* index 是 piece 内的正长子片号。walk、next 属于规范片。标量在报告移交或释放后失效。 */
COSMOS_API cosmos_status cosmos_v1_coverage_span(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, cosmos_coverage_span *out);
/* 按输入位置递增列出正长共段原边。仅端点相接的边不列入。 */
COSMOS_API cosmos_status cosmos_v1_coverage_source(
    cosmos_context *ctx, cosmos_handle report, uint64_t piece, uint64_t index, uint64_t source, cosmos_coverage_source *out);
/* 需一个空槽。成功交付同份代数区域并使报告失效，失败保留报告。预取消时仍可读取和移交。 */
COSMOS_API cosmos_status cosmos_v1_take_coverage_region(
    cosmos_context *ctx, cosmos_handle report, cosmos_handle *out);

typedef uint32_t cosmos_orientation;
enum { COSMOS_PRESERVE_ORIENTATION = 0, COSMOS_REVERSE_ORIENTATION = 1 };

/*
 * 四个规范有理数完整分割 words。每个分子幅值后接正分母，低位字在前，
 * 零用空分子和分母 1。按实际位长及预算准入。
 * transform 参数依次为 (a,b,tx,ty)，非零首列 (a,b)，ε 依旋向为 1 或 -1。
 * 线性矩阵为 ((a,-εb),(b,εa))，平移单位 nm。输出是自持的普通区域。
 * project 参数依次为 (ox,oy,dx,dy)，o 为纳米锚点，d 为非零方向。
 * 接受单点、点集、普通区域、线集、两个普通区域的交报告、线线与线集对普通区域的普通交报告，
 * 以及上述普通交拆出的各维句柄。报告整体投影取各维投影的并，保留报告所有权。
 * 不接受代数区域、含代数区域的交报告、真边界交报告、内缩报告及其分项。
 * 成功返回自持的闭参数区间集，Q=o+t d。
 * 相接或重叠的区间合并，保留独立单点与精确二次端点。失败不改写输出。
 */
COSMOS_API cosmos_status cosmos_v1_transform(
    cosmos_context *ctx, cosmos_handle region, cosmos_orientation orientation,
    const cosmos_rational values[4], const uint32_t *words, uint32_t word_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_project(
    cosmos_context *ctx, cosmos_handle shape, const cosmos_rational values[4],
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

/*
 * 用与 project 相同的四个规范有理数在同一直线上换帧，返回独立投影。
 * 接受普通投影和代数投影，保留原类型。
 * 可改变锚、方向及尺度。直线不重合时即使投影为空也返回 COSMOS_BAD_ARGUMENT。
 */
COSMOS_API cosmos_status cosmos_v1_projection_reframe(
    cosmos_context *ctx, cosmos_handle projection, const cosmos_rational values[4],
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

typedef struct cosmos_projection_info {
    uint64_t count;
    cosmos_scalar frame[4];
} cosmos_projection_info;

typedef struct cosmos_projection_interval {
    cosmos_scalar endpoints[2];
    uint32_t is_point, reserved;
} cosmos_projection_interval;

/* 概要兼容两类投影。projection_interval 仅读取普通投影，代数区间由专用入口读取。 */
COSMOS_API cosmos_status cosmos_v1_projection_info(
    cosmos_context *ctx, cosmos_handle projection, cosmos_projection_info *out);
COSMOS_API cosmos_status cosmos_v1_projection_interval(
    cosmos_context *ctx, cosmos_handle projection, uint64_t row, cosmos_projection_interval *out);

/*
 * 两个投影须在同一上下文且同类，锚和方向逐分量相等，允许同一句柄。
 * 帧不符即使为空也返回 COSMOS_BAD_ARGUMENT。失败保持输出原值。
 * 比较最小欧氏间距与整纳米限值。两者非空时 has_pair 为 1，
 * order 为 -1、0、1（小于、等于、大于）。任一为空时两个字段均为 0。
 */
typedef struct cosmos_projection_comparison {
    uint32_t has_pair;
    int32_t order;
} cosmos_projection_comparison;

COSMOS_API cosmos_status cosmos_v1_projection_compare_gap(
    cosmos_context *ctx, cosmos_handle left, cosmos_handle right,
    uint64_t limit_nm, cosmos_projection_comparison *out);

/*
 * 返回新的自持投影句柄。任一为空则给出同帧空投影，交叠取最小公共参数单点。
 * 分离时返回一条最短连接段，并列取较小端参数最小者。端点按参数递增，
 * 与输入次序无关。非空结果可用 measure 量取最小间距。
 */
COSMOS_API cosmos_status cosmos_v1_projection_closest_span(
    cosmos_context *ctx, cosmos_handle left, cosmos_handle right, cosmos_handle *out);

/*
 * 一份普通或代数投影上最小的正占用宽度或有界内部间隙。
 * 单点不计为正占用，但分隔两个间隙。长度是参数差乘方向模，单位为 nm。
 * first_index 是最早的原区间号或间隙号，从 0 开始。间隙 i 位于第 i、i+1 行之间。
 * tie_count 为所有同宽最小项的数量。order 为最小值相对 limit_nm 的 -1、0、1。
 * 无适用项时四字段全为 0。保留位恒为 0。失败保持输出，不创建新句柄。
 */
enum { COSMOS_WIDTH_OCCUPIED = 0, COSMOS_WIDTH_INTERNAL_GAP = 1 };
typedef struct cosmos_projection_minimum {
    uint64_t first_index, tie_count;
    int32_t order;
    uint32_t reserved;
} cosmos_projection_minimum;

COSMOS_API cosmos_status cosmos_v1_projection_compare_minimum_width(
    cosmos_context *ctx, cosmos_handle owner, uint32_t kind, uint64_t limit_nm,
    cosmos_projection_minimum *out);

typedef uint32_t cosmos_measure_unit;
enum { COSMOS_NANOMETRE = 1, COSMOS_SQUARE_NANOMETRE = 2 };

typedef struct cosmos_measure_interval {
    uint64_t fraction_bits;
    uint32_t lower_words, upper_words, requested_width_bits;
    cosmos_measure_unit unit;
} cosmos_measure_interval;

/*
 * COSMOS_KIND_REGION、COSMOS_KIND_ALGEBRAIC_REGION 返回面积和含孔的边界长。
 * COSMOS_KIND_WIRE、COSMOS_KIND_CONTACT_CURVES、COSMOS_KIND_EROSION_CURVES
 * 只返回支撑总长，读取面积返回 COSMOS_RANGE。整份交集或内缩报告须先 take_parts。
 * 普通投影与代数投影只返回平面中投影占用的总长，重叠计一次，间隙和单点不计长。
 * 每个区间宽度至多 2^-width_bits。COSMOS_KIND_MEASURE 结果可在源释放后读取。
 * measure_words 写出下界与上界的实际非负分子字，均低位字在前，空幅值表示零。
 * 两端共同乘以 2^-fraction_bits。words 为 NULL 且 capacity 为 0 时只读取概要。
 */
COSMOS_API cosmos_status cosmos_v1_measure(
    cosmos_context *ctx, cosmos_handle shape, uint32_t width_bits, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_measure_words(
    cosmos_context *ctx, cosmos_handle measure, cosmos_measure_unit unit,
    uint32_t *words, uint32_t capacity, cosmos_measure_interval *out);

/* 已签发最近报告的原查询行数，含无材料行。 */
COSMOS_API cosmos_status cosmos_v1_nearest_count(cosmos_context *ctx, cosmos_handle report, uint64_t *out);

#endif
