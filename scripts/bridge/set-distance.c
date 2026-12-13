#include "query-test.h"

_Static_assert(sizeof(cosmos_operand) == 32, "cosmos_operand");

static cosmos_operand whole(cosmos_handle owner) {
    return (cosmos_operand){owner, 0, 0, COSMOS_OPERAND_SET, 0};
}

static cosmos_operand object(cosmos_handle owner) {
    return (cosmos_operand){owner, 0, 0, COSMOS_OPERAND_OBJECT, 0};
}

static void gap(cosmos_context *ctx, cosmos_operand a, cosmos_operand b, uint64_t expected) {
    cosmos_handle result = 0;
    int32_t order = 99;
    OK(cosmos_v1_distance_between(ctx, a, b, &result));
    CHECK(result != 0);
    OK(cosmos_v1_compare_distance(ctx, result, expected, &order));
    CHECK(order == 0);
    OK(cosmos_v1_release(ctx, result));
}

static void point_set(cosmos_context *ctx) {
    cosmos_handle sites = 0;
    const cosmos_point input[] = {{-20, -8}, {3, 4}, {3, 4}};
    OK(cosmos_v1_point_set(ctx, input, ARRAY_SIZE(input), &sites));
    const cosmos_handle disk = disk3(ctx);
    gap(ctx, whole(sites), object(disk), 2);
    const cosmos_handle box = rect(ctx, 2, 3, 5, 6);
    gap(ctx, object(box), whole(sites), 0);
    const cosmos_operand site = {sites, 1, 0, COSMOS_OPERAND_POINT, 0};
    gap(ctx, whole(sites), site, 0);
    cosmos_scalar coordinates[2];
    OK(cosmos_v1_exact_point(ctx, box, 0, coordinates));
    CHECK(rational_integer(ctx, coordinates[0]) == 2);
    puts("整份点集、内部点和单点选择通过");
}

static cosmos_operand row(cosmos_handle owner, uint32_t kind) {
    return (cosmos_operand){owner, 0, 0, kind, 0};
}

static cosmos_handle point(cosmos_context *ctx, int x, int y) {
    cosmos_handle result = 0;
    OK(cosmos_v1_point(ctx, (cosmos_point){x, y}, &result));
    return result;
}

static void regions(cosmos_context *ctx) {
    const cosmos_handle base = rect(ctx, 0, 0, 30, 4);
    const cosmos_handle a = rect(ctx, 0, 2, 5, 6);
    const cosmos_handle b = rect(ctx, 10, 4, 16, 8);
    const cosmos_handle c = rect(ctx, 30, 4, 32, 6);
    cosmos_handle ab, right, report, parts[3], result;
    OK(cosmos_v1_union(ctx, a, b, &ab));
    OK(cosmos_v1_union(ctx, ab, c, &right));
    OK(cosmos_v1_intersection_all(ctx, base, right, &report));
    const cosmos_handle target = point(ctx, 33, 8);
    gap(ctx, whole(report), object(target), 5);
    gap(ctx, object(point(ctx, 2, 3)), whole(report), 0);
    gap(ctx, whole(report), whole(report), 0);
    OK(cosmos_v1_distance_between(ctx, whole(report), object(target), &result));
    OK(cosmos_v1_take_parts(ctx, report, parts));
    cosmos_handle out = 99;
    STATUS(cosmos_v1_distance_between(ctx, whole(report), object(target), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    gap(ctx, whole(parts[0]), whole(parts[1]), 5);
    gap(ctx, whole(parts[1]), whole(parts[2]), 14);
    gap(ctx, whole(parts[1]), row(parts[1], COSMOS_OPERAND_EDGE_END), 0);
    gap(ctx, row(parts[2], COSMOS_OPERAND_POINT), whole(parts[2]), 0);
    for (int i = 0; i != 3; ++i) OK(cosmos_v1_release(ctx, parts[i]));
    OK(cosmos_v1_release(ctx, target));
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, result, 5, &order));
    CHECK(order == 0);
    OK(cosmos_v1_release(ctx, result));
    puts("分维区域交、同源端点、父句柄失效及点对自持通过");
}

