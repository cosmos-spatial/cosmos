#include "query-test.h"
#include <stddef.h>

static const cosmos_rational frame[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};

static cosmos_handle project(cosmos_context *ctx, cosmos_handle area) {
    cosmos_handle output = 0;
    OK(cosmos_v1_project_algebraic(ctx, area, frame, unit, ARRAY_SIZE(unit), &output));
    CHECK(output && output != area);
    OK(cosmos_v1_release(ctx, area));
    return output;
}

/* 半径 4+√8 的圆盘沿 y=1 截得的上部材料，投影两端为 ±√(23+16√2)。 */
static cosmos_handle cap(cosmos_context *ctx) {
    const cosmos_round_support circle = {{2,2},{0,0},{0,0},COSMOS_ROUND_CIRCLE,8};
    cosmos_handle disk, clipped;
    OK(cosmos_v1_round_union(ctx, &circle, 1, &disk));
    const cosmos_handle clip = rect(ctx, -10, 1, 10, 10);
    OK(cosmos_v1_intersection(ctx, disk, clip, &clipped));
    OK(cosmos_v1_release(ctx, disk));
    OK(cosmos_v1_release(ctx, clip));
    return project(ctx, clipped);
}

_Static_assert(sizeof(cosmos_projection_endpoint) == 24, "endpoint");
_Static_assert(offsetof(cosmos_projection_endpoint, end) == 16, "endpoint.end");
_Static_assert(sizeof(cosmos_algebraic_projection_interval) == 32, "interval");
_Static_assert(offsetof(cosmos_algebraic_projection_interval, nodes) == 16, "interval.nodes");

static cosmos_projection_endpoint at(cosmos_handle h, uint64_t row, uint32_t end) {
    return (cosmos_projection_endpoint){h, row, end, 0};
}

static void integer(cosmos_context *ctx, cosmos_projection_endpoint p, int64_t n, int expected) {
    int32_t order = 9;
    OK(cosmos_v1_algebraic_projection_compare_integer(ctx, p, n, &order));
    CHECK(order == expected);
}

static void compare(cosmos_context *ctx, cosmos_projection_endpoint a,
                    cosmos_projection_endpoint b, int expected) {
    int32_t order = 9;
    OK(cosmos_v1_algebraic_projection_compare(ctx, a, b, &order));
    CHECK(order == expected);
}

static void rows(cosmos_context *ctx, cosmos_handle h, uint64_t count, int ox, int dx) {
    cosmos_projection_info info;
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, h, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_PROJECTION);
    OK(cosmos_v1_projection_info(ctx, h, &info));
    CHECK(info.count == count);
    CHECK(rational_integer(ctx, info.frame[0]) == ox && rational_integer(ctx, info.frame[2]) == dx);
    CHECK(!rational_integer(ctx, info.frame[1]) && !rational_integer(ctx, info.frame[3]));
}

/* 系数只属于当前端点。先询问长度，再把正分母和分子幅值一并取回。 */
static cosmos_scalar nodes(cosmos_context *ctx, cosmos_projection_endpoint p) {
    cosmos_algebraic_projection_interval iv;
    OK(cosmos_v1_algebraic_projection_interval(ctx, p.owner, p.row, &iv));
    CHECK(!iv.is_point && !iv.reserved);
    const uint32_t n = iv.nodes[p.end];
    CHECK(iv.roots[p.end][0] < n && iv.roots[p.end][1] < n);
    cosmos_scalar last = {0};
    cosmos_distance_node node;
    uint32_t radicals = 0;
    for (uint32_t i = 0; i < n; ++i) {
        OK(cosmos_v1_algebraic_projection_node(ctx, p, i, &node));
        CHECK(!node.reserved && node.kind <= COSMOS_NODE_SQRT);
        if (node.kind == COSMOS_NODE_RATIONAL) {
            CHECK(node.left == UINT32_MAX && node.right == UINT32_MAX);
            cosmos_scalar_info info;
            cosmos_rational value;
            last = node.coefficient;
            CHECK(last.owner == p.owner);
            OK(cosmos_v1_scalar_info(ctx, last, &info));
            CHECK(info.form == COSMOS_SCALAR_RATIONAL);
            OK(cosmos_v1_scalar_words(ctx, last, COSMOS_CONSTANT, 0, NULL, 0, &value));
            uint32_t words[32];
            CHECK(value.denominator_words && (uint64_t)value.numerator_words + value.denominator_words <= ARRAY_SIZE(words));
            OK(cosmos_v1_scalar_words(ctx, last, COSMOS_CONSTANT, 0, words, ARRAY_SIZE(words), &value));
            CHECK(words[value.numerator_words + value.denominator_words - 1] != 0);
        } else {
            CHECK(!node.coefficient.owner && node.left < i);
            if (node.kind == COSMOS_NODE_SQRT) {
                CHECK(node.right == UINT32_MAX);
                ++radicals;
            } else {
                CHECK(node.right < i);
            }
        }
    }
    CHECK(last.owner && radicals);
    node.kind = 93;
    STATUS(cosmos_v1_algebraic_projection_node(ctx, p, n, &node), COSMOS_RANGE);
    CHECK(node.kind == 93);
    return last;
}

