#ifndef COSMOS_VIEWS_H
#define COSMOS_VIEWS_H

#define COSMOS_ABSENT UINT64_MAX

enum {
    COSMOS_KIND_POINT = 1,
    COSMOS_KIND_POINT_SET = 2,
    COSMOS_KIND_WIRE = 3,
    COSMOS_KIND_REGION = 4,
    COSMOS_KIND_ALGEBRAIC_REGION = 5,
    COSMOS_KIND_DISTANCE = 6,
    COSMOS_KIND_GRID = 7,
    COSMOS_KIND_CONTACT_CURVES = 8,
    COSMOS_KIND_ISOLATED_POINTS = 9,
    COSMOS_KIND_WIRE_ISOLATED_POINTS = 10,
    COSMOS_KIND_EROSION_CURVES = 11,
    COSMOS_KIND_EROSION_POINTS = 12,
    COSMOS_KIND_REGION_INTERSECTION = 13,
    COSMOS_KIND_WIRE_INTERSECTION = 14,
    COSMOS_KIND_INSET = 15,
    COSMOS_KIND_NEAREST = 16,
    COSMOS_KIND_PROJECTION = 17,
    COSMOS_KIND_MEASURE = 18,
    COSMOS_KIND_NETWORK = 19,
    COSMOS_KIND_REGION_PARTS = 20,
    COSMOS_KIND_DISK_CONTACTS = 21,
    COSMOS_KIND_ROUND_CLEARANCES = 22,
    COSMOS_KIND_MESH = 23,
    COSMOS_KIND_ALGEBRAIC_POINT = 24,
    COSMOS_KIND_ALGEBRAIC_SEGMENT = 25,
    COSMOS_KIND_OFFSET_DISTANCE = 26,
    COSMOS_KIND_ORDINARY_DISTANCE = 27,
    COSMOS_KIND_ROUND_TRACE = 28,
    COSMOS_KIND_ALGEBRAIC_INTERSECTION = 29,
    COSMOS_KIND_ROUND_BOOLEAN_TRACE = 30,
    COSMOS_KIND_ROUND_INTERSECTION_TRACE = 31,
    COSMOS_KIND_MIXED_CHAIN_TRACE = 32,
    COSMOS_KIND_COVERAGE_TRACE = 33,
    COSMOS_KIND_LOCATION_REPORT = 34,
    COSMOS_KIND_ROUND_BOUNDARY_REPORT = 35,
    COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION = 36,
    COSMOS_KIND_WIRE_VISIT_REPORT = 37,
    COSMOS_KIND_ALGEBRAIC_PROJECTION = 38,
    COSMOS_KIND_SCENE = 39
};

enum {
    COSMOS_SCALAR_RATIONAL = 0,
    COSMOS_SCALAR_QUADRATIC = 1,
    COSMOS_SCALAR_COMPACT_QUOTIENT = 2,
    COSMOS_SCALAR_COMPACT_SUM = 3,
    COSMOS_SCALAR_GENERAL = 4
};

enum {
    COSMOS_CONSTANT = 0,
    COSMOS_WEIGHT = 1,
    COSMOS_RADICAND = 2,
    COSMOS_DENOMINATOR = 3,
    COSMOS_SOURCE_ROOT = 4
};

enum {
    COSMOS_EXACT_FULL_CIRCLE = 1,
    COSMOS_LINE_RHS = 2,
    COSMOS_CARRIER_RADIUS = 4
};

enum {
    COSMOS_NODE_RATIONAL = 0,
    COSMOS_NODE_ADD = 1,
    COSMOS_NODE_SUB = 2,
    COSMOS_NODE_MUL = 3,
    COSMOS_NODE_SQRT = 4
};

typedef struct cosmos_shape {
    uint32_t kind;
    int32_t dimension;
    uint64_t points, edges, walks, components;
} cosmos_shape;

typedef struct cosmos_scalar {
    cosmos_handle owner;
    uint64_t row;
    uint32_t table, field;
} cosmos_scalar;

typedef struct cosmos_scalar_info {
    uint32_t form, source_roots;
    int32_t branch;
    uint32_t reserved;
} cosmos_scalar_info;

typedef struct cosmos_exact_edge {
    cosmos_scalar coordinates[4], carrier[3], radius;
    uint64_t points[2];
    uint64_t walk, next, left, right;
    uint32_t kind, flags;
} cosmos_exact_edge;

