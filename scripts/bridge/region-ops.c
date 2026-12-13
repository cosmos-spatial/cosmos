#include "query-test.h"
#include <math.h>

_Static_assert(sizeof(cosmos_region_step) == 16, "cosmos_region_step");
_Static_assert(sizeof(cosmos_projection_info) == 104, "cosmos_projection_info");
_Static_assert(sizeof(cosmos_projection_interval) == 56, "cosmos_projection_interval");
_Static_assert(sizeof(cosmos_measure_interval) == 24, "cosmos_measure_interval");

static cosmos_location locate(cosmos_context *ctx, cosmos_handle shape, int x, int y) {
    cosmos_location result = 9;
    OK(cosmos_v1_locate(ctx, shape, (cosmos_point){x, y}, &result));
    return result;
}

static cosmos_handle batch(cosmos_context *ctx) {
    const cosmos_handle seed = rect(ctx, 0, 0, 10, 10);
    const cosmos_handle cut = rect(ctx, 2, 2, 8, 8);
    const cosmos_handle repeated[] = {seed, seed, cut};
    cosmos_handle value;
    OK(cosmos_v1_boolean_many(ctx, COSMOS_XOR, repeated, 3, &value));
    CHECK(locate(ctx, value, 1, 1) == COSMOS_EXTERIOR && locate(ctx, value, 5, 5) == COSMOS_INTERIOR);
    OK(cosmos_v1_release(ctx, value));
    value = 99;
    STATUS(cosmos_v1_boolean_many(ctx, COSMOS_INTERSECTION, NULL, 0, &value), COSMOS_BAD_ARGUMENT);
    CHECK(value == 99);
    OK(cosmos_v1_boolean_many(ctx, COSMOS_UNION, NULL, 0, &value));
    CHECK(locate(ctx, value, 1, 1) == COSMOS_EXTERIOR);
    OK(cosmos_v1_release(ctx, value));
    OK(cosmos_v1_region_chain(ctx, seed, NULL, 0, &value));
    CHECK(locate(ctx, value, 1, 1) == COSMOS_INTERIOR);
    OK(cosmos_v1_release(ctx, value));
    const cosmos_region_step forward[] = {{cut, COSMOS_UNION, 0}, {cut, COSMOS_DIFFERENCE, 0}};
    const cosmos_region_step reverse[] = {{cut, COSMOS_DIFFERENCE, 0}, {cut, COSMOS_UNION, 0}};
    cosmos_handle ring;
    OK(cosmos_v1_region_chain(ctx, seed, forward, 2, &ring));
    OK(cosmos_v1_region_chain(ctx, seed, reverse, 2, &value));
    CHECK(locate(ctx, ring, 5, 5) == COSMOS_EXTERIOR && locate(ctx, value, 5, 5) == COSMOS_INTERIOR);
    return ring;
}

static double scaled(const uint32_t *words, uint32_t length, uint64_t fraction) {
    double value = 0.0;
    CHECK(fraction < 1024);
    for (uint32_t i = length; i != 0; --i) value = ldexp(value, 32) + words[i - 1];
    return ldexp(value, -(int)fraction);
}

static void interval(cosmos_context *ctx, cosmos_handle value, cosmos_measure_unit unit, double target) {
    uint32_t words[128];
    cosmos_measure_interval info;
    OK(cosmos_v1_measure_words(ctx, value, unit, NULL, 0, &info));
    CHECK(info.requested_width_bits == 20 && info.unit == unit && info.lower_words + info.upper_words <= ARRAY_SIZE(words));
    STATUS(cosmos_v1_measure_words(ctx, value, unit, words, 1, &info), COSMOS_RANGE);
    CHECK(info.requested_width_bits == 20);
    OK(cosmos_v1_measure_words(ctx, value, unit, words, ARRAY_SIZE(words), &info));
    const double lower = scaled(words, info.lower_words, info.fraction_bits);
    const double upper = scaled(words + info.lower_words, info.upper_words, info.fraction_bits);
    CHECK(lower <= target + 1e-13 && target - 1e-13 <= upper && upper - lower <= ldexp(1.0, -20));
}

