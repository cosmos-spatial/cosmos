#ifndef COSMOS_ROUND_BOUNDARY_H
#define COSMOS_ROUND_BOUNDARY_H

/* 通过 cosmos.h 引入。保留位均输出 0。 */
typedef struct cosmos_round_boundary_summary {
    uint64_t count;
    uint32_t limit_nm, reserved;
} cosmos_round_boundary_summary;

typedef struct cosmos_round_boundary_row {
    uint64_t hit_count;
    uint32_t placement, reserved;
} cosmos_round_boundary_row;

typedef struct cosmos_round_boundary_hit {
    uint64_t piece, interior, closed, complement;
    uint32_t gap_kind, lower_nm, enters_interior, reserved;
} cosmos_round_boundary_hit;

/* 支撑输入同 round_union。每项独立对照普通或代数目标的全部真边，含孔壁和岛边。
 * 非空数组为单一分配内完整初始化的 count 项只读行，空批允许 NULL。
 * 成功返回 COSMOS_KIND_ROUND_BOUNDARY_REPORT。目标、数组随后可释放。
 * 非几何报告用以下专用入口读取，失败不改输出。取消后仍可读取及释放。
 * location_summary、location_piece、component_location、location_hits 读取同一报告的
 * 端点及逐片归属。项 i 的首尾点号为 2i、2i+1，点和整圆周均重复 start，零径仍定位。
 * 片号及分量号仅在本次报告内解释。要按原片号读边界坐标，请另行保留原区域。 */
COSMOS_API cosmos_status cosmos_v1_trace_round_boundary(
    cosmos_context *ctx, cosmos_handle region, const cosmos_round_support *input,
    uint32_t count, uint32_t limit_nm, cosmos_handle *out);
COSMOS_API cosmos_status cosmos_v1_round_boundary_summary(
    cosmos_context *ctx, cosmos_handle report, cosmos_round_boundary_summary *out);
/* 原序项号从 0 开始。placement 同 round_boundary_gaps。
 * 零径、空目标和全部原片严格超限时均无命中。 */
COSMOS_API cosmos_status cosmos_v1_round_boundary_row(
    cosmos_context *ctx, cosmos_handle report, uint64_t item, cosmos_round_boundary_row *out);
/* 行内从 0 开始，按原片号严格递增。每片只保留本片最小间距，含限值等号。
 * gap_kind 仅为 COSMOS_GAP_EXACT_NM 或 COSMOS_GAP_BETWEEN_NM。
 * enters_interior 为 1 表示原片至少一点进入该项开内部，仅接触时为 0。
 * 同一开区间内的两条边不一定等距。越界返回 COSMOS_RANGE。 */
COSMOS_API cosmos_status cosmos_v1_round_boundary_hit(
    cosmos_context *ctx, cosmos_handle report, uint64_t item, uint64_t position, cosmos_round_boundary_hit *out);

#endif