typedef struct cosmos_distance_pair {
    uint32_t roots[5][2];
    uint32_t nodes, reserved;
} cosmos_distance_pair;

typedef struct cosmos_distance_node {
    uint32_t kind, left, right, reserved;
    cosmos_scalar coefficient;
} cosmos_distance_node;

typedef struct cosmos_walk_info {
    uint64_t left, edges;
} cosmos_walk_info;

typedef struct cosmos_component_info {
    uint64_t members;
    uint32_t kind, reserved;
} cosmos_component_info;

enum {
    COSMOS_OPERAND_OBJECT = 0,
    COSMOS_OPERAND_POINT = 1,
    COSMOS_OPERAND_EDGE_END = 2,
    COSMOS_OPERAND_NEAREST_POINT = 3,
    COSMOS_OPERAND_NEAREST_ARC_END = 4,
    COSMOS_OPERAND_SUBINTERVAL_END = 5,
    COSMOS_OPERAND_SET = 6,
    COSMOS_OPERAND_BOUNDARY = 7
};

typedef struct cosmos_operand {
    cosmos_handle owner;
    uint64_t index, member;
    uint32_t kind, end;
} cosmos_operand;

typedef struct cosmos_offset_radius {
    uint32_t present, radius_nm;
} cosmos_offset_radius;

typedef struct cosmos_offset_coordinate {
    cosmos_scalar origin, toward;
    uint32_t radius_nm, reserved;
} cosmos_offset_coordinate;

typedef struct cosmos_offset_pair {
    cosmos_scalar source_squared;
    uint64_t radius_sum_nm;
    uint32_t separated, reserved;
    cosmos_offset_coordinate coordinates[4];
} cosmos_offset_pair;

enum {
    COSMOS_COMPONENT_EXTERIOR = 0,
    COSMOS_COMPONENT_INTERIOR = 1,
    COSMOS_COMPONENT_HOLE = 2
};

/*
 * dimension 是非空几何的最高维，空集与非几何对象报告 -1。
 * 精确坐标以 nm 计，边坐标按起点 x/y、终点 x/y 排列。直线载体为 ax+by+c=0，
 * 有 LINE_RHS 标志时为 ax+by=c。弧载体为圆心及平方半径，CARRIER_RADIUS 标记
 * 第三项为半径本身。radius 只在弧上有效。缺少原点号、游走或分量用 COSMOS_ABSENT。
 * 标量定位符按值复制，仅在 owner 仍存活时有效。scalar_words 把分子、正分母
 * 的低位字依序写入 words，符号和实际字数写入 out。NULL、0 仅询问所需长度。
 * RATIONAL 使用 CONSTANT[0]。QUADRATIC 是 CONSTANT[0]+branch*sqrt(RADICAND[0])。
 * COMPACT_QUOTIENT 是 CONSTANT[0]+WEIGHT[0]/sqrt(RADICAND[0])。
 * COMPACT_SUM 的两项为 WEIGHT[i]*sqrt(SOURCE_ROOT[i])，加 CONSTANT[0] 后
 * 除以 DENOMINATOR[0]。GENERAL 是 (A+B*sqrt(Delta))/D，四张系数表用掩码
 * 索引，置位 i 对应乘上 sqrt(SOURCE_ROOT[i])。根均取非负实根。
 * 距离 roots 的行依次为平方距、左点 x/y、右点 x/y，列为分子与正分母表达式。
 * 节点依拓扑顺序编号；缺少子节点的编号为 UINT32_MAX。仅有理节点有 coefficient。
 */
COSMOS_API cosmos_status cosmos_v1_shape(cosmos_context *ctx, cosmos_handle owner, cosmos_shape *out);
COSMOS_API cosmos_status cosmos_v1_exact_point(
    cosmos_context *ctx, cosmos_handle owner, uint64_t row, cosmos_scalar out[2]);
COSMOS_API cosmos_status cosmos_v1_exact_edge(
    cosmos_context *ctx, cosmos_handle owner, uint64_t row, cosmos_exact_edge *out);
COSMOS_API cosmos_status cosmos_v1_scalar_info(
    cosmos_context *ctx, cosmos_scalar location, cosmos_scalar_info *out);
COSMOS_API cosmos_status cosmos_v1_scalar_words(
    cosmos_context *ctx, cosmos_scalar location, uint32_t part, uint32_t index,
    uint32_t *words, uint32_t capacity, cosmos_rational *out);
COSMOS_API cosmos_status cosmos_v1_distance_pair(
    cosmos_context *ctx, cosmos_handle distance, cosmos_distance_pair *out);
