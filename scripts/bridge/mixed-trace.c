#include "round-trace-test.h"
#include <stddef.h>

typedef cosmos_chain_span span_row;
typedef cosmos_chain_source source_row;
typedef cosmos_region_step step;

_Static_assert(sizeof(cosmos_chain_side) == 20 && sizeof(source_row) == 16, "chain rows");
_Static_assert(sizeof(span_row) == 248 && offsetof(span_row, left) == 208, "chain span");
_Static_assert(offsetof(span_row, right) == 228 && offsetof(source_row, reversed) == 12, "fields");

static cosmos_handle trace(cosmos_context *ctx, cosmos_handle seed, const step *steps, uint32_t size, cosmos_shape *s) {
    cosmos_handle report;
    OK(cosmos_v1_trace_mixed_region_chain(ctx, seed, steps, size, &report));
    OK(cosmos_v1_shape(ctx, report, s));
    CHECK(s->kind == COSMOS_KIND_MIXED_CHAIN_TRACE && !s->points && !s->components);
    CHECK(s->edges ? (s->dimension == 2 && s->walks) : (s->dimension == -1 && !s->walks));
    return report;
}

static uint32_t material(cosmos_chain_side side) {
    CHECK(side.has_write <= 1 && side.inverted <= 1);
    if (!side.has_write) CHECK(!side.input && !side.operation);
    else CHECK(side.operation <= COSMOS_DIFFERENCE);
    return (uint32_t)(side.has_write && side.operation == COSMOS_UNION) ^ side.inverted;
}

static span_row read_row(cosmos_context *ctx, cosmos_handle report, uint64_t p, uint64_t i, const cosmos_shape *s) {
    span_row row;
    OK(cosmos_v1_mixed_chain_span(ctx, report, p, i, &row));
    CHECK(row.span_count > i && row.source_count && row.walk < s->walks && row.next < s->edges && !row.reserved);
    CHECK(material(row.left) && !material(row.right));
    int64_t jump = 0;
    uint32_t prev = 0;
    for (uint64_t k = 0; k < row.source_count; ++k) {
        source_row item;
        OK(cosmos_v1_mixed_chain_source(ctx, report, p, i, k, &item));
        CHECK((!k || prev < item.input) && item.operation <= COSMOS_XOR && item.reversed <= 1);
        jump += item.reversed ? -1 : 1;
        prev = item.input;
    }
    CHECK(jump == (int64_t)row.left.depth - row.right.depth);
    return row;
}

