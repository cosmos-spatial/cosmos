#ifndef COSMOS_ROUND_TRACE_TEST_H
#define COSMOS_ROUND_TRACE_TEST_H

#include "query-test.h"
#include <string.h>

static void same_part(cosmos_context *ctx, cosmos_scalar a, cosmos_scalar b, uint32_t part, uint32_t index) {
    uint32_t x[20], y[20];
    cosmos_rational u, v;
    OK(cosmos_v1_scalar_words(ctx, a, part, index, x, ARRAY_SIZE(x), &u));
    OK(cosmos_v1_scalar_words(ctx, b, part, index, y, ARRAY_SIZE(y), &v));
    CHECK(u.sign == v.sign && u.numerator_words == v.numerator_words && u.denominator_words == v.denominator_words);
    CHECK(u.denominator_words > 0 && u.numerator_words + u.denominator_words <= ARRAY_SIZE(x));
    CHECK(!memcmp(x, y, (u.numerator_words + u.denominator_words) * sizeof(*x)));
}

/* 同一内部切点直接复用两侧的实际系数，不靠显示值判断两段相接。 */
static void same_knot(cosmos_context *ctx, cosmos_scalar a, cosmos_scalar b) {
    cosmos_scalar_info x, y;
    OK(cosmos_v1_scalar_info(ctx, a, &x));
    OK(cosmos_v1_scalar_info(ctx, b, &y));
    CHECK(x.form == COSMOS_SCALAR_GENERAL && x.form == y.form);
    CHECK(x.source_roots == y.source_roots && x.source_roots <= 4);
    for (uint32_t i = 0; i < x.source_roots; ++i) same_part(ctx, a, b, COSMOS_SOURCE_ROOT, i);
    for (uint32_t mask = 0; mask < (1u << x.source_roots); ++mask)
        for (uint32_t part = COSMOS_CONSTANT; part <= COSMOS_DENOMINATOR; ++part)
            same_part(ctx, a, b, part, mask);
}

#endif
