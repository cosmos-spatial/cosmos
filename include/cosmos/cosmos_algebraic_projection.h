#ifndef COSMOS_ALGEBRAIC_PROJECTION_H
#define COSMOS_ALGEBRAIC_PROJECTION_H

/*
 * 实际截面为使 O+t d 落在闭材料上的全部 t。仅接受普通或代数区域。
 * 参数布局与 project 相同。返回自持 COSMOS_KIND_ALGEBRAIC_PROJECTION，
 * 保留孔内空隙、共线边和孤立相切点。原区域仍可用。失败保持输出。
 */
COSMOS_API cosmos_status cosmos_v1_section_on_line(
    cosmos_context *ctx, cosmos_handle region, const cosmos_rational values[4],
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

/*
 * 接受代数区域、代数区域普通交、线面代数普通交、真边界交及普通内缩报告，
 * 也接受代数余曲、孤点表和独立的 COSMOS_KIND_ALGEBRAIC_POINT、
 * COSMOS_KIND_ALGEBRAIC_SEGMENT。点或垂直于测量轴的线段投成单点。
 * 参数布局和单位同 project。
 * 整份报告按全部维度投影，原报告仍可拆分。新投影自持参数帧和精确区间。
 */
COSMOS_API cosmos_status cosmos_v1_project_algebraic(
    cosmos_context *ctx, cosmos_handle region, const cosmos_rational values[4],
    const uint32_t *words, uint32_t word_count, cosmos_handle *out);

/*
 * 区间按参数递增，end=0 取起点，end=1 取终点，reserved 须为 0。
 * 各端参数为 roots[end][0] 除以严格正的 roots[end][1]。
 * 编号只在该端点内有效，节点号范围为 [0,nodes[end])。
 * 节点沿用 COSMOS_NODE_*，子节点号严格小于本号，缺项 UINT32_MAX。
 * 平方根取非负值。仅有理节点的 coefficient 有效，可调用 scalar_info 和
 * scalar_words(CONSTANT,0) 读取。定位与系数均随投影释放而失效。
 */
typedef struct cosmos_algebraic_projection_interval {
    uint32_t roots[2][2], nodes[2];
    uint32_t is_point, reserved;
} cosmos_algebraic_projection_interval;

typedef struct cosmos_projection_endpoint {
    cosmos_handle owner;
    uint64_t row;
    uint32_t end, reserved;
} cosmos_projection_endpoint;

COSMOS_API cosmos_status cosmos_v1_algebraic_projection_interval(
    cosmos_context *ctx, cosmos_handle owner, uint64_t row, cosmos_algebraic_projection_interval *out);
COSMOS_API cosmos_status cosmos_v1_algebraic_projection_node(
    cosmos_context *ctx, cosmos_projection_endpoint endpoint, uint32_t index, cosmos_distance_node *out);

/*
 * 精确比较两个参数或左参数与整数，依次以 -1、0、1 表示小于、相等、大于。
 * 不同参数帧的数值次序不能用于判断实际位置先后。计算可取消，读取已发布结果不受影响。
 * 端号、区间或节点越界返回 COSMOS_RANGE，保留字非零返回 COSMOS_BAD_ARGUMENT。
 * 错误类型或已失效的句柄返回 COSMOS_BAD_HANDLE。所有入口失败时保持原输出。
 */
COSMOS_API cosmos_status cosmos_v1_algebraic_projection_compare(
    cosmos_context *ctx, cosmos_projection_endpoint left, cosmos_projection_endpoint right, int32_t *out);
COSMOS_API cosmos_status cosmos_v1_algebraic_projection_compare_integer(
    cosmos_context *ctx, cosmos_projection_endpoint left, int64_t value, int32_t *out);

/*
 * 只读借用普通投影，按原帧和原闭区间生成独立代数投影，保留每个二次端点的实值。
 * 可与来自代数区域或分维报告的同帧投影做交并、判限和最短连接。
 * 两个句柄分别释放。错类或失效句柄返回 COSMOS_BAD_HANDLE。取消或失败时不写输出。
 */
COSMOS_API cosmos_status cosmos_v1_projection_to_algebraic(
    cosmos_context *ctx, cosmos_handle projection, cosmos_handle *out);

#endif
