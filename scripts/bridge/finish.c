#include "query-test.h"
#include <windows.h>

_Static_assert(sizeof(cosmos_operand) == 32, "cosmos_operand");
_Static_assert(sizeof(cosmos_offset_pair) == 264, "cosmos_offset_pair");

static cosmos_operand operand(cosmos_handle owner) {
    return (cosmos_operand){owner, 0, 0, COSMOS_OPERAND_OBJECT, 0};
}

static void compare(cosmos_context *ctx, cosmos_handle distance, uint64_t threshold, int expected) {
    int32_t order = 99;
    OK(cosmos_v1_compare_distance(ctx, distance, threshold, &order));
    CHECK(order == expected);
}

static void topology(cosmos_context *ctx) {
    const cosmos_handle shell = rect(ctx, 0, 0, 10, 10);
    const cosmos_handle hole = rect(ctx, 3, 3, 7, 7);
    cosmos_handle donut, grid;
    OK(cosmos_v1_difference(ctx, shell, hole, &donut));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, donut, &shape));
    CHECK(shape.walks == 2 && shape.components == 3);
    for (uint64_t i = 0; i < shape.walks; ++i) {
        cosmos_walk_info walk;
        uint64_t edges[4];
        OK(cosmos_v1_walk_info(ctx, donut, i, &walk));
        CHECK(walk.edges == 4);
        OK(cosmos_v1_walk_edges(ctx, donut, i, 0, 4, edges));
        for (unsigned j = 0; j < 4; ++j) {
            cosmos_exact_edge edge;
            OK(cosmos_v1_exact_edge(ctx, donut, edges[j], &edge));
            CHECK(edge.walk == i && edge.left == walk.left && edge.next == edges[(j + 1) % 4]);
        }
    }
    unsigned kinds = 0;
    for (uint64_t i = 0; i < shape.components; ++i) {
        cosmos_component_info component;
        uint64_t members[4];
        OK(cosmos_v1_component_info(ctx, donut, i, &component));
        CHECK(component.kind <= COSMOS_COMPONENT_HOLE);
        kinds |= 1u << component.kind;
        const uint32_t count = component.kind == COSMOS_COMPONENT_INTERIOR ? 2 : 4;
        CHECK(component.members == count);
        OK(cosmos_v1_component_members(ctx, donut, i, 0, count, members));
        for (unsigned j = 0; j < count; ++j) {
            if (component.kind == COSMOS_COMPONENT_INTERIOR) {
                cosmos_walk_info walk;
                OK(cosmos_v1_walk_info(ctx, donut, members[j], &walk));
                CHECK(walk.left == i);
            } else {
                cosmos_exact_edge edge;
                OK(cosmos_v1_exact_edge(ctx, donut, members[j], &edge));
                CHECK(edge.right == i);
            }
        }
    }
    CHECK(kinds == 7);

    OK(cosmos_v1_export_grid(ctx, donut, (cosmos_grid){0, 0, 100, 0}, &grid));
    OK(cosmos_v1_release(ctx, donut));
    uint64_t total = 88, hits[8];
    OK(cosmos_v1_grid_points_at(ctx, grid, 0, 0, 0, 0, NULL, &total));
    CHECK(total == 8);
    OK(cosmos_v1_grid_points_at(ctx, grid, 0, 0, 0, 8, hits, &total));
    for (uint64_t i = 0; i < total; ++i) CHECK(hits[i] == i);
    uint64_t sentinel = 777;
    STATUS(cosmos_v1_grid_points_at(ctx, grid, 0, 0, total, 1, &sentinel, &total), COSMOS_RANGE);
    CHECK(sentinel == 777 && total == 8);
    OK(cosmos_v1_grid_points_at(ctx, grid, 1, 0, 0, 0, NULL, &total));
    CHECK(total == 0);
    puts("精确分量、游走顺序和同格点索引通过");
}