static void reflect(cosmos_context *ctx, cosmos_handle ring) {
    const cosmos_rational parameters[] = {{1, 1, 1}, {0, 0, 1}, {0, 0, 1}, {1, 1, 1}};
    const uint32_t words[] = {1, 1, 1, 1, 20, 1};
    cosmos_handle reflected;
    OK(cosmos_v1_transform(ctx, ring, COSMOS_REVERSE_ORIENTATION, parameters, words, ARRAY_SIZE(words), &reflected));
    OK(cosmos_v1_release(ctx, ring));
    CHECK(locate(ctx, reflected, 1, 19) == COSMOS_INTERIOR);
    CHECK(locate(ctx, reflected, 5, 15) == COSMOS_EXTERIOR);
    CHECK(locate(ctx, reflected, 5, 18) == COSMOS_BOUNDARY);
    CHECK(locate(ctx, reflected, 1, 1) == COSMOS_EXTERIOR);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, reflected, &shape));
    CHECK(shape.walks == 2);
    cosmos_handle measures;
    OK(cosmos_v1_measure(ctx, reflected, 20, &measures));
    OK(cosmos_v1_release(ctx, reflected));
    interval(ctx, measures, COSMOS_SQUARE_NANOMETRE, 64.0);
    interval(ctx, measures, COSMOS_NANOMETRE, 64.0);
}

static void projection(cosmos_context *ctx) {
    const cosmos_fragment segment[] = {{{2, -1}, {2, 1}, {0, 0}, COSMOS_SEGMENT}};
    const cosmos_exact_contour open[] = {{0, 1, COSMOS_CONTOUR_OPEN}};
    const cosmos_rational frame[] = {{0, 0, 1}, {0, 0, 1}, {1, 1, 1}, {0, 0, 1}};
    const uint32_t words[] = {1, 1, 1, 1, 1};
    cosmos_handle wire, projected;
    OK(cosmos_v1_wire(ctx, segment, 1, open, 1, &wire));
    OK(cosmos_v1_project(ctx, wire, frame, words, ARRAY_SIZE(words), &projected));
    cosmos_projection_info info;
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_info(ctx, projected, &info));
    CHECK(info.count == 1 && rational_integer(ctx, info.frame[2]) == 1);
    OK(cosmos_v1_projection_interval(ctx, projected, 0, &row));
    CHECK(row.is_point && rational_integer(ctx, row.endpoints[0]) == 2 && rational_integer(ctx, row.endpoints[1]) == 2);
    OK(cosmos_v1_release(ctx, projected));
    const cosmos_rational wide[] = {{1, 1, 21}, {0, 0, 1}, {1, 1, 1}, {0, 0, 1}};
    uint32_t wide_words[26] = {0};
    wide_words[0] = wide_words[1] = wide_words[21] = wide_words[22] = 1;
    wide_words[23] = wide_words[24] = wide_words[25] = 1;
    OK(cosmos_v1_project(ctx, wire, wide, wide_words, ARRAY_SIZE(wide_words), &projected));
    OK(cosmos_v1_release(ctx, wire));
    OK(cosmos_v1_projection_info(ctx, projected, &info));
    cosmos_rational q;
    uint32_t fetched[22];
    OK(cosmos_v1_scalar_words(ctx, info.frame[0], COSMOS_CONSTANT, 0, fetched, ARRAY_SIZE(fetched), &q));
    CHECK(q.numerator_words == 1 && q.denominator_words == 21 && fetched[0] == 1 && fetched[21] == 1);
}

