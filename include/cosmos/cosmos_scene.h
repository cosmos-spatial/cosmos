#ifndef COSMOS_SCENE_H
#define COSMOS_SCENE_H

/* 通过 cosmos.h 引入。每件材料为普通或代数区域。id 是同批唯一的业务标识。
 * 按需将焊盘、走线分别造面并提交。保留原始几何时可用原号继续查询。 */
typedef struct cosmos_scene_object {
    uint64_t id;
    cosmos_handle material;
} cosmos_scene_object;

#define COSMOS_SCENE_ALL UINT32_MAX
enum {
    COSMOS_SCENE_CLEARANCE = 0,
    COSMOS_SCENE_DISJOINT = 1,
    COSMOS_SCENE_NO_COMMON_INTERIOR = 2,
    COSMOS_SCENE_COVERS = 3,
    COSMOS_SCENE_CONTAINS_IN_INTERIOR = 4
};
enum {
    COSMOS_SCENE_LESS = -1, COSMOS_SCENE_EQUAL = 0, COSMOS_SCENE_GREATER = 1, COSMOS_SCENE_EMPTY = 2
};
enum { COSMOS_SCENE_MATERIAL = 0, COSMOS_SCENE_BOUNDARY = 1 };

/* left、right 是两个不同的对象原号。两者同时填 COSMOS_SCENE_ALL 时适用全批，
 * 仅限前三种对称条件。CLEARANCE 要求材料净距至少为 limit_nm，零下限允许接触。
 * DISJOINT 不允许任何公共点。NO_COMMON_INTERIOR 仅禁止共同开面。
 * COVERS 要求左覆盖右，正限值还要求两真边界距离至少为 limit_nm。
 * CONTAINS_IN_INTERIOR 要求非空右件完全在左件开内部。其他类型的限值和 reserved 填零。
 * 空材料没有距离，满足净距下限。空右件满足 COVERS。 */
typedef struct cosmos_scene_rule {
    uint32_t left, right, kind, reserved;
    uint64_t limit_nm;
} cosmos_scene_rule;

typedef struct cosmos_scene_info {
    uint32_t objects, rules, pairs, conflicts;
    uint64_t radius_nm, candidates;
} cosmos_scene_info;

typedef struct cosmos_scene_object_info {
    uint64_t id;
    uint32_t incident_count, reserved;
} cosmos_scene_object_info;

/* 关系按 indices[0] < indices[1] 解释，ids 为同次业务标识。distance_order 相对 radius_nm。
 * neighbor 仅在材料非空且距离不大于半径时为 1。boundary_witness 为 1 表示另有边界见证。 */
typedef struct cosmos_scene_pair {
    uint32_t indices[2];
    uint64_t ids[2];
    cosmos_region_relation relation;
    int32_t distance_order;
    uint32_t neighbor, boundary_witness, conflicts, reserved;
} cosmos_scene_pair;

/* 两表各至多 COSMOS_MAX_POINTS 行，长度零可传空指针。输入、输出区间须互斥。
 * 输出 COSMOS_KIND_SCENE，独立持有全部邻居、指定对和全批违规，按原号对升序排列。
 * 每对一行。candidates 仅计相交闭盒对。工作集或精确容量不足及取消均不写回。 */
COSMOS_API cosmos_status cosmos_v1_query_scene(
    cosmos_context *ctx, const cosmos_scene_object *objects, uint32_t count,
    const cosmos_scene_rule *rules, uint32_t rule_count, uint64_t radius_nm, cosmos_handle *out);

/* 下标均从零开始。incident 按对象和关联序号返回关系行号。conflict 按关系行和
 * 冲突序号返回规则原号，全批在先，指定在后，组内原序。重复规则分别保留。
 * 目录读取为常数时间，预取消也可读。越界返回 COSMOS_RANGE，失败保持输出。 */
COSMOS_API cosmos_status cosmos_v1_scene_info(
    cosmos_context *ctx, cosmos_handle report, cosmos_scene_info *out);
COSMOS_API cosmos_status cosmos_v1_scene_object(
    cosmos_context *ctx, cosmos_handle report, uint32_t object, cosmos_scene_object_info *out);
COSMOS_API cosmos_status cosmos_v1_scene_incident(
    cosmos_context *ctx, cosmos_handle report, uint32_t object, uint32_t position, uint32_t *out);
COSMOS_API cosmos_status cosmos_v1_scene_rule(
    cosmos_context *ctx, cosmos_handle report, uint32_t index, cosmos_scene_rule *out);
COSMOS_API cosmos_status cosmos_v1_scene_pair(
    cosmos_context *ctx, cosmos_handle report, uint32_t index, cosmos_scene_pair *out);
COSMOS_API cosmos_status cosmos_v1_scene_conflict(
    cosmos_context *ctx, cosmos_handle report, uint32_t index, uint32_t position, uint32_t *out);

/* boundary 取 COSMOS_SCENE_MATERIAL 或 COSMOS_SCENE_BOUNDARY。非空材料可取前者，
 * 正包覆余量规则的两侧非空时还可取后者。返回独立距离句柄，并列任选一对。
 * 未记录相应量测则成功写零。耗时及新增存储与所选见证大小成正比。 */
COSMOS_API cosmos_status cosmos_v1_scene_witness(
    cosmos_context *ctx, cosmos_handle report, uint32_t index, uint32_t boundary, cosmos_handle *out);

#endif
