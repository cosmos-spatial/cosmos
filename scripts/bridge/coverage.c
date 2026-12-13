#include "round-trace-test.h"
#include <stddef.h>

typedef cosmos_coverage_span span_row;
typedef cosmos_coverage_source source_row;
typedef cosmos_handle handle;

_Static_assert(sizeof(span_row) == 216 && offsetof(span_row, left_depth) == 208, "coverage span");
_Static_assert(sizeof(source_row) == 12 && offsetof(source_row, reversed) == 8, "coverage source");

static handle select_area(cosmos_context *ctx, const handle *regions, uint32_t n, uint32_t rule, uint32_t k) {
    handle h;
    cosmos_shape s;
    OK(cosmos_v1_region_coverage(ctx, regions, n, rule, k, &h));
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.kind == COSMOS_KIND_ALGEBRAIC_REGION);
    return h;
}

static handle trace(cosmos_context *ctx, const handle *regions, uint32_t n, uint32_t rule, uint32_t k, cosmos_shape *s) {
    handle h;
    OK(cosmos_v1_trace_region_coverage(ctx, regions, n, rule, k, &h));
    OK(cosmos_v1_shape(ctx, h, s));
    CHECK(s->kind == COSMOS_KIND_COVERAGE_TRACE && !s->points && !s->components);
    CHECK(s->edges ? (s->dimension == 2 && s->walks) : (s->dimension == -1 && !s->walks));
    return h;
}

static void same(cosmos_context *ctx, handle a, handle b) {
    handle delta;
    cosmos_shape s;
    OK(cosmos_v1_xor(ctx, a, b, &delta));
    OK(cosmos_v1_shape(ctx, delta, &s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY);
    OK(cosmos_v1_release(ctx, delta));
}

static void check_empty(cosmos_context *ctx, handle h) {
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx, h, &s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY && !s.edges && !s.walks);
    OK(cosmos_v1_release(ctx, h));
}

static void strips(cosmos_context *ctx) {
    const handle a = rect(ctx, 0, 0, 8, 6), b = rect(ctx, 2, 0, 10, 6), c = rect(ctx, 4, 0, 12, 6);
    handle middle;
    OK(cosmos_v1_offset(ctx, b, 0, &middle));
    const handle rows[] = {a, middle, c};
    const handle exact = select_area(ctx, rows, 3, COSMOS_COVERAGE_EXACTLY, 2);
    const handle multi = select_area(ctx, rows, 3, COSMOS_COVERAGE_AT_LEAST, 2);
    const handle odd = select_area(ctx, rows, 3, COSMOS_COVERAGE_ODD, 0);
    const handle left = rect(ctx, 2, 0, 4, 6), right = rect(ctx, 8, 0, 10, 6);
    handle expected, ab, abc;
    OK(cosmos_v1_union(ctx, left, right, &expected));
    same(ctx, exact, expected);
    same(ctx, multi, b);
    OK(cosmos_v1_xor(ctx, a, middle, &ab));
    OK(cosmos_v1_xor(ctx, ab, c, &abc));
    same(ctx, odd, abc);
    /* 恰好一层时，入选面可能比相邻未选面更浅。内部竖边在成品上反向。 */
    cosmos_shape shape;
    const handle once = trace(ctx, rows, 2, COSMOS_COVERAGE_EXACTLY, 1, &shape);
    uint32_t inside = 0;
    for (uint64_t p = 0; p < shape.edges; ++p) {
        span_row row;
        OK(cosmos_v1_coverage_span(ctx, once, p, 0, &row));
        if (row.right_depth == 2) ++inside;
        for (uint64_t i = 0; i < row.span_count; ++i) {
            if (i) OK(cosmos_v1_coverage_span(ctx, once, p, i, &row));
            CHECK(row.left_depth == 1 && (row.right_depth == 0 || row.right_depth == 2));
            CHECK(row.source_count == 1);
            source_row item;
            OK(cosmos_v1_coverage_source(ctx, once, p, i, 0, &item));
            CHECK(item.reversed == (uint32_t)(row.right_depth == 2));
        }
    }
    CHECK(inside == 2);
    handle single;
    OK(cosmos_v1_take_coverage_region(ctx, once, &single));
    same(ctx, single, ab);
    OK(cosmos_v1_release(ctx, single));
    check_empty(ctx, select_area(ctx, rows, 3, COSMOS_COVERAGE_AT_LEAST, UINT32_MAX));
    check_empty(ctx, select_area(ctx, NULL, 0, COSMOS_COVERAGE_ODD, 0));
    cosmos_shape s;
    check_empty(ctx, trace(ctx, NULL, 0, COSMOS_COVERAGE_EXACTLY, 2, &s));
    const handle all[] = {a,b,c,middle,left,right,expected,ab,abc};
    for (uint32_t i = 0; i < ARRAY_SIZE(all); ++i) OK(cosmos_v1_release(ctx, all[i]));
    const handle results[] = {exact,multi,odd};
    for (uint32_t i = 0; i < ARRAY_SIZE(results); ++i) {
        cosmos_location where;
        OK(cosmos_v1_locate(ctx, results[i], (cosmos_point){6,3}, &where));
        CHECK(where == (i ? COSMOS_INTERIOR : COSMOS_EXTERIOR));
        OK(cosmos_v1_release(ctx, results[i]));
    }
}