static void curves(cosmos_context *ctx) {
    const cosmos_handle disk = disk3(ctx);
    cosmos_handle view, length;
    const cosmos_rational frame[] = {{0, 0, 1}, {0, 0, 1}, {1, 1, 1}, {1, 1, 1}};
    const uint32_t words[] = {1, 1, 1, 1, 1, 1};
    OK(cosmos_v1_project(ctx, disk, frame, words, ARRAY_SIZE(words), &view));
    cosmos_handle wire;
    OK(cosmos_v1_boundary(ctx, disk, &wire));
    OK(cosmos_v1_measure(ctx, wire, 20, &length));
    OK(cosmos_v1_release(ctx, wire));
    OK(cosmos_v1_release(ctx, disk));
    interval(ctx, length, COSMOS_NANOMETRE, 18.84955592153876);
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_interval(ctx, view, 0, &row));
    CHECK(!row.is_point);
    for (uint32_t i = 0; i < 2; ++i) {
        cosmos_scalar_info info;
        cosmos_rational q;
        uint32_t coeff[2];
        OK(cosmos_v1_scalar_info(ctx, row.endpoints[i], &info));
        CHECK(info.form == COSMOS_SCALAR_QUADRATIC && info.branch == (i == 0 ? -1 : 1));
        OK(cosmos_v1_scalar_words(ctx, row.endpoints[i], COSMOS_RADICAND, 0, coeff, 2, &q));
        CHECK(q.sign == 1 && q.numerator_words == 1 && q.denominator_words == 1 && coeff[0] == 9 && coeff[1] == 2);
    }
}

/* 读取 floor(bound * 2^32)。本组真值小于 2^32，按小端位取整，避免浮点抹掉低位。 */
static uint64_t lower_grid(const uint32_t *words, uint32_t count, uint64_t bits) {
    CHECK(bits >= 32 && count <= 128);
    uint64_t value = 0;
    for (uint32_t i = count * 32; i != 0 && i > bits - 32; --i) {
        CHECK(value <= UINT64_MAX / 2);
        value = (value << 1) | ((words[(i - 1) / 32] >> ((i - 1) % 32)) & 1u);
    }
    return value;
}

/* 在同一整数格上逐字做 upper - lower，再与 2^(fraction_bits-40) 比较。 */
static void width40(const uint32_t *words, cosmos_measure_interval info) {
    CHECK(info.fraction_bits >= 40);
    const uint64_t shift = info.fraction_bits - 40;
    const uint32_t n = info.lower_words > info.upper_words ? info.lower_words : info.upper_words;
    int order = shift / 32 >= n ? -1 : 0;
    uint64_t borrow = 0;
    for (uint32_t i = 0; i < n; ++i) {
        const uint64_t lo = (i < info.lower_words ? words[i] : 0u) + borrow;
        const uint64_t hi = i < info.upper_words ? words[info.lower_words + i] : 0u;
        const uint32_t delta = (uint32_t)((UINT64_C(1) << 32) + hi - lo);
        borrow = hi < lo ? 1u : 0u;
        const uint32_t limit = i == shift / 32 ? 1u << (shift % 32) : 0u;
        if (shift / 32 < n && delta != limit) order = delta > limit ? 1 : -1;
    }
    CHECK(borrow == 0 && order <= 0);
}

static void enclose(cosmos_context *ctx, cosmos_handle m, cosmos_measure_unit unit, uint64_t target) {
    uint32_t words[128] = { 12345 };
    cosmos_measure_interval size = {0}, info = {0};
    OK(cosmos_v1_measure_words(ctx, m, unit, NULL, 0, &size));
    CHECK(size.unit == unit && size.requested_width_bits == 40);
    CHECK(size.lower_words <= ARRAY_SIZE(words) && size.upper_words <= ARRAY_SIZE(words));
    const uint32_t count = size.lower_words + size.upper_words;
    CHECK(count <= ARRAY_SIZE(words));
    if (count != 0) {
        info.unit = 99;
        STATUS(cosmos_v1_measure_words(ctx, m, unit, words, count - 1, &info), COSMOS_RANGE);
        CHECK(info.unit == 99 && words[0] == 12345);
    }
    OK(cosmos_v1_measure_words(ctx, m, unit, words, ARRAY_SIZE(words), &info));
    CHECK(info.unit == unit && info.fraction_bits == size.fraction_bits && info.requested_width_bits == 40);
    CHECK(size.lower_words == info.lower_words && size.upper_words == info.upper_words);
    width40(words, info);
    CHECK(lower_grid(words, info.lower_words, info.fraction_bits) == target);
    CHECK(lower_grid(words + info.lower_words, info.upper_words, info.fraction_bits) == target);
    if (!target) CHECK(!count);
}

