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

static cosmos_handle common(cosmos_context *ctx, cosmos_handle a, cosmos_handle b, int dimension) {
    cosmos_handle h;
    OK(cosmos_v1_intersection_all(ctx, a, b, &h));
    const cosmos_shape s = shape(ctx, h, COSMOS_KIND_ALGEBRAIC_INTERSECTION, dimension);
    CHECK(s.walks == (uint64_t)(dimension == COSMOS_DIM_AREA));
    return h;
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

static void separate(cosmos_context *ctx, cosmos_handle h, int area, int curves, int points, cosmos_handle parts[3]) {
    OK(cosmos_v1_take_parts(ctx, h, parts));
    STATUS(cosmos_v1_release(ctx, h), COSMOS_BAD_HANDLE);
    shape(ctx, parts[0], COSMOS_KIND_ALGEBRAIC_REGION, area);
    shape(ctx, parts[1], COSMOS_KIND_EROSION_CURVES, curves);
    shape(ctx, parts[2], COSMOS_KIND_EROSION_POINTS, points);
}

static void release_parts(cosmos_context *ctx, const cosmos_handle parts[3]) {
    for (int i = 2; i >= 0; --i) OK(cosmos_v1_release(ctx, parts[i]));
}

/* 两条走线共边，两盘外切，另一对圆盘相交成透镜。 */
static void mixed(cosmos_context *ctx) {
    const cosmos_round_support left[] = {
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT,4},
        {{30,0},{0,0},{0,0},COSMOS_ROUND_POINT,4},
        {{60,0},{0,0},{0,0},COSMOS_ROUND_POINT,4}
    };
    const cosmos_round_support right[] = {
        {{0,4},{10,4},{0,0},COSMOS_SEGMENT,4},
        {{34,0},{0,0},{0,0},COSMOS_ROUND_POINT,4},
        {{61,0},{0,0},{0,0},COSMOS_ROUND_POINT,4}
    };
    cosmos_handle a, b, parts[3], out = 73;
    OK(cosmos_v1_round_union(ctx, left, ARRAY_SIZE(left), &a));
    OK(cosmos_v1_round_union(ctx, right, ARRAY_SIZE(right), &b));
    const cosmos_handle h = common(ctx, a, b, COSMOS_DIM_AREA);
    STATUS(cosmos_v1_intersection_all(ctx, a, h, &out), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    gap(ctx, h, 5, 2, 0);
    gap(ctx, h, 32, 3, 3);
    gap(ctx, h, 60, 0, 0);
    const cosmos_rational frame[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
    const uint32_t words[] = {1,1,1,1,1};
    STATUS(cosmos_v1_project(ctx, h, frame, words, ARRAY_SIZE(words), &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_measure(ctx, h, 20, &out), COSMOS_BAD_HANDLE);
    const cosmos_operand object = {h,0,0,COSMOS_OPERAND_OBJECT,0};
    STATUS(cosmos_v1_distance_between(ctx, object, set(h), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 73);
    separate(ctx, h, 2, 1, 0, parts);
    STATUS(cosmos_v1_distance_between(ctx, set(h), set(parts[2]), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 73);
    cosmos_location where;
    OK(cosmos_v1_locate(ctx, parts[0], (cosmos_point){60,0}, &where));
    CHECK(where == COSMOS_INTERIOR);
    gap(ctx, parts[1], 5, 0, 2);
    gap(ctx, parts[2], 32, 0, 0);
    for (int i = 0; i < 2; ++i) {
        OK(cosmos_v1_measure(ctx, parts[i], 20, &out));
        OK(cosmos_v1_release(ctx, out));
    }
    release_parts(ctx, parts);
}

static void lower(cosmos_context *ctx) {
    const cosmos_handle box = rect(ctx, 0, 0, 10, 10);
    const cosmos_round_support pad = {{5,12},{0,0},{0,0},COSMOS_ROUND_POINT,4};
    cosmos_handle disk, expanded, empty, parts[3], out = 89;
    OK(cosmos_v1_round_union(ctx, &pad, 1, &disk));
    OK(cosmos_v1_offset(ctx, box, 2, &expanded));
    OK(cosmos_v1_round_union(ctx, NULL, 0, &empty));
    for (int swap = 0; swap != 2; ++swap) {
        const cosmos_handle h = common(ctx, swap ? disk : box, swap ? box : disk, 0);
        gap(ctx, h, 5, 10, 0);
        separate(ctx, h, -1, -1, 0, parts);
        release_parts(ctx, parts);
    }
    const cosmos_handle self = common(ctx, expanded, expanded, 2);
    OK(cosmos_v1_release(ctx, self));
    const cosmos_handle none = common(ctx, expanded, empty, -1);
    OK(cosmos_v1_distance_between(ctx, set(none), set(expanded), &out));
    CHECK(out == 0);
    separate(ctx, none, -1, -1, -1, parts);
    release_parts(ctx, parts);
    const cosmos_handle top = rect(ctx, 1, 12, 9, 16);
    const cosmos_handle edge = common(ctx, expanded, top, 1);
    OK(cosmos_v1_intersection(ctx, expanded, top, &out));
    shape(ctx, out, COSMOS_KIND_ALGEBRAIC_REGION, -1);
    OK(cosmos_v1_release(ctx, out));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    out = 89;
    STATUS(cosmos_v1_intersection_all(ctx, box, expanded, &out), COSMOS_CANCELLED);
    CHECK(out == 89);
    separate(ctx, edge, -1, 1, -1, parts);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    gap(ctx, parts[1], 5, 12, 0);
    release_parts(ctx, parts);
    OK(cosmos_v1_release(ctx, top));
    OK(cosmos_v1_release(ctx, empty));
    OK(cosmos_v1_release(ctx, disk));
    OK(cosmos_v1_release(ctx, expanded));
    OK(cosmos_v1_release(ctx, box));
}

static void two_slots(cosmos_context *ctx) {
    const cosmos_handle box = rect(ctx, 0, 0, 10, 10);
    cosmos_handle expanded, last = 0, parts[] = {78,79,80};
    OK(cosmos_v1_offset(ctx, box, 1, &expanded));
    const cosmos_handle h = common(ctx, box, expanded, 2);
    for (uint32_t i = 3; i < COSMOS_MAX_OBJECTS - 2; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    STATUS(cosmos_v1_take_parts(ctx, h, parts), COSMOS_LIMIT);
    CHECK(parts[0] == 78 && parts[1] == 79 && parts[2] == 80);
    shape(ctx, h, COSMOS_KIND_ALGEBRAIC_INTERSECTION, 2);
    OK(cosmos_v1_release(ctx, last));
    separate(ctx, h, 2, -1, -1, parts);
    release_parts(ctx, parts);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    mixed(ctx);
    lower(ctx);
    two_slots(ctx);
    OK(cosmos_v1_close(ctx));
    puts("代数区域普通交的面线点分项、真距离、低维接触和移交通过");
    return 0;
}