static void wires(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{-6, 0}, {6, 0}, {0, 0}, COSMOS_SEGMENT},
        {{-6, 3}, {6, 3}, {0, 0}, COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {
        {0, 1, COSMOS_CONTOUR_OPEN}, {1, 1, COSMOS_CONTOUR_OPEN}
    };
    cosmos_handle wire, report, parts[3];
    OK(cosmos_v1_wire(ctx, edges, 2, paths, 2, &wire));
    OK(cosmos_v1_intersection_all(ctx, wire, disk3(ctx), &report));
    const cosmos_handle target = point(ctx, 0, 4);
    gap(ctx, whole(report), object(target), 1);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    CHECK(parts[0] == 0);
    gap(ctx, whole(parts[1]), object(target), 4);
    gap(ctx, whole(parts[2]), object(target), 1);
    gap(ctx, whole(parts[2]), row(parts[2], COSMOS_OPERAND_POINT), 0);
    OK(cosmos_v1_intersection_all(ctx, wire, parts[1], &report));
    gap(ctx, whole(report), whole(parts[2]), 3);
    puts("线面与线线交、相切孤点和交曲段分项通过");
}

static void inset(cosmos_context *ctx) {
    const cosmos_handle bar = rect(ctx, 0, 0, 6, 2);
    const cosmos_handle cell = rect(ctx, 10, 0, 12, 2);
    cosmos_handle region, report, parts[3];
    OK(cosmos_v1_union(ctx, bar, cell, &region));
    OK(cosmos_v1_inset_all(ctx, region, 1, &report));
    const cosmos_handle target = point(ctx, 11, 4);
    gap(ctx, whole(report), object(target), 3);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    gap(ctx, whole(parts[1]), whole(parts[2]), 6);
    gap(ctx, whole(parts[1]), row(parts[1], COSMOS_OPERAND_EDGE_END), 0);
    gap(ctx, whole(parts[2]), row(parts[2], COSMOS_OPERAND_POINT), 0);
    puts("内缩剩余曲段、孤点和同源借用通过");
}

static cosmos_operand wall(cosmos_handle owner) {
    return row(owner, COSMOS_OPERAND_BOUNDARY);
}

