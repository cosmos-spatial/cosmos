#ifndef COSMOS_H
#define COSMOS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Windows x64 / MSVC，默认结构体对齐。 */
#define COSMOS_API __declspec(dllimport)
#define COSMOS_ABI_VERSION UINT32_C(1)
#define COSMOS_MAX_OBJECTS UINT32_C(4096)
#define COSMOS_MAX_FRAGMENTS UINT32_C(1048576)
#define COSMOS_MAX_RATIONAL_WORDS UINT32_C(20)
#define COSMOS_MAX_EXACT_WORDS (COSMOS_MAX_FRAGMENTS * UINT32_C(14) * COSMOS_MAX_RATIONAL_WORDS)
#define COSMOS_MAX_GRID_BATCH UINT32_C(65536)
#define COSMOS_MAX_POINTS UINT32_C(10000000)
#define COSMOS_MAX_POINT_READ UINT32_C(65536)

typedef struct cosmos_context cosmos_context;
typedef struct cosmos_cancel cosmos_cancel;
typedef uint64_t cosmos_handle;
typedef uint32_t cosmos_status;

enum {
    COSMOS_OK = 0,
    COSMOS_BAD_ARGUMENT = 1,
    COSMOS_COORDINATE_OUT_OF_RANGE = 2,
    COSMOS_LIMIT = 3,
    COSMOS_BUDGET = 4,
    COSMOS_ALLOCATION_FAILED = 5,
    COSMOS_GEOMETRY_REJECTED = 6,
    COSMOS_BAD_HANDLE = 7,
    COSMOS_RANGE = 8,
    COSMOS_INTERNAL_ERROR = 9,
    COSMOS_PANIC = 10,
    COSMOS_CONTEXT_FAILED = 11,
    COSMOS_CANCELLED = 12
};

enum {
    COSMOS_SEGMENT = 0,
    COSMOS_ARC_CCW = 1,
    COSMOS_ARC_CW = 2
};

enum {
    COSMOS_CONTOUR_OPEN = 0,
    COSMOS_CONTOUR_CLOSED = 1
};

enum {
    COSMOS_FILL_EVEN_ODD = 0,
    COSMOS_FILL_NON_ZERO = 1
};

enum {
    COSMOS_GRID_MERGED = 1,
    COSMOS_GRID_COLLAPSED = 1,
    COSMOS_GRID_FULL_CIRCLE = 2,
    COSMOS_GRID_CIRCLE_COMPATIBLE = 4
};

typedef struct cosmos_point {
    int32_t x;
    int32_t y;
} cosmos_point;

typedef struct cosmos_point64 {
    int64_t x;
    int64_t y;
} cosmos_point64;

typedef struct cosmos_fragment {
    cosmos_point start;
    cosmos_point end;
    cosmos_point center; /* 线段忽略此字段。 */
    uint32_t kind;
} cosmos_fragment;

typedef struct cosmos_contour {
    uint32_t first;
    uint32_t count;
} cosmos_contour;

typedef struct cosmos_rational {
    int32_t sign;
    uint32_t numerator_words;
    uint32_t denominator_words;
} cosmos_rational;

typedef struct cosmos_rational_value {
    cosmos_rational number;
    uint32_t numerator[COSMOS_MAX_RATIONAL_WORDS];
    uint32_t denominator[COSMOS_MAX_RATIONAL_WORDS];
} cosmos_rational_value;

enum {
    COSMOS_RATIONAL_ADD = 0,
    COSMOS_RATIONAL_SUB = 1,
    COSMOS_RATIONAL_MUL = 2,
    COSMOS_RATIONAL_DIV = 3
};

typedef struct cosmos_exact_fragment {
    cosmos_rational carrier[3];
    cosmos_rational start[2];
    cosmos_rational end[2];
    uint32_t kind;
} cosmos_exact_fragment;

typedef struct cosmos_exact_contour {
    uint32_t first;
    uint32_t count;
    uint32_t closure;
} cosmos_exact_contour;

#include "cosmos_views.h"
#include "cosmos_query.h"
#include "cosmos_scene.h"
#include "cosmos_algebraic_projection.h"
#include "cosmos_advanced.h"

typedef struct cosmos_grid {
    int64_t origin_x_nm;
    int64_t origin_y_nm;
    uint32_t pitch_nm;
    uint32_t reserved; /* 填 0。 */
} cosmos_grid;

typedef struct cosmos_grid_counts {
    uint64_t points;
    uint64_t edges;
} cosmos_grid_counts;