static void exact_endpoints(cosmos_context *ctx) {
    const cosmos_fragment line = {{0, 0}, {10, 0}, {0, 0}, COSMOS_SEGMENT};
    const cosmos_exact_contour open = {0, 1, COSMOS_CONTOUR_OPEN};
    cosmos_handle wire, network, distance;
    OK(cosmos_v1_wire(ctx, &line, 1, &open, 1, &wire));
    cosmos_wire_info info;
    OK(cosmos_v1_wire_info(ctx, wire, &info));
    CHECK(info.sources == 1 && info.contours == 1);
    OK(cosmos_v1_network(ctx, wire, &network));
    uint64_t count;
    OK(cosmos_v1_out_degree(ctx, network, 0, &count));
    CHECK(count == 1);
    cosmos_operand start = {network, 0, 0, COSMOS_OPERAND_EDGE_END, 0};
    cosmos_operand end = {wire, 0, 0, COSMOS_OPERAND_SUBINTERVAL_END, 1};
    OK(cosmos_v1_distance_between(ctx, start, end, &distance));
    compare(ctx, distance, 10, 0);
    cosmos_scalar coordinates[2];
    OK(cosmos_v1_exact_point(ctx, network, 0, coordinates));
    CHECK(rational_integer(ctx, coordinates[0]) == 0);

    const cosmos_handle material = rect(ctx, 0, 0, 10, 10);
    cosmos_handle report, point;
    OK(cosmos_v1_nearest(ctx, material, &(cosmos_point){20, 5}, 1, 0, &report));
    OK(cosmos_v1_nearest_count(ctx, report, &count));
    CHECK(count == 1);
    OK(cosmos_v1_point(ctx, (cosmos_point){10, 5}, &point));
    cosmos_operand witness = {report, 0, 0, COSMOS_OPERAND_NEAREST_POINT, 0};
    OK(cosmos_v1_distance_between(ctx, witness, operand(point), &distance));
    compare(ctx, distance, 0, 0);
    witness.member = 1;
    cosmos_handle sentinel = 77;
    STATUS(cosmos_v1_distance_between(ctx, witness, operand(point), &sentinel), COSMOS_RANGE);
    CHECK(sentinel == 77);
    const cosmos_handle disk = disk3(ctx);
    OK(cosmos_v1_nearest(ctx, disk, &(cosmos_point){0, 0}, 1, 1, &report));
    const cosmos_operand circle_end = {report, 0, 0, COSMOS_OPERAND_NEAREST_ARC_END, 0};
    STATUS(cosmos_v1_distance_between(ctx, circle_end, operand(point), &sentinel), COSMOS_RANGE);
    CHECK(sentinel == 77);

    cosmos_handle inset, parts[3];
    OK(cosmos_v1_inset_all(ctx, rect(ctx, 0, 0, 8, 2), 1, &inset));
    OK(cosmos_v1_take_parts(ctx, inset, parts));
    CHECK(parts[1] != 0);
    const cosmos_operand a = {parts[1], 0, 0, COSMOS_OPERAND_EDGE_END, 0};
    const cosmos_operand b = {parts[1], 0, 0, COSMOS_OPERAND_EDGE_END, 1};
    OK(cosmos_v1_distance_between(ctx, a, b, &distance));
    compare(ctx, distance, 6, 0);
    puts("线集、出度、最近见证及余曲线精确端点通过");
}

