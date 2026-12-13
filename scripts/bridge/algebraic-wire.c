#include "query-test.h"

static cosmos_operand set(cosmos_handle h) {
    return (cosmos_operand){h, 0, 0, COSMOS_OPERAND_SET, 0};
}

static cosmos_shape shape(cosmos_context *ctx, cosmos_handle h, uint32_t kind, int dimension) {
    cosmos_shape value;
    OK(cosmos_v1_shape(ctx, h, &value));
    CHECK(value.kind == kind && value.dimension == dimension);
    return value;
}

static void gap(cosmos_context *ctx, cosmos_handle h, int x, int y, uint64_t limit) {
    cosmos_handle p, d;
    int32_t order = 99;
    OK(cosmos_v1_point(ctx, (cosmos_point){x,y}, &p));
    OK(cosmos_v1_distance_between(ctx, set(h), set(p), &d));
    CHECK(d != 0);
    OK(cosmos_v1_release(ctx, p));
    OK(cosmos_v1_compare_distance(ctx, d, limit, &order));
    CHECK(order == 0);
    OK(cosmos_v1_release(ctx, d));
}

static cosmos_handle boundary(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, int dimension) {
    cosmos_handle h;
    OK(cosmos_v1_intersect_boundaries(ctx, a, b, &h));
    const cosmos_shape value = shape(ctx, h, COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION, dimension);
    CHECK(value.walks == 0 && value.components == 0);
    return h;
}

static cosmos_handle pad(cosmos_context *ctx, uint32_t diameter) {
    const cosmos_round_support disk = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,diameter};
    cosmos_handle h;
    OK(cosmos_v1_round_union(ctx, &disk, 1, &h));
    return h;
}

static void split(cosmos_context *ctx, cosmos_handle h, int curves, int points, cosmos_handle parts[3]) {
    OK(cosmos_v1_take_parts(ctx, h, parts));
    CHECK(parts[0] == 0 && parts[1] != parts[2]);
    STATUS(cosmos_v1_release(ctx, h), COSMOS_BAD_HANDLE);
    shape(ctx, parts[1], COSMOS_KIND_EROSION_CURVES, curves);
    shape(ctx, parts[2], COSMOS_KIND_EROSION_POINTS, points);
}

static void drop_parts(cosmos_context *ctx, const cosmos_handle parts[3]) {
    OK(cosmos_v1_release(ctx, parts[1]));
    OK(cosmos_v1_release(ctx, parts[2]));
}