static void expanded_measure(cosmos_context *ctx) {
    /* 宽 10 高 6，外扩 2。面积 124 + 4π，边界长 32 + 4π。 */
    const cosmos_handle base = rect(ctx, 0, 0, 10, 6);
    cosmos_handle wide, m;
    OK(cosmos_v1_offset(ctx, base, 2, &wide));
    OK(cosmos_v1_release(ctx, base));
    OK(cosmos_v1_measure(ctx, wide, 40, &m));
    CHECK(locate(ctx, wide, 0, 0) == COSMOS_INTERIOR);
    OK(cosmos_v1_release(ctx, wide));
    cosmos_handle stale = 99;
    STATUS(cosmos_v1_measure(ctx, wide, 40, &stale), COSMOS_BAD_HANDLE);
    CHECK(stale == 99);
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, m, &shape));
    CHECK(shape.kind == COSMOS_KIND_MEASURE);
    enclose(ctx, m, COSMOS_SQUARE_NANOMETRE, UINT64_C(586548095522));
    enclose(ctx, m, COSMOS_NANOMETRE, UINT64_C(191411104290));
    OK(cosmos_v1_release(ctx, m));
}

static void length_part(cosmos_context *ctx, cosmos_handle report, uint64_t target) {
    cosmos_handle parts[3], m = 99;
    STATUS(cosmos_v1_measure(ctx, report, 40, &m), COSMOS_BAD_HANDLE);
    CHECK(m == 99);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    STATUS(cosmos_v1_measure(ctx, report, 40, &m), COSMOS_BAD_HANDLE);
    CHECK(m == 99);

    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_measure(ctx, parts[1], 40, &m), COSMOS_CANCELLED);
    CHECK(m == 99);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));

    OK(cosmos_v1_measure(ctx, parts[1], 40, &m));
    for (uint32_t i = 0; i < 3; ++i) OK(cosmos_v1_release(ctx, parts[i]));
    cosmos_measure_interval info = {0};
    info.unit = 99;
    uint32_t word = 456;
    STATUS(cosmos_v1_measure_words(ctx, m, COSMOS_SQUARE_NANOMETRE, &word, 1, &info), COSMOS_RANGE);
    CHECK(info.unit == 99 && word == 456);
    enclose(ctx, m, COSMOS_NANOMETRE, target);
    OK(cosmos_v1_release(ctx, m));
}

static void split_measure(cosmos_context *ctx) {
    const cosmos_handle plate = rect(ctx, -8, -8, 8, 8);
    const cosmos_handle disk = disk3(ctx);
    cosmos_handle frame, report;
    OK(cosmos_v1_difference(ctx, plate, disk, &frame));
    OK(cosmos_v1_intersection_all(ctx, frame, disk, &report));
    OK(cosmos_v1_release(ctx, frame));
    OK(cosmos_v1_release(ctx, plate));
    OK(cosmos_v1_release(ctx, disk));
    /* 共用孔壁的真实长度 6π。 */
    length_part(ctx, report, UINT64_C(80958226227));

    const cosmos_handle left = rect(ctx, 0, 0, 4, 4);
    const cosmos_handle right = rect(ctx, 4, 4, 8, 8);
    OK(cosmos_v1_intersection_all(ctx, left, right, &report));
    OK(cosmos_v1_release(ctx, left));
    OK(cosmos_v1_release(ctx, right));
    length_part(ctx, report, 0);

    const cosmos_handle bar = rect(ctx, 0, 0, 10, 2);
    OK(cosmos_v1_inset_all(ctx, bar, 1, &report));
    OK(cosmos_v1_release(ctx, bar));
    /* 半径一的圆心仅能沿 x∈[1,9], y=1 移动。 */
    length_part(ctx, report, UINT64_C(8) << 32);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    reflect(ctx, batch(ctx));
    projection(ctx);
    curves(ctx);
    expanded_measure(ctx);
    split_measure(ctx);
    OK(cosmos_v1_close(ctx));
    puts("区域批与链、含孔反射、精确投影、区域与拆分曲段有证度量通过");
    return 0;
}