static void quartic(cosmos_context *ctx) {
    const cosmos_handle h = cap(ctx);
    rows(ctx, h, 1, 0, 1);
    const cosmos_projection_endpoint a = at(h, 0, 0), b = at(h, 0, 1);
    const cosmos_scalar saved = nodes(ctx, a);
    (void)nodes(ctx, b);
    integer(ctx, a, -7, 1);
    integer(ctx, a, -6, -1);
    integer(ctx, b, 6, 1);
    integer(ctx, b, 7, -1);
    integer(ctx, a, INT64_MIN, 1);
    integer(ctx, b, INT64_MAX, -1);
    compare(ctx, a, b, -1);

    const cosmos_rational reversed[] = {{1,1,1},{0,0,1},{-1,1,1},{0,0,1}};
    const uint32_t words[] = {3,1,1,2,1,1};
    cosmos_handle moved, back, out = 91;
    OK(cosmos_v1_projection_reframe(ctx, h, reversed, words, ARRAY_SIZE(words), &moved));
    rows(ctx, moved, 1, 3, -2);
    integer(ctx, at(moved,0,0), -2, 1);
    integer(ctx, at(moved,0,1), 5, -1);
    compare(ctx, at(moved,0,1), b, -1);
    STATUS(cosmos_v1_union(ctx, h, moved, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 91);
    OK(cosmos_v1_projection_reframe(ctx, moved, frame, unit, ARRAY_SIZE(unit), &back));
    OK(cosmos_v1_release(ctx, moved));
    compare(ctx, a, at(back,0,0), 0);
    compare(ctx, b, at(back,0,1), 0);
    OK(cosmos_v1_release(ctx, h));

    /* 复用槽位不能使旧端点和系数重新有效。 */
    OK(cosmos_v1_measure(ctx, back, 16, &out));
    cosmos_scalar_info info = {99,0,0,0};
    STATUS(cosmos_v1_scalar_info(ctx, saved, &info), COSMOS_BAD_HANDLE);
    CHECK(info.form == 99);
    int32_t order = 9;
    STATUS(cosmos_v1_algebraic_projection_compare(ctx, a, at(back,0,0), &order), COSMOS_BAD_HANDLE);
    CHECK(order == 9);
    OK(cosmos_v1_release(ctx, back));
    cosmos_measure_interval length;
    OK(cosmos_v1_measure_words(ctx, out, COSMOS_NANOMETRE, NULL, 0, &length));
    CHECK(length.requested_width_bits == 16 && length.lower_words && length.upper_words);
    OK(cosmos_v1_release(ctx, out));
}

static cosmos_handle pad(cosmos_context *ctx, int x) {
    cosmos_handle area;
    const cosmos_round_support item = {{x,0},{0,0},{0,0},COSMOS_ROUND_POINT,4};
    OK(cosmos_v1_round_union(ctx, &item, 1, &area));
    return project(ctx, area);
}

static void zero(cosmos_context *ctx, cosmos_handle image) {
    cosmos_handle length;
    OK(cosmos_v1_measure(ctx, image, 8, &length));
    OK(cosmos_v1_release(ctx, image));
    cosmos_measure_interval info;
    OK(cosmos_v1_measure_words(ctx, length, COSMOS_NANOMETRE, NULL, 0, &info));
    CHECK(!info.lower_words && !info.upper_words);
    OK(cosmos_v1_release(ctx, length));
}

/* 三块圆焊盘依次占用 [0,4]、[4,8] 和 [9,13]。 */
static void occupancy(cosmos_context *ctx) {
    const cosmos_handle a = pad(ctx,2), b = pad(ctx,6), c = pad(ctx,11);
    cosmos_handle united, point, empty, span, none;
    OK(cosmos_v1_union(ctx, a, c, &united));
    OK(cosmos_v1_intersection(ctx, a, b, &point));
    OK(cosmos_v1_intersection(ctx, b, c, &empty));
    cosmos_projection_comparison test;
    OK(cosmos_v1_projection_compare_gap(ctx, a, c, 5, &test));
    CHECK(test.has_pair && test.order == 0);
    OK(cosmos_v1_projection_compare_gap(ctx, a, a, 1, &test));
    CHECK(test.has_pair && test.order == -1);
    OK(cosmos_v1_projection_compare_gap(ctx, empty, b, 0, &test));
    CHECK(!test.has_pair && !test.order);
    OK(cosmos_v1_projection_closest_span(ctx, c, a, &span));
    OK(cosmos_v1_projection_closest_span(ctx, empty, c, &none));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_release(ctx, c));
    rows(ctx, united, 2, 0, 1);
    integer(ctx, at(united,1,0), 9, 0);
    integer(ctx, at(united,1,1), 13, 0);
    rows(ctx, span, 1, 0, 1);
    compare(ctx, at(united,0,1), at(span,0,0), 0);
    compare(ctx, at(united,1,0), at(span,0,1), 0);
    integer(ctx, at(span,0,0), 4, 0);
    OK(cosmos_v1_release(ctx, united));
    OK(cosmos_v1_release(ctx, span));
    cosmos_algebraic_projection_interval row;
    OK(cosmos_v1_algebraic_projection_interval(ctx, point, 0, &row));
    CHECK(row.is_point == 1);
    integer(ctx, at(point,0,0), 4, 0);
    rows(ctx, none, 0, 0, 1);
    zero(ctx, point);
    zero(ctx, empty);
    zero(ctx, none);
}