static cosmos_handle wires(cosmos_context *ctx) {
    const cosmos_fragment paths[] = {
        {{-9,0},{9,0},{0,0},COSMOS_SEGMENT},
        {{-9,3},{9,3},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour contours[] = {{0,1,COSMOS_CONTOUR_OPEN},{1,1,COSMOS_CONTOUR_OPEN}};
    cosmos_handle h;
    OK(cosmos_v1_wire(ctx, paths, 2, contours, 2, &h));
    return h;
}

/* 正则交只含直径，普通交还含独立切点，单取边界时只剩三个点。 */
static void crossing(cosmos_context *ctx) {
    const cosmos_handle wire = wires(ctx), disk = pad(ctx, 6);
    cosmos_handle outside, parts[3], out = 73;
    STATUS(cosmos_v1_difference(ctx, disk, wire, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_union(ctx, disk, wire, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_xor(ctx, wire, disk, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_intersect_boundaries(ctx, wire, wire, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 73);
    OK(cosmos_v1_difference(ctx, wire, disk, &outside));
    shape(ctx, outside, COSMOS_KIND_EROSION_CURVES, 1);
    gap(ctx, outside, 0, 0, 3);
    gap(ctx, outside, 0, 3, 0);
    gap(ctx, outside, -3, 0, 0);
    OK(cosmos_v1_release(ctx, outside));
    for (int swap = 0; swap < 2; ++swap) {
        const cosmos_handle a = swap ? wire : disk, b = swap ? disk : wire;
        cosmos_handle inside, all;
        OK(cosmos_v1_intersection(ctx, a, b, &inside));
        shape(ctx, inside, COSMOS_KIND_EROSION_CURVES, 1);
        gap(ctx, inside, 0, 3, 3);
        gap(ctx, inside, 9, 0, 6);
        OK(cosmos_v1_release(ctx, inside));
        OK(cosmos_v1_intersection_all(ctx, a, b, &all));
        shape(ctx, all, COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION, 1);
        gap(ctx, all, 0, 3, 0);
        gap(ctx, all, 0, 0, 0);
        const cosmos_rational frame[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
        const uint32_t words[] = {1,1,1,1,1};
        STATUS(cosmos_v1_project(ctx, all, frame, words, ARRAY_SIZE(words), &out), COSMOS_BAD_HANDLE);
        STATUS(cosmos_v1_measure(ctx, all, 20, &out), COSMOS_BAD_HANDLE);
        CHECK(out == 73);
        split(ctx, all, 1, 0, parts);
        gap(ctx, parts[1], 0, 3, 3);
        CHECK(shape(ctx, parts[2], COSMOS_KIND_EROSION_POINTS, 0).points == 1);
        gap(ctx, parts[2], 0, 3, 0);
        drop_parts(ctx, parts);
        const cosmos_handle h = boundary(ctx, a, b, 0);
        if (swap) {
            OK(cosmos_v1_release(ctx, disk));
            OK(cosmos_v1_release(ctx, wire));
        }
        gap(ctx, h, 0, 0, 3);
        split(ctx, h, -1, 0, parts);
        CHECK(shape(ctx, parts[2], COSMOS_KIND_EROSION_POINTS, 0).points == 3);
        gap(ctx, parts[2], 3, 0, 0);
        gap(ctx, parts[2], -3, 0, 0);
        gap(ctx, parts[2], 0, 3, 0);
        drop_parts(ctx, parts);
    }
}

/* 孔壁整圆既是材料的真实边界，也属于闭材料。 */
static void shared(cosmos_context *ctx) {
    const cosmos_handle disk = disk3(ctx), outer = pad(ctx, 12);
    cosmos_handle rim, ring, h, parts[3];
    OK(cosmos_v1_boundary(ctx, disk, &rim));
    OK(cosmos_v1_difference(ctx, outer, disk, &ring));
    OK(cosmos_v1_intersection(ctx, rim, disk, &h));
    shape(ctx, h, COSMOS_KIND_WIRE, 1);
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_intersection_all(ctx, disk, rim, &h));
    shape(ctx, h, COSMOS_KIND_WIRE_INTERSECTION, 1);
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_difference(ctx, rim, ring, &h));
    shape(ctx, h, COSMOS_KIND_EROSION_CURVES, -1);
    OK(cosmos_v1_release(ctx, h));
    const cosmos_handle sources[][2] = {
        {ring,rim}, {ring,disk}, {disk,ring}, {rim,disk}, {disk,rim}, {disk,disk}, {ring,ring}
    };
    for (uint32_t i = 0; i < ARRAY_SIZE(sources); ++i) {
        h = boundary(ctx, sources[i][0], sources[i][1], 1);
        gap(ctx, h, 0, 0, 3);
        gap(ctx, h, 0, 6, sources[i][0] == sources[i][1] && sources[i][0] == ring ? 0 : 3);
        split(ctx, h, 1, -1, parts);
        gap(ctx, parts[1], -3, 0, 0);
        drop_parts(ctx, parts);
    }
    const cosmos_handle box = rect(ctx, -1, -1, 1, 1);
    h = boundary(ctx, box, disk, -1);
    cosmos_handle none = 92;
    OK(cosmos_v1_distance_between(ctx, set(h), set(disk), &none));
    CHECK(none == 0);
    split(ctx, h, -1, -1, parts);
    drop_parts(ctx, parts);
    OK(cosmos_v1_release(ctx, box));
    OK(cosmos_v1_release(ctx, rim));
    OK(cosmos_v1_release(ctx, disk));
    OK(cosmos_v1_release(ctx, outer));
    OK(cosmos_v1_release(ctx, ring));
}

static void transfer(cosmos_context *ctx) {
    const cosmos_handle wire = wires(ctx), disk = pad(ctx, 6);
    const cosmos_handle h = boundary(ctx, wire, disk, 0);
    cosmos_handle out = 85, parts[3] = {81,82,83}, last = 0;
    for (uint32_t i = 3; i < COSMOS_MAX_OBJECTS - 1; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    STATUS(cosmos_v1_take_parts(ctx, h, parts), COSMOS_LIMIT);
    CHECK(parts[0] == 81 && parts[1] == 82 && parts[2] == 83);
    shape(ctx, h, COSMOS_KIND_ALGEBRAIC_WIRE_INTERSECTION, 0);
    OK(cosmos_v1_release(ctx, last));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_intersection(ctx, disk, wire, &out), COSMOS_CANCELLED);
    STATUS(cosmos_v1_intersection_all(ctx, wire, disk, &out), COSMOS_CANCELLED);
    STATUS(cosmos_v1_intersect_boundaries(ctx, wire, disk, &out), COSMOS_CANCELLED);
    CHECK(out == 85);
    split(ctx, h, -1, 0, parts);
    drop_parts(ctx, parts);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    crossing(ctx);
    shared(ctx);
    transfer(ctx);
    OK(cosmos_v1_close(ctx));
    puts("代数线面裁剪、真边界共段和孤点、距离、取消与移交通过");
    return 0;
}
