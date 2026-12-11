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

/*
 * 同维普通区域或线集的闭交。非空即相交。两个普通区域的非空低维交表示仅接触。
 * 线集的点交可以来自穿越或端部接触，原始轮廓查询可细分这些经过。
 */
COSMOS_API cosmos_status cosmos_v1_intersection_dimension(
    cosmos_context *ctx, cosmos_handle first, cosmos_handle second, cosmos_dimension *out);
/* 提取普通区域的自持线集，包括所有孔边界。 */
COSMOS_API cosmos_status cosmos_v1_boundary(cosmos_context *ctx, cosmos_handle region, cosmos_handle *out);
/* 单点支持普通与代数区域。普通区域批量输出与查询一一对应，保留重复。 */
COSMOS_API cosmos_status cosmos_v1_locate(
    cosmos_context *ctx, cosmos_handle region, cosmos_point point, cosmos_location *out);
COSMOS_API cosmos_status cosmos_v1_locate_batch(
    cosmos_context *ctx, cosmos_handle region, const cosmos_point *points, uint32_t count, cosmos_location *out);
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
/* 依次用当前材料与右操作数进行步骤中的布尔运算。空链返回与种子相同的几何。 */
COSMOS_API cosmos_status cosmos_v1_region_chain(
    cosmos_context *ctx, cosmos_handle seed, const cosmos_region_step *steps, uint32_t count, cosmos_handle *out);

typedef uint32_t cosmos_orientation;
enum { COSMOS_PRESERVE_ORIENTATION = 0, COSMOS_REVERSE_ORIENTATION = 1 };

/*
 * 四个规范有理数完整分割 words。每个分子幅值后接正分母，低位字在前，
 * 零用空分子和分母 1。按实际位长及预算准入。
 * transform 参数依次为 (a,b,tx,ty)，非零首列 (a,b)，ε 依旋向为 1 或 -1。
 * 线性矩阵为 ((a,-εb),(b,εa))，平移单位 nm。输出是自持的普通区域。
 * project 参数依次为 (ox,oy,dx,dy)，o 为纳米锚点，d 为非零方向。接受普通区域和线集。
 * 返回 Q=o+t d 的闭参数区间，保留孤点及精确二次端点。
 */
COSMOS_API cosmos_status cosmos_v1_transform(
    cosmos_context *ctx, cosmos_handle region, cosmos_orientation orientation,
    const cosmos_rational values[4], const uint32_t *words, uint32_t word_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_project(
    cosmos_context *ctx, cosmos_handle shape, const cosmos_rational values[4],
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

typedef struct cosmos_projection_info {
    uint64_t count;
    cosmos_scalar frame[4];
} cosmos_projection_info;

typedef struct cosmos_projection_interval {
    cosmos_scalar endpoints[2];
    uint32_t is_point, reserved;
} cosmos_projection_interval;

COSMOS_API cosmos_status cosmos_v1_projection_info(
    cosmos_context *ctx, cosmos_handle projection, cosmos_projection_info *out);
COSMOS_API cosmos_status cosmos_v1_projection_interval(
    cosmos_context *ctx, cosmos_handle projection, uint64_t row, cosmos_projection_interval *out);

typedef uint32_t cosmos_measure_unit;
enum { COSMOS_NANOMETRE = 1, COSMOS_SQUARE_NANOMETRE = 2 };

typedef struct cosmos_measure_interval {
    uint64_t fraction_bits;
    uint32_t lower_words, upper_words, requested_width_bits;
    cosmos_measure_unit unit;
} cosmos_measure_interval;

/*
 * 区域返回面积和含孔的边界长，线集返回支撑总长。宽度至多 2^-width_bits。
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