static void failure(cosmos_context *ctx) {
    const cosmos_handle h = pad(ctx,2), rect_h = rect(ctx,0,0,4,4);
    cosmos_handle ordinary, area, out = 97;
    OK(cosmos_v1_project(ctx, rect_h, frame, unit, ARRAY_SIZE(unit), &ordinary));
    STATUS(cosmos_v1_project_algebraic(ctx, rect_h, frame, unit, ARRAY_SIZE(unit), &out), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_round_union(ctx, NULL, 0, &area));
    STATUS(cosmos_v1_project(ctx, area, frame, unit, ARRAY_SIZE(unit), &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_union(ctx, h, ordinary, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_projection_closest_span(ctx, ordinary, h, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_difference(ctx, h, h, &out), COSMOS_BAD_HANDLE);
    const uint32_t invalid[] = {1,1,1,1,1,1};
    STATUS(cosmos_v1_project_algebraic(ctx, area, frame, invalid, ARRAY_SIZE(invalid), &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 97);
    cosmos_projection_interval old = {0};
    old.reserved = 7;
    STATUS(cosmos_v1_projection_interval(ctx, h, 0, &old), COSMOS_BAD_HANDLE);
    CHECK(old.reserved == 7);
    cosmos_algebraic_projection_interval row = {0};
    row.reserved = 9;
    STATUS(cosmos_v1_algebraic_projection_interval(ctx, ordinary, 0, &row), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_algebraic_projection_interval(ctx, h, UINT64_MAX, &row), COSMOS_RANGE);
    CHECK(row.reserved == 9);
    int32_t order = 9;
    cosmos_projection_endpoint p = at(h,0,1);
    STATUS(cosmos_v1_algebraic_projection_compare(ctx, p, at(h,0,2), &order), COSMOS_RANGE);
    p.reserved = 1;
    STATUS(cosmos_v1_algebraic_projection_compare_integer(ctx, p, 4, &order), COSMOS_BAD_ARGUMENT);
    CHECK(order == 9);
    p.reserved = 0;
    cosmos_cancel *cancel;
    OK(cosmos_v1_cancel_open(&cancel));
    OK(cosmos_v1_set_cancel(ctx, cancel));
    OK(cosmos_v1_cancel_request(cancel));
    STATUS(cosmos_v1_project_algebraic(ctx, area, frame, unit, ARRAY_SIZE(unit), &out), COSMOS_CANCELLED);
    STATUS(cosmos_v1_algebraic_projection_compare_integer(ctx, p, 4, &order), COSMOS_CANCELLED);
    STATUS(cosmos_v1_algebraic_projection_compare(ctx, p, p, &order), COSMOS_CANCELLED);
    CHECK(out == 97 && order == 9);
    rows(ctx, h, 1, 0, 1);
    OK(cosmos_v1_algebraic_projection_interval(ctx, h, 0, &row));
    cosmos_distance_node node;
    OK(cosmos_v1_algebraic_projection_node(ctx, p, row.roots[1][0], &node));
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(cancel));
    OK(cosmos_v1_release(ctx, h));
    OK(cosmos_v1_release(ctx, rect_h));
    OK(cosmos_v1_release(ctx, ordinary));
    OK(cosmos_v1_release(ctx, area));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    quartic(ctx);
    occupancy(ctx);
    failure(ctx);
    OK(cosmos_v1_close(ctx));
    puts("代数投影、端点表达式、参数比较与同帧操作通过");
    return 0;
}