static void compare_and_release(cosmos_context *ctx, cosmos_handle report, cosmos_handle expected) {
    cosmos_handle area, delta;
    cosmos_shape s;
    OK(cosmos_v1_take_mixed_region(ctx, report, &area));
    OK(cosmos_v1_shape(ctx, area, &s));
    CHECK(s.kind == COSMOS_KIND_ALGEBRAIC_REGION);
    OK(cosmos_v1_xor(ctx, area, expected, &delta));
    OK(cosmos_v1_shape(ctx, delta, &s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY);
    OK(cosmos_v1_release(ctx, delta));
    OK(cosmos_v1_release(ctx, area));
    OK(cosmos_v1_release(ctx, expected));
}

static void opposed(cosmos_context *ctx) {
    const cosmos_handle left = rect(ctx, -5, 0, 0, 6), right = rect(ctx, 0, 0, 5, 6);
    cosmos_handle wider, expected;
    OK(cosmos_v1_mixed_region_chain(ctx, right, NULL, 0, &wider));
    const step cut = {wider, COSMOS_DIFFERENCE, 0};
    cosmos_shape s;
    const cosmos_handle h = trace(ctx, left, &cut, 1, &s);
    OK(cosmos_v1_mixed_region_chain(ctx, left, &cut, 1, &expected));
    OK(cosmos_v1_release(ctx, left));
    OK(cosmos_v1_release(ctx, right));
    OK(cosmos_v1_release(ctx, wider));
    uint32_t matched = 0;
    for (uint64_t p = 0; p < s.edges; ++p) {
        span_row row = read_row(ctx, h, p, 0, &s);
        for (uint64_t i = 0; i < row.span_count; ++i) {
            if (i) row = read_row(ctx, h, p, i, &s);
            if (row.source_count == 1) continue;
            CHECK(row.source_count == 2 && row.left.depth == 1 && row.right.depth == 1);
            CHECK(row.left.has_write && row.left.input == 0 && row.left.operation == COSMOS_UNION);
            CHECK(row.right.has_write && row.right.input == 1 && row.right.operation == COSMOS_DIFFERENCE);
            CHECK(!row.left.inverted && !row.right.inverted);
            source_row a, b;
            OK(cosmos_v1_mixed_chain_source(ctx, h, p, i, 0, &a));
            OK(cosmos_v1_mixed_chain_source(ctx, h, p, i, 1, &b));
            CHECK(a.input == 0 && a.operation == COSMOS_UNION && !a.reversed && a.edge < 4);
            CHECK(b.input == 1 && b.operation == COSMOS_DIFFERENCE && b.reversed && b.edge < 4);
            ++matched;
        }
    }
    CHECK(matched == 1);
    compare_and_release(ctx, h, expected);
}

static void aliases_and_cuts(cosmos_context *ctx) {
    cosmos_shape s;
    cosmos_handle a = rect(ctx, 0, 0, 8, 6), b = rect(ctx, 4, 0, 12, 6);
    const step flip = {a, COSMOS_XOR, 0}, clear = {a, COSMOS_DIFFERENCE, 0};
    const step steps[] = {flip, clear, flip};
    cosmos_handle h = trace(ctx, a, steps, ARRAY_SIZE(steps), &s);
    CHECK(s.edges == 4);
    for (uint64_t p = 0; p < s.edges; ++p) {
        const span_row row = read_row(ctx, h, p, 0, &s);
        CHECK(row.span_count == 1 && row.source_count == 4 && row.left.depth == 4);
        CHECK(row.left.has_write && row.left.input == 2 && row.left.operation == COSMOS_DIFFERENCE);
        CHECK(row.left.inverted && !row.right.has_write && !row.right.depth);
        uint32_t original = 0;
        for (uint32_t k = 0; k < 4; ++k) {
            source_row item;
            OK(cosmos_v1_mixed_chain_source(ctx, h, p, 0, k, &item));
            if (!k) original = item.edge;
            CHECK(item.input == k && item.operation == (k ? steps[k-1].operation : COSMOS_UNION));
            CHECK(!item.reversed && item.edge == original && original < 4);
        }
    }
    OK(cosmos_v1_release(ctx, h));
    h = trace(ctx, a, &clear, 1, &s);
    CHECK(!s.edges);
    span_row missing = {0};
    STATUS(cosmos_v1_mixed_chain_span(ctx, h, 0, 0, &missing), COSMOS_RANGE);
    OK(cosmos_v1_release(ctx, h));

    const step plate = {b, COSMOS_UNION, 0};
    h = trace(ctx, a, &plate, 1, &s);
    CHECK(s.edges == 4);
    uint32_t split = 0;
    for (uint64_t p = 0; p < s.edges; ++p) {
        span_row row = read_row(ctx, h, p, 0, &s);
        if (row.span_count == 1) continue;
        ++split;
        CHECK(row.span_count == 3);
        for (uint64_t i = 0; i < 3; ++i) {
            if (i) {
                const span_row next = read_row(ctx, h, p, i, &s);
                same_knot(ctx, row.coordinates[2], next.coordinates[0]);
                same_knot(ctx, row.coordinates[3], next.coordinates[1]);
                row = next;
            }
            CHECK(row.source_count == (i == 1 ? 2u : 1u) && row.left.depth == row.source_count);
            source_row last;
            OK(cosmos_v1_mixed_chain_source(ctx, h, p, i, row.source_count - 1, &last));
            CHECK(row.left.has_write && row.left.input == last.input && row.left.operation == COSMOS_UNION);
        }
    }
    CHECK(split == 2);
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    compare_and_release(ctx, h, rect(ctx, 0, 0, 12, 6));
}

static void remote_and_arc(cosmos_context *ctx) {
    const cosmos_handle board = rect(ctx, -20, -20, 20, 20), remote = rect(ctx, 30, 0, 40, 6);
    const cosmos_round_support pad = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,7};
    cosmos_handle disk, empty;
    OK(cosmos_v1_round_union(ctx, &pad, 1, &disk));
    OK(cosmos_v1_round_union(ctx, NULL, 0, &empty));
    const step steps[] = {{remote, COSMOS_INTERSECTION, 0}, {disk, COSMOS_XOR, 0}};
    cosmos_shape s;
    const cosmos_handle h = trace(ctx, board, steps, 2, &s);
    CHECK(s.edges == 2);
    const cosmos_handle simple = trace(ctx, empty, &steps[1], 1, &s);
    CHECK(s.edges == 2);
    OK(cosmos_v1_release(ctx, board));
    OK(cosmos_v1_release(ctx, remote));
    OK(cosmos_v1_release(ctx, empty));
    uint32_t spans[2] = {0};
    for (uint64_t p = 0; p < s.edges; ++p) {
        const span_row head = read_row(ctx, h, p, 0, &s);
        const span_row alt = read_row(ctx, simple, p, 0, &s);
        /* 规范圆弧可保留辅助切点。两次排列的子片数各自由本报告给出。 */
        for (uint64_t i = 0; i < head.span_count; ++i) {
            const span_row row = read_row(ctx, h, p, i, &s);
            CHECK(row.kind == COSMOS_ARC_CCW && row.source_count == 1);
            CHECK(row.left.depth == 2 && row.right.depth == 1 && row.left.inverted && !row.right.inverted);
            CHECK(row.left.has_write && row.left.operation == COSMOS_INTERSECTION && row.left.input == 1);
            CHECK(row.right.has_write && row.right.operation == COSMOS_INTERSECTION && row.right.input == 1);
            same_knot(ctx, row.carrier[2], alt.carrier[2]);
            source_row item;
            OK(cosmos_v1_mixed_chain_source(ctx, h, p, i, 0, &item));
            CHECK(item.input == 2 && item.operation == COSMOS_XOR && !item.reversed);
            ++spans[0];
        }
        for (uint64_t i = 0; i < alt.span_count; ++i) {
            const span_row row = read_row(ctx, simple, p, i, &s);
            CHECK(row.kind == COSMOS_ARC_CCW && row.source_count == 1);
            CHECK(row.left.depth == 1 && !row.right.depth && row.left.inverted && !row.right.inverted);
            CHECK(!row.left.has_write && !row.right.has_write);
            same_knot(ctx, row.carrier[2], head.carrier[2]);
            source_row item;
            OK(cosmos_v1_mixed_chain_source(ctx, simple, p, i, 0, &item));
            CHECK(item.input == 1 && item.operation == COSMOS_XOR && !item.reversed);
            ++spans[1];
        }
    }
    printf("圆边各有 2 个规范片，先交再异或有 %u 个子片，直接异或有 %u 个子片\n", spans[0], spans[1]);
    OK(cosmos_v1_release(ctx, simple));
    compare_and_release(ctx, h, disk);
}