static void boundaries(cosmos_context *ctx) {
    const cosmos_handle shell = rect(ctx, -12, -12, 12, 12);
    const cosmos_handle hole = rect(ctx, -4, -4, 4, 4);
    const cosmos_handle p = point(ctx, 5, 0);
    cosmos_handle frame, expanded, pair, overlap, area[3];
    OK(cosmos_v1_difference(ctx, shell, hole, &frame));
    gap(ctx, object(frame), object(p), 0);
    gap(ctx, wall(frame), object(p), 1);
    gap(ctx, object(p), wall(frame), 1);
    gap(ctx, wall(shell), wall(hole), 8);
    gap(ctx, wall(shell), whole(shell), 0);
    gap(ctx, row(frame, COSMOS_OPERAND_EDGE_END), wall(frame), 0);
    OK(cosmos_v1_intersection_all(ctx, frame, shell, &overlap));
    cosmos_handle out = 99;
    STATUS(cosmos_v1_distance_between(ctx, wall(overlap), object(p), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    OK(cosmos_v1_take_parts(ctx, overlap, area));
    gap(ctx, wall(area[0]), object(p), 1);

    OK(cosmos_v1_offset(ctx, shell, 3, &expanded));
    gap(ctx, wall(shell), object(expanded), 0);
    gap(ctx, wall(expanded), wall(shell), 3);
    gap(ctx, wall(expanded), row(expanded, COSMOS_OPERAND_EDGE_END), 0);
    OK(cosmos_v1_distance_between(ctx, wall(shell), wall(expanded), &pair));
    OK(cosmos_v1_release(ctx, shell));
    OK(cosmos_v1_release(ctx, expanded));
    STATUS(cosmos_v1_distance_between(ctx, wall(expanded), object(p), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 99);
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, pair, 3, &order));
    CHECK(order == 0);
    cosmos_distance_pair view;
    OK(cosmos_v1_distance_pair(ctx, pair, &view));
    for (int k = 0; k < 5; ++k) {
        CHECK(view.roots[k][0] < view.nodes && view.roots[k][1] < view.nodes);
        cosmos_distance_node node;
        OK(cosmos_v1_distance_node(ctx, pair, view.roots[k][0], &node));
    }
    OK(cosmos_v1_release(ctx, pair));
    puts("普通孔壁、拆分区域、外扩嵌套边界与有序点对自持通过");
}

static void boundary_guards(cosmos_context *ctx) {
    const cosmos_handle box = rect(ctx, 0, 0, 8, 8);
    const cosmos_handle p = point(ctx, 1, 2);
    cosmos_handle empty, wide, out = 99;
    OK(cosmos_v1_difference(ctx, box, box, &empty));
    OK(cosmos_v1_distance_between(ctx, wall(empty), wall(box), &out));
    CHECK(out == 0);
    out = 99;
    STATUS(cosmos_v1_distance_between(ctx, wall(empty), wall(p), &out), COSMOS_BAD_HANDLE);
    cosmos_operand wrong = wall(box);
    wrong.member = 1;
    STATUS(cosmos_v1_distance_between(ctx, wall(empty), wrong, &out), COSMOS_BAD_ARGUMENT);
    wrong.member = 0;
    wrong.end = 1;
    STATUS(cosmos_v1_distance_between(ctx, wrong, object(p), &out), COSMOS_BAD_ARGUMENT);
    wrong.end = 0;
    wrong.index = UINT64_MAX;
    STATUS(cosmos_v1_distance_between(ctx, wrong, object(p), &out), COSMOS_BAD_ARGUMENT);
    OK(cosmos_v1_offset(ctx, box, 1, &wide));
    STATUS(cosmos_v1_distance_ordinary(ctx, wall(box), object(p), &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_offset_distance(ctx, wall(wide), object(p), &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_distance_between(ctx, wall(box), wall(wide), &out), COSMOS_CANCELLED);
    CHECK(out == 99);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    puts("边界空集、句柄与字段错误、专用入口、取消及输出保护通过");
}

static void guards(cosmos_context *ctx) {
    cosmos_handle empty, empty_report, out = 99;
    const cosmos_handle p = point(ctx, 3, 4);
    const cosmos_handle a = rect(ctx, 0, 0, 1, 1);
    const cosmos_handle b = rect(ctx, 3, 3, 4, 4);
    OK(cosmos_v1_point_set(ctx, NULL, 0, &empty));
    OK(cosmos_v1_intersection_all(ctx, a, b, &empty_report));
    OK(cosmos_v1_distance_between(ctx, whole(empty), object(p), &out));
    CHECK(out == 0);
    out = 99;
    OK(cosmos_v1_distance_between(ctx, whole(p), whole(empty_report), &out));
    CHECK(out == 0);
    out = 99;
    STATUS(cosmos_v1_distance(ctx, empty, p, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_distance_at(ctx, p, COSMOS_ABSENT, empty, COSMOS_ABSENT, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_distance_between(ctx, object(empty), object(p), &out), COSMOS_BAD_HANDLE);
    cosmos_handle qualified, valid;
    OK(cosmos_v1_distance_ordinary(ctx, object(a), object(p), &valid));
    OK(cosmos_v1_release(ctx, valid));
    STATUS(cosmos_v1_distance_ordinary(ctx, object(a), whole(p), &out), COSMOS_BAD_ARGUMENT);
    OK(cosmos_v1_offset(ctx, a, 1, &qualified));
    OK(cosmos_v1_offset_distance(ctx, object(qualified), object(p), &valid));
    OK(cosmos_v1_release(ctx, valid));
    STATUS(cosmos_v1_offset_distance(ctx, object(qualified), whole(p), &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    cosmos_handle previous;
    OK(cosmos_v1_distance(ctx, p, a, &previous));
    STATUS(cosmos_v1_distance_between(ctx, whole(empty), whole(previous), &out), COSMOS_BAD_HANDLE);
    cosmos_context *second;
    OK(cosmos_v1_open(&second));
    STATUS(cosmos_v1_distance_between(ctx, whole(point(second, 2, 3)), whole(empty), &out), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_close(second));
    cosmos_operand wrong = whole(p);
    wrong.end = 1;
    STATUS(cosmos_v1_distance_between(ctx, whole(empty), wrong, &out), COSMOS_BAD_ARGUMENT);
    wrong.end = 0;
    wrong.index = UINT64_MAX;
    STATUS(cosmos_v1_distance_between(ctx, wrong, whole(a), &out), COSMOS_BAD_ARGUMENT);
    wrong.index = 0;
    wrong.member = 1;
    STATUS(cosmos_v1_distance_between(ctx, wrong, whole(empty), &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 99);
    cosmos_cancel *source;
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_set_cancel(ctx, source));
    OK(cosmos_v1_cancel_request(source));
    STATUS(cosmos_v1_distance_between(ctx, whole(empty), whole(p), &out), COSMOS_CANCELLED);
    CHECK(out == 99);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(source));
    puts("空集、旧入口、错误优先级、句柄、取消与输出保护通过");
}

int main(void) {
    cosmos_context *ctx = NULL;
    OK(cosmos_v1_open(&ctx));
    point_set(ctx);
    regions(ctx);
    wires(ctx);
    inset(ctx);
    guards(ctx);
    boundaries(ctx);
    boundary_guards(ctx);
    OK(cosmos_v1_close(ctx));
    return 0;
}