COSMOS_API cosmos_status cosmos_v1_distance_node(
    cosmos_context *ctx, cosmos_handle distance, uint32_t index, cosmos_distance_node *out);

/*
 * OBJECT 选择整份闭几何；POINT 的 index 为原点行。EDGE_END 的 index 为
 * 解析边号。NEAREST_POINT 和 NEAREST_ARC_END 的 index 为查询行，member
 * 为该行对应见证号，整圆见证无端点。SUBINTERVAL_END 的 index 为线集或
 * 线网的边号，member 为子区间号。end 选起点 0 或终点 1。未用字段填 0。
 * 仅 distance_between 支持 SET 和 BOUNDARY。SET 选择 OBJECT 可量测的整份闭几何，
 * 还可选择整份点集、区域普通交、线交、真边界交报告及 take_parts 拆出的任一有效几何。
 * BOUNDARY 选择普通或代数区域的全部真实边界，包括孔壁，不含材料内部。
 * SET 和 BOUNDARY 的 index、member、end 均填 0。两侧均须有效。
 * 任一侧为空时成功写 0，
 * 非空闭集合相交时交付有效的零距句柄。失败时保留调用方的输出值。
 * 操作数仍须属当前上下文，得到按输入次序排列的独立点对结果。
 */
COSMOS_API cosmos_status cosmos_v1_distance_between(
    cosmos_context *ctx, cosmos_operand a, cosmos_operand b, cosmos_handle *out);

/* 普通源保留原共同二次域要求。点对的五个标量为平方距、左 x/y、右 x/y。
 * 此报告的 POINT 行 0 和 1 分别选左、右真点以参加 distance_between。
 * compare_distance 也接受此报告。 */
COSMOS_API cosmos_status cosmos_v1_distance_ordinary(
    cosmos_context *ctx, cosmos_operand a, cosmos_operand b, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_ordinary_pair(
    cosmos_context *ctx, cosmos_handle distance, cosmos_scalar out[5]);

/*
 * present=1 表示具有直接闭圆盘外扩资格，包括零半径和空源。
 * offset_distance 至少一侧为此类外扩，另一侧为此类外扩或普通闭几何。
 * 资格核验通过后，空操作数返回零句柄。compare_distance 也接受此报告。
 * separated=1 时，平方距为 (sqrt(source_squared)−radius_sum_nm)^2。
 * separated=0 时，平方距为 0。坐标依次为左 x/y、右 x/y，radius_nm=0 时
 * 直接读 origin，否则为 origin+radius_nm*(toward−origin)/sqrt(source_squared)。
 */
COSMOS_API cosmos_status cosmos_v1_offset_radius(
    cosmos_context *ctx, cosmos_handle region, cosmos_offset_radius *out);
COSMOS_API cosmos_status cosmos_v1_offset_distance(
    cosmos_context *ctx, cosmos_operand a, cosmos_operand b, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_offset_pair(
    cosmos_context *ctx, cosmos_handle distance, cosmos_offset_pair *out);

/* 普通精确区域的冻结游走及分量。内部成员为游走号，孔及外部成员为边号。
 * 每批最多 COSMOS_MAX_GRID_BATCH，first 与 count 按对应目录长度校验。 */
COSMOS_API cosmos_status cosmos_v1_walk_info(
    cosmos_context *ctx, cosmos_handle region, uint64_t index, cosmos_walk_info *out);
COSMOS_API cosmos_status cosmos_v1_walk_edges(
    cosmos_context *ctx, cosmos_handle region, uint64_t index, uint64_t first, uint32_t count, uint64_t *out);
COSMOS_API cosmos_status cosmos_v1_component_info(
    cosmos_context *ctx, cosmos_handle region, uint64_t index, cosmos_component_info *out);
COSMOS_API cosmos_status cosmos_v1_component_members(
    cosmos_context *ctx, cosmos_handle region, uint64_t index, uint64_t first, uint32_t count, uint64_t *out);

/* (x,y) 为格号，不是纳米坐标。命中含同一真点的重复出现。first=0、count=0
 * 仅查询总数，out 可为空。total 必须非空。N 为导出点数，时间 O(log N + count)。 */
COSMOS_API cosmos_status cosmos_v1_grid_points_at(
    cosmos_context *ctx, cosmos_handle grid, int64_t x, int64_t y, uint64_t first,
    uint32_t count, uint64_t *out, uint64_t *total);

#endif