static void offsets(cosmos_context *ctx) {
    const cosmos_point triangle[] = {{0, 0}, {10, 0}, {10, 10}};
    cosmos_handle point, outside, distance, other, zero, invalid;
    OK(cosmos_v1_point(ctx, (cosmos_point){20, 5}, &point));
    OK(cosmos_v1_convex_offset(ctx, triangle, ARRAY_SIZE(triangle), 2, &outside));
    cosmos_offset_radius radius;
    OK(cosmos_v1_offset_radius(ctx, outside, &radius));
    CHECK(radius.present == 1 && radius.radius_nm == 2);
    OK(cosmos_v1_offset(ctx, rect(ctx, 0, 0, 10, 10), 0, &zero));
    OK(cosmos_v1_offset_radius(ctx, zero, &radius));
    CHECK(radius.present == 1 && radius.radius_nm == 0);
    OK(cosmos_v1_inset(ctx, rect(ctx, 0, 0, 10, 10), 1, &invalid));
    OK(cosmos_v1_offset_radius(ctx, invalid, &radius));
    CHECK(radius.present == 0);
    const cosmos_handle box = rect(ctx, 0, 0, 10, 10);
    cosmos_handle empty;
    OK(cosmos_v1_difference(ctx, box, box, &empty));
    distance = 123;
    STATUS(cosmos_v1_offset_distance(ctx, operand(invalid), operand(empty), &distance), COSMOS_BAD_ARGUMENT);
    CHECK(distance == 123);
    OK(cosmos_v1_offset_distance(ctx, operand(outside), operand(point), &distance));
    compare(ctx, distance, 8, 0);
    cosmos_offset_pair pair;
    OK(cosmos_v1_offset_pair(ctx, distance, &pair));
    CHECK(pair.separated == 1 && pair.radius_sum_nm == 2);
    CHECK(pair.coordinates[0].radius_nm == 2 && pair.coordinates[2].radius_nm == 0);
    cosmos_rational rational;
    OK(cosmos_v1_scalar_words(ctx, pair.source_squared, COSMOS_CONSTANT, 0, NULL, 0, &rational));
    CHECK(rational.sign > 0);

    const cosmos_operand endpoint = {outside, 0, 0, COSMOS_OPERAND_EDGE_END, 0};
    OK(cosmos_v1_distance_between(ctx, endpoint, endpoint, &distance));
    compare(ctx, distance, 0, 0);
    OK(cosmos_v1_offset(ctx, rect(ctx, 13, 0, 23, 10), 2, &other));
    OK(cosmos_v1_offset_distance(ctx, operand(outside), operand(other), &distance));
    compare(ctx, distance, 0, 0);
    OK(cosmos_v1_offset_pair(ctx, distance, &pair));
    CHECK(pair.separated == 0 && pair.coordinates[0].radius_nm == 2 && pair.coordinates[2].radius_nm == 2);
    OK(cosmos_v1_scalar_words(ctx, pair.source_squared, COSMOS_CONSTANT, 0, NULL, 0, &rational));
    CHECK(rational.sign > 0);
    puts("圆盘外扩资格、精确分离与公共移位见证通过");
}

static void ordinary_pair(cosmos_context *ctx) {
    cosmos_handle a, b, report, distance;
    OK(cosmos_v1_point(ctx, (cosmos_point){0, 0}, &a));
    OK(cosmos_v1_point(ctx, (cosmos_point){3, 4}, &b));
    OK(cosmos_v1_distance_ordinary(ctx, operand(a), operand(b), &report));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    cosmos_scalar values[5];
    OK(cosmos_v1_ordinary_pair(ctx, report, values));
    cosmos_rational rational;
    uint32_t words[2];
    OK(cosmos_v1_scalar_words(ctx, values[0], COSMOS_CONSTANT, 0, words, 2, &rational));
    CHECK(rational.sign == 1 && words[0] == 25);
    compare(ctx, report, 5, 0);
    const cosmos_operand left = {report, 0, 0, COSMOS_OPERAND_POINT, 0};
    const cosmos_operand right = {report, 1, 0, COSMOS_OPERAND_POINT, 0};
    OK(cosmos_v1_distance_between(ctx, left, right, &distance));
    compare(ctx, distance, 5, 0);
    OK(cosmos_v1_distance_between(ctx, right, right, &distance));
    compare(ctx, distance, 0, 0);
    puts("普通量测原生点对脱离源后可读回和再量测");
}

static DWORD WINAPI cancel_thread(void *argument) {
    return cosmos_v1_cancel_request(argument);
}