static void neighbors(cosmos_context *ctx) {
    const handle a = rect(ctx, 0, 0, 5, 6), b = rect(ctx, 5, 0, 9, 6);
    handle neighbor;
    OK(cosmos_v1_offset(ctx, b, 0, &neighbor));
    const handle rows[] = {a,neighbor,a};
    check_empty(ctx, select_area(ctx, rows, 2, COSMOS_COVERAGE_AT_LEAST, 2));
    cosmos_shape s;
    const handle h = trace(ctx, rows, 3, COSMOS_COVERAGE_EXACTLY, 2, &s);
    CHECK(s.edges == 4 && s.walks == 1);
    uint32_t wall = 0;
    for (uint64_t p = 0; p < s.edges; ++p) {
        span_row span;
        OK(cosmos_v1_coverage_span(ctx, h, p, 0, &span));
        CHECK(span.left_depth == 2 && span.walk == 0 && span.next < 4 && !span.reserved);
        CHECK(span.span_count == 1 && span.kind == COSMOS_SEGMENT);
        CHECK(span.right_depth <= 1 && span.source_count == 2u + span.right_depth);
        source_row first, last;
        OK(cosmos_v1_coverage_source(ctx, h, p, 0, 0, &first));
        OK(cosmos_v1_coverage_source(ctx, h, p, 0, span.source_count - 1, &last));
        CHECK(!first.input && last.input == 2 && !first.reversed && !last.reversed);
        CHECK(first.edge < 4 && last.edge == first.edge);
        if (span.right_depth) {
            source_row reverse;
            OK(cosmos_v1_coverage_source(ctx, h, p, 0, 1, &reverse));
            CHECK(reverse.input == 1 && reverse.edge < 4 && reverse.reversed == 1);
            ++wall;
        }
    }
    CHECK(wall == 1);
    handle area;
    OK(cosmos_v1_take_coverage_region(ctx, h, &area));
    same(ctx, area, a);
    OK(cosmos_v1_release(ctx, area));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, neighbor));
    OK(cosmos_v1_release(ctx, b));
}

static void changing_depth(cosmos_context *ctx) {
    /* 圆周半径为 sqrt(8)，缓冲半径为 4，外圆与 y=1 有两个四次切点。 */
    const cosmos_round_support circle = {{2,2},{0,0},{0,0},COSMOS_ROUND_CIRCLE,8};
    handle disk, area;
    OK(cosmos_v1_round_union(ctx, &circle, 1, &disk));
    const handle mask = rect(ctx, -9, 1, 9, 9);
    const handle inputs[] = {mask, disk, mask};
    cosmos_shape s;
    const handle h = trace(ctx, inputs, 3, COSMOS_COVERAGE_AT_LEAST, 2, &s);
    CHECK(s.edges == 4);
    OK(cosmos_v1_release(ctx, disk));
    OK(cosmos_v1_release(ctx, mask));
    uint32_t split = 0;
    for (uint64_t p = 0; p < s.edges; ++p) {
        span_row row;
        OK(cosmos_v1_coverage_span(ctx, h, p, 0, &row));
        if (row.span_count == 1) continue;
        CHECK(row.span_count == 3);
        ++split;
        for (uint64_t i = 0; i < 3; ++i) {
            if (i) {
                span_row next;
                OK(cosmos_v1_coverage_span(ctx, h, p, i, &next));
                same_knot(ctx, row.coordinates[2], next.coordinates[0]);
                same_knot(ctx, row.coordinates[3], next.coordinates[1]);
                cosmos_scalar_info info;
                OK(cosmos_v1_scalar_info(ctx, next.coordinates[0], &info));
                CHECK(info.form == COSMOS_SCALAR_GENERAL);
                row = next;
            }
            const uint32_t extra = i == 1;
            CHECK(row.kind == COSMOS_SEGMENT && row.source_count == 2);
            CHECK(row.left_depth == 2 + extra && row.right_depth == extra);
            source_row a, b;
            OK(cosmos_v1_coverage_source(ctx, h, p, i, 0, &a));
            OK(cosmos_v1_coverage_source(ctx, h, p, i, 1, &b));
            CHECK(!a.input && b.input == 2 && a.edge == b.edge && !a.reversed && !b.reversed);
        }
    }
    CHECK(split == 1);
    OK(cosmos_v1_take_coverage_region(ctx, h, &area));
    const handle original = rect(ctx, -9, 1, 9, 9);
    same(ctx, area, original);
    OK(cosmos_v1_release(ctx, area));
    OK(cosmos_v1_release(ctx, original));
}