static void transfer(cosmos_context *ctx) {
    const cosmos_handle base = rect(ctx, 0, 0, 16, 16);
    cosmos_context *other;
    OK(cosmos_v1_open(&other));
    cosmos_shape s;
    const cosmos_handle h = trace(ctx, base, NULL, 0, &s);
    const cosmos_round_support pad = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,4};
    cosmos_handle old, out = 98, last = 0;
    OK(cosmos_v1_trace_round_union(ctx, &pad, 1, &old));
    STATUS(cosmos_v1_take_mixed_region(ctx, old, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_take_round_region(ctx, h, &out), COSMOS_BAD_HANDLE);
    CHECK(out == 98);
    OK(cosmos_v1_release(ctx, old));
    span_row row = read_row(ctx, h, 0, 0, &s);
    const cosmos_scalar saved = row.coordinates[0];
    cosmos_scalar fake = saved;
    cosmos_scalar_info info;
    fake.table = 16;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_BAD_HANDLE);
    fake = saved;
    fake.row = UINT64_MAX;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
    fake = saved;
    fake.field = 7;
    STATUS(cosmos_v1_scalar_info(ctx, fake, &info), COSMOS_RANGE);
    row.span_count = 92;
    STATUS(cosmos_v1_mixed_chain_span(other, h, 0, 0, &row), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_close(other));
    STATUS(cosmos_v1_mixed_chain_span(ctx, h, UINT64_MAX, 0, &row), COSMOS_RANGE);
    STATUS(cosmos_v1_mixed_chain_span(ctx, h, 0, UINT64_MAX, &row), COSMOS_RANGE);
    source_row item = {42,0,0,0};
    STATUS(cosmos_v1_mixed_chain_source(ctx, h, 0, 0, UINT64_MAX, &item), COSMOS_RANGE);
    STATUS(cosmos_v1_mixed_chain_source(ctx, base, 0, 0, 0, &item), COSMOS_BAD_HANDLE);
    CHECK(row.span_count == 92 && item.input == 42);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    for (uint32_t i = 2; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    STATUS(cosmos_v1_take_mixed_region(ctx, h, &out), COSMOS_LIMIT);
    OK(cosmos_v1_release(ctx, last));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_trace_mixed_region_chain(ctx, base, NULL, 0, &out), COSMOS_CANCELLED);
    CHECK(out == 98);
    OK(cosmos_v1_scalar_info(ctx, saved, &info));
    row = read_row(ctx, h, 0, 0, &s);
    CHECK(row.source_count == 1 && row.left.has_write && !row.left.input);
    OK(cosmos_v1_take_mixed_region(ctx, h, &out));
    STATUS(cosmos_v1_scalar_info(ctx, saved, &info), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_mixed_chain_span(ctx, h, 0, 0, &row), COSMOS_BAD_HANDLE);
    OK(cosmos_v1_shape(ctx, out, &s));
    CHECK(s.kind == COSMOS_KIND_ALGEBRAIC_REGION && s.edges == 4);
    OK(cosmos_v1_release(ctx, out));
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    opposed(ctx);
    aliases_and_cuts(ctx);
    remote_and_arc(ctx);
    transfer(ctx);
    OK(cosmos_v1_close(ctx));
    puts("混合链共段原边、两侧赋值、反向共边、换源、取消与成品移交通过");
    return 0;
}