typedef struct cosmos_grid_point {
    int64_t x;
    int64_t y;
    uint64_t exact_point; /* 当前导出中同一真点的首次出现编号。 */
    uint64_t source; /* 原区域的点号。 */
    uint32_t flags;
    uint32_t reserved;
} cosmos_grid_point;

typedef struct cosmos_grid_edge {
    uint64_t start;
    uint64_t end;
    int64_t center_x;
    int64_t center_y;
    int64_t radius;
    uint64_t walk;
    uint64_t next;
    uint64_t left;
    uint64_t right;
    uint32_t kind;
    uint32_t flags;
} cosmos_grid_edge;

/*
 * 同一上下文的所有调用须在创建它的线程上按顺序完成，禁止重入。
 * 仅传入本 DLL 成功打开且尚未关闭的上下文。关闭归还上下文及其全部对象。
 * 句柄属于当前上下文且有类型，释放后即失效。成功生成的对象可独立释放。
 *
 * 指针传入后至返回须持续有效。每个输入数组指向单一分配中的对齐、
 * 已初始化、同期只读的完整记录，输入数组之间不交叠。round_clearances、
 * round_boolean、round_intersection_all、trace_round_boolean、trace_round_intersection、
 * minkowski 和 rational_calc 按各自说明允许左右两侧共享只读输入。
 * 输出在同一分配中可写且对齐，不与输入、上下文
 * 或其他访问交叠。长度为 0 的数组允许 NULL。
 * 输入在返回后即可复用。非成功状态保持输出原值。COSMOS_PANIC 后仅能关闭。
 */
COSMOS_API uint32_t cosmos_v1_version(void);
COSMOS_API cosmos_status cosmos_v1_open(cosmos_context **out);
COSMOS_API cosmos_status cosmos_v1_close(cosmos_context *ctx);
COSMOS_API cosmos_status cosmos_v1_release(cosmos_context *ctx, cosmos_handle object);

/*
 * 取消源可绑定到多个上下文。请求可跨线程并发且幂等；关闭须由调用者
 * 与使用同一 C 源指针的请求和绑定同步。关闭源之后，已绑定的上下文仍
 * 持有状态。绑定 NULL 解除关联，切换状态须绑定另一来源。无复位操作。
 *
 * 计算在校验上下文后、业务输入前检查取消，并在提交输出前作最终裁决。
 * 已确定的失败保留原状态码。取消保持 C 输出原值；请求返回不保证计算
 * 停止，也不授予释放计算输入的权利。无固定观察时延。
 * face 重建有界面、part 复制并核对分件，两者都观察取消。已发布结果的
 * 读取、所有权移交（take_*）、释放和关闭上下文继续执行。读取仍受
 * 各入口的范围、批量与工作集约束，完成时限随实际读取成本而定。
 */
COSMOS_API cosmos_status cosmos_v1_cancel_open(cosmos_cancel **out);
COSMOS_API cosmos_status cosmos_v1_cancel_request(const cosmos_cancel *source);
COSMOS_API cosmos_status cosmos_v1_cancel_close(cosmos_cancel *source);
COSMOS_API cosmos_status cosmos_v1_set_cancel(cosmos_context *ctx, cosmos_cancel *source);

/*
 * 对两个规范有理数执行精确四则，无上下文、句柄或动态申请。
 * 分子、分母幅值分别低位字在前，未使用尾字清零。各幅值至多 20 字。
 * 左右可以指向同一只读对象。输出须独占，并与两个输入分离。
 * 操作码、非规范输入或除零错误返回 BAD_ARGUMENT。超出幅值容量返回 LIMIT。
 * 成功返回规范结果，任何失败保持完整输出原值。并发调用使用各自的输出。
 */
COSMOS_API cosmos_status cosmos_v1_rational_calc(
    uint32_t operation, const cosmos_rational_value *left,
    const cosmos_rational_value *right, cosmos_rational_value *out);

/*
 * 单点与点集使用整纳米 P0 坐标。点集排序后去重，按 x 后 y 的顺序批读。
 * 点集允许空输入。points 从 first 开始读 count 点，first 从零开始。
 */