static void failures(cosmos_context *ctx) {
    const handle a = rect(ctx, -5, 0, 5, 10), b = rect(ctx, 0, 0, 10, 10);
    handle stale = rect(ctx, 1, 1, 2, 2), out = 78;
    OK(cosmos_v1_release(ctx, stale));
    const handle invalid[] = {a,stale};
    STATUS(cosmos_v1_region_coverage(ctx, NULL, 0, COSMOS_COVERAGE_AT_LEAST, 0, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_trace_region_coverage(ctx, invalid, 2, COSMOS_COVERAGE_EXACTLY, 0, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_region_coverage(ctx, &a, 1, COSMOS_COVERAGE_ODD, 1, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_trace_region_coverage(ctx, &a, 1, 3, 1, &out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_region_coverage(ctx, invalid, 2, COSMOS_COVERAGE_AT_LEAST, 4, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_trace_region_coverage(ctx, invalid, 2, COSMOS_COVERAGE_EXACTLY, 4, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 78);
    const handle rows[] = {a,b};
    cosmos_shape s;
    const handle h = trace(ctx, rows, 2, COSMOS_COVERAGE_ODD, 0, &s);
    handle chain;
    OK(cosmos_v1_trace_mixed_region_chain(ctx, a, NULL, 0, &chain));
    STATUS(cosmos_v1_take_coverage_region(ctx, chain, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_take_mixed_region(ctx, h, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_take_round_region(ctx, h, &out), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx, chain));
    span_row span;
    OK(cosmos_v1_coverage_span(ctx, h, 0, 0, &span));
    const cosmos_scalar saved = span.coordinates[0];
    cosmos_scalar fake = saved;
    cosmos_scalar_info info;
    fake.table = 19;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_BAD_HANDLE);
    fake = saved;
    fake.row = UINT64_MAX;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
    span.source_count = 456;
    STATUS(cosmos_v1_coverage_span(ctx, h, UINT64_MAX, 0, &span), COSMOS_RANGE);
    STATUS(cosmos_v1_coverage_span(ctx, h, 0, UINT64_MAX, &span), COSMOS_RANGE);
    source_row source = {42,0,0};
    STATUS(cosmos_v1_coverage_source(ctx, h, 0, 0, UINT64_MAX, &source), COSMOS_RANGE);
    CHECK(span.source_count == 456 && source.input == 42 && out == 78);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    handle last = 0;
    for (uint32_t i = 3; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    STATUS(cosmos_v1_take_coverage_region(ctx, h, &out), COSMOS_LIMIT);
    OK(cosmos_v1_release(ctx, last));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_region_coverage(ctx, rows, 2, COSMOS_COVERAGE_ODD, 0, &out), COSMOS_CANCELLED);
    STATUS(cosmos_v1_trace_region_coverage(ctx, rows, 2, 4, 1, &out), COSMOS_CANCELLED);
    CHECK(out == 78);
    OK(cosmos_v1_scalar_info(ctx, saved, &info));
    OK(cosmos_v1_coverage_span(ctx, h, 0, 0, &span));
    OK(cosmos_v1_coverage_source(ctx, h, 0, 0, 0, &source));
    CHECK((span.left_depth & 1) && !(span.right_depth & 1) && source.input < 2);
    OK(cosmos_v1_take_coverage_region(ctx, h, &out));
    STATUS(cosmos_v1_scalar_info(ctx, saved, &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_coverage_span(ctx, h, 0, 0, &span), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_shape(ctx, out, &s));
    CHECK(s.kind == COSMOS_KIND_ALGEBRAIC_REGION && s.dimension == 2);
    OK(cosmos_v1_release(ctx, out));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    strips(ctx);
    neighbors(ctx);
    changing_depth(ctx);
    failures(ctx);
    OK(cosmos_v1_close(ctx));
    puts("按开面覆盖选材、重复位置、反向共边、四次切点、双侧深度和移交通过");
    return 0;
}