static void cancellation(cosmos_context *ctx) {
    cosmos_context *shared, *independent;
    cosmos_cancel *source, *fresh;
    OK(cosmos_v1_open(&shared));
    OK(cosmos_v1_open(&independent));
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_cancel_open(&fresh));
    OK(cosmos_v1_set_cancel(ctx, source));
    OK(cosmos_v1_set_cancel(shared, source));
    const cosmos_handle base = rect(ctx, 0, 0, 10, 10);
    cosmos_handle result = 123, partial, grid;
    cosmos_handle wire, network, pieces;
    OK(cosmos_v1_boundary(ctx, base, &wire));
    OK(cosmos_v1_network(ctx, wire, &network));
    OK(cosmos_v1_polygonize(ctx, network, &pieces));
    OK(cosmos_v1_intersection_all(ctx, base, base, &partial));
    OK(cosmos_v1_export_grid(ctx, base, (cosmos_grid){0, 0, 1, 0}, &grid));
    STATUS(cosmos_v1_point(ctx, (cosmos_point){INT32_MAX, 0}, &result), COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(result == 123);
    HANDLE thread = CreateThread(NULL, 0, cancel_thread, source, 0, NULL);
    CHECK(thread != NULL && WaitForSingleObject(thread, 5000) == WAIT_OBJECT_0);
    DWORD exit_code = 99;
    CHECK(GetExitCodeThread(thread, &exit_code) && exit_code == COSMOS_OK);
    CHECK(CloseHandle(thread));
    OK(cosmos_v1_cancel_request(source));
    OK(cosmos_v1_cancel_close(source));
    STATUS(cosmos_v1_point(ctx, (cosmos_point){INT32_MAX, 0}, &result), COSMOS_CANCELLED);
    STATUS(cosmos_v1_point_set64(shared, NULL, 0, &result), COSMOS_CANCELLED);
    STATUS(cosmos_v1_locate_batch(ctx, base, NULL, 0, NULL), COSMOS_CANCELLED);
    STATUS(cosmos_v1_disk_contacts(ctx, NULL, 0, &result), COSMOS_CANCELLED);
    STATUS(cosmos_v1_minkowski(ctx, (cosmos_polygon){0}, (cosmos_polygon){0}, &result), COSMOS_CANCELLED);
    STATUS(cosmos_v1_face(ctx, network, 1, &result), COSMOS_CANCELLED);
    STATUS(cosmos_v1_part(ctx, pieces, 0, &result), COSMOS_CANCELLED);
    CHECK(result == 123);
    cosmos_network_info net_info;
    cosmos_part_info part_info;
    OK(cosmos_v1_network_info(ctx, network, &net_info));
    OK(cosmos_v1_part_info(ctx, pieces, 0, &part_info));
    CHECK(net_info.counts[3] == 2 && part_info.edges == 4);
    OK(cosmos_v1_release(ctx, network));
    OK(cosmos_v1_release(ctx, pieces));
    uint64_t hits;
    OK(cosmos_v1_grid_points_at(ctx, grid, 0, 0, 0, 0, NULL, &hits));
    CHECK(hits == 1);
    cosmos_handle parts[3];
    OK(cosmos_v1_take_parts(ctx, partial, parts));
    CHECK(parts[0] != 0);
    OK(cosmos_v1_release(ctx, parts[0]));
    OK(cosmos_v1_point(independent, (cosmos_point){0, 0}, &result));
    OK(cosmos_v1_set_cancel(ctx, fresh));
    OK(cosmos_v1_point_set64(ctx, NULL, 0, &result));
    OK(cosmos_v1_cancel_close(fresh));
    STATUS(cosmos_v1_point_set64(shared, NULL, 0, &result), COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(shared, NULL));
    OK(cosmos_v1_point_set64(shared, NULL, 0, &result));
    OK(cosmos_v1_close(shared));
    OK(cosmos_v1_close(independent));
    puts("跨线程请求、共享状态、源先关闭、取消原子输出和继续读回通过");
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    topology(ctx);
    exact_endpoints(ctx);
    offsets(ctx);
    ordinary_pair(ctx);
    cancellation(ctx);
    OK(cosmos_v1_close(ctx));
    return 0;
}