COSMOS_API cosmos_status cosmos_v1_point(cosmos_context *ctx, cosmos_point point, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_point_set(
    cosmos_context *ctx, const cosmos_point *points, uint32_t count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_point_set64(
    cosmos_context *ctx, const cosmos_point64 *points, uint32_t count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_points(
    cosmos_context *ctx, cosmos_handle points, uint64_t first, uint32_t count, cosmos_point *out);

/*
 * 坐标为整纳米，每轴范围 ±1,000,000,000 nm。矩形两轴均须严格升序。
 * 轮廓范围按序无空洞地分割片段，闭合且连贯，材料在左。空批次产生空区域。
 * 圆弧两端须相异且与圆心等距，方向确定扫掠。整圆用至少两段同向弧表示。
 */
COSMOS_API cosmos_status cosmos_v1_rectangle(
    cosmos_context *ctx, cosmos_point lower, cosmos_point upper, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_region(
    cosmos_context *ctx, const cosmos_fragment *fragments, uint32_t fragment_count,
    const cosmos_contour *contours, uint32_t contour_count, cosmos_handle *out);
/* 线集轮廓显式声明开闭。fill 的闭轮廓以给定绕数规则填充，允许自交和重绕。 */
COSMOS_API cosmos_status cosmos_v1_wire(
    cosmos_context *ctx, const cosmos_fragment *fragments, uint32_t fragment_count,
    const cosmos_exact_contour *contours, uint32_t contour_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_fill(
    cosmos_context *ctx, const cosmos_fragment *fragments, uint32_t fragment_count,
    const cosmos_contour *contours, uint32_t contour_count, uint32_t rule, cosmos_handle *out);

/*
 * 精确坐标单位为纳米，每轴范围 ±1,000,000,000 nm。线段载体为 ax+by+c=0，
 * 弧载体为圆心 (h,k) 与平方半径 r²。按片段顺序读取载体 (a,b,c) 或 (h,k,r²)、
 * 起点 (x,y)、终点 (x,y)。各数的分子幅值后接分母幅值，均按低位字在前排列。
 * 全部幅值逐一分割 words，无余字。sign 取 -1、0、1，分母为正，幅值最高字
 * 非零且分数互素。零以空分子和单字 1 的分母表示。每幅值至多 20 字。
 * 轮廓按序分割全部片段。各段非零且精确相接，声明 CLOSED 时亦核验首尾相接。
 * 造面要求 CLOSED 且材料在左，整圆至少两弧。支撑可用 OPEN 或 CLOSED，
 * 每条片段均包含端点。空批次生成对应空对象。返回的对象独立持有精确几何。
 */
COSMOS_API cosmos_status cosmos_v1_region_exact(
    cosmos_context *ctx, const cosmos_exact_fragment *fragments, uint32_t fragment_count,
    const cosmos_exact_contour *contours, uint32_t contour_count,
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_wire_exact(
    cosmos_context *ctx, const cosmos_exact_fragment *fragments, uint32_t fragment_count,
    const cosmos_exact_contour *contours, uint32_t contour_count,
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

/*
 * 从已给定的精确解析曲线构造对象。kind 使用 COSMOS_KIND_WIRE 或 COSMOS_KIND_REGION。
 * 端点每轴仍在 ±1,000,000,000 nm 闭区间。直线和圆的载体系数（含弧心）
 * 使用规范有理容量，端点坐标域不裁剪载体参数。载体及端点须精确相容。
 * 字表、片段、轮廓方向和开闭、上下文及输出遵守对应的 wire_exact 或 region_exact 合同。
 * 提供弧的确切圆心和平方半径。入口不解释或修正圆心提示。
 */
COSMOS_API cosmos_status cosmos_v1_from_curves(
    cosmos_context *ctx, uint32_t kind, const cosmos_exact_fragment *fragments, uint32_t fragment_count,
    const cosmos_exact_contour *contours, uint32_t contour_count,
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

/*
 * 点集与点集按点成员运算，线集与线集保留一维正则支撑。
 * 区域与区域执行二维正则布尔。含代数区域时返回代数区域。
 * 线集与区域相交（两序）或从左侧线集扣除区域，返回一维正则支撑。
 * 普通区域对应 COSMOS_KIND_WIRE，代数区域对应 COSMOS_KIND_EROSION_CURVES。
 * 交保留边界共段，差保留切口端点，孤立切点不产生曲段，也不从差中挖去。
 * 同类同帧闭投影只支持 union、intersection，返回同类独立投影。相接时并集合并，交集保留单点。
 * 帧不符即使为空也返回 COSMOS_BAD_ARGUMENT。投影的差和异或返回 COSMOS_BAD_HANDLE。
 */
COSMOS_API cosmos_status cosmos_v1_union(
    cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_intersection(
    cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_difference(
    cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_xor(
    cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle *out);

/*
 * 点集缓冲返回普通区域，线集缓冲返回代数区域。零半径产生空面积。
 * 按直径缓冲时奇数直径精确保留半纳米半径。
 * 普通区域 offset 与 inset 返回代数区域。inset 只保留二维面积。
 * as_region 尝试无损降域。若实际边界超出普通区域的表示域，成功写零句柄。
 */
COSMOS_API cosmos_status cosmos_v1_buffer(
    cosmos_context *ctx, cosmos_handle source, uint32_t radius_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_buffer_diameter(
    cosmos_context *ctx, cosmos_handle source, uint32_t diameter_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_offset(
    cosmos_context *ctx, cosmos_handle region, uint32_t radius_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_inset(
    cosmos_context *ctx, cosmos_handle region, uint32_t radius_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_as_region(
    cosmos_context *ctx, cosmos_handle algebraic_region, cosmos_handle *out);

/*
 * 两区域普通交保留面、面外接触曲段及孤点。任一区域为代数区域时返回
 * COSMOS_KIND_ALGEBRAIC_INTERSECTION，分项依次为
 * COSMOS_KIND_ALGEBRAIC_REGION、COSMOS_KIND_EROSION_CURVES、COSMOS_KIND_EROSION_POINTS。
 * 线集可与线集、普通或代数区域求普通交，保留共同曲段及曲段以外的孤点。
 * 线集与代数区域的普通交及 intersect_boundaries 均返回 COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION，
 * take_parts 依次交付 0、COSMOS_KIND_EROSION_CURVES 和 COSMOS_KIND_EROSION_POINTS。
 * 线线、线与普通区域、两普通区域的普通交报告使用 project。
 * 代数普通交、真边界交与完整内缩报告使用 project_algebraic。
 * 各种交报告与完整内缩报告均可作 distance_between 的 SET 操作数。
 * measure 求面积或长度前须先取相应分项。
 * take_parts 按二维、一维、零维一次转移所有权。
 * 已定义但为空的分量仍获得有效句柄。线集普通交的二维分量缺省为零句柄。
 * 成功移交使父句柄失效。失败保持父句柄及所有输出。
 */
COSMOS_API cosmos_status cosmos_v1_intersection_all(
    cosmos_context *ctx, cosmos_handle left, cosmos_handle right, cosmos_handle *out);
/* 取两区域真边界的交集，或线集与区域真边界的交集（两序）。
 * 区域可为普通或代数，包含外缘、孔壁和岛边。非零共段以外的公共点单列。 */
COSMOS_API cosmos_status cosmos_v1_intersect_boundaries(
    cosmos_context *ctx, cosmos_handle left, cosmos_handle right, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_inset_all(
    cosmos_context *ctx, cosmos_handle source, uint32_t radius_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_take_parts(cosmos_context *ctx, cosmos_handle report, cosmos_handle out[3]);

/*
 * 两侧各可使用单点、普通或代数区域及线集。类型均有效且有一侧为空时成功返回 0 句柄。
 * 接触和重叠产生有效的零距离句柄。
 */
COSMOS_API cosmos_status cosmos_v1_distance(
    cosmos_context *ctx, cosmos_handle a, cosmos_handle b, cosmos_handle *out);
/* 每侧用点号选择已发布点，或以 COSMOS_ABSENT 表示整对象。 */
COSMOS_API cosmos_status cosmos_v1_distance_at(
    cosmos_context *ctx, cosmos_handle a, uint64_t a_point, cosmos_handle b, uint64_t b_point, cosmos_handle *out);
/* 比较距离与整纳米阈值，分别写 -1（小于）、0（等于）或 1（大于）。 */
COSMOS_API cosmos_status cosmos_v1_compare_distance(
    cosmos_context *ctx, cosmos_handle distance, uint64_t threshold_nm, int32_t *out);

/*
 * pitch_nm 须为正。点、圆心及半径用相对指定原点与格距的格号表示，
 * 半格舍入到偶数。边首尾引用当前导出的点，next 引用后继边，walk、left、
 * right 分别保留所属游走和左右分量编号。圆弧须有 CIRCLE_COMPATIBLE
 * 才能按格圆绘制，COLLAPSED 表示不同的真端点落入同一格。
 * 批读以 first 开始恰读 count 个记录，调用方提供对应的可写容量。
 */
COSMOS_API cosmos_status cosmos_v1_export_grid(
    cosmos_context *ctx, cosmos_handle region, cosmos_grid grid, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_grid_size(
    cosmos_context *ctx, cosmos_handle grid, cosmos_grid_counts *out);
COSMOS_API cosmos_status cosmos_v1_grid_points(
    cosmos_context *ctx, cosmos_handle grid, uint64_t first, uint32_t count, cosmos_grid_point *out);
COSMOS_API cosmos_status cosmos_v1_grid_edges(
    cosmos_context *ctx, cosmos_handle grid, uint64_t first, uint32_t count, cosmos_grid_edge *out);

#include "cosmos_projection.h"

#ifdef __cplusplus
}
#endif

#endif
