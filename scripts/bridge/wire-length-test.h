#ifndef COSMOS_WIRE_LENGTH_TEST_H
#define COSMOS_WIRE_LENGTH_TEST_H

#include "query-test.h"
#include <string.h>

/* 小样本的上下界和指定整数在同一二进制刻度比较，按实际小数位移位。 */
enum { LIMBS = 8 };

static int compare_nm(const uint32_t *p, uint32_t value, uint64_t bits) {
    CHECK(bits < 32u * (LIMBS-1));
    const uint64_t k = bits / 32;
    const uint64_t shifted = (uint64_t)value << (bits % 32);
    for (uint32_t i = LIMBS; i-- > 0;) {
        const uint32_t w = i == k ? (uint32_t)shifted : (i == k+1 ? (uint32_t)(shifted >> 32) : 0u);
        if (p[i] != w) return p[i] > w ? 1 : -1;
    }
    return 0;
}

static uint64_t bounds(cosmos_context *ctx, cosmos_handle value, uint32_t width,
                       uint32_t *lo, uint32_t *hi) {
    cosmos_measure_interval info;
    uint32_t words[2*LIMBS] = {0}, delta[LIMBS];
    OK(cosmos_v1_measure_words(ctx, value, COSMOS_NANOMETRE, words, ARRAY_SIZE(words), &info));
    CHECK(info.unit == COSMOS_NANOMETRE && info.requested_width_bits == width);
    CHECK(info.lower_words <= LIMBS && info.upper_words <= LIMBS && info.fraction_bits >= width);
    memcpy(lo, words, info.lower_words*sizeof(*words));
    memcpy(hi, words+info.lower_words, info.upper_words*sizeof(*words));
    uint64_t borrow = 0;
    for (uint32_t i = 0; i < LIMBS; ++i) {
        const uint64_t sub = lo[i]+borrow;
        delta[i] = (uint32_t)((uint64_t)hi[i]-sub);
        borrow = hi[i] < sub ? 1u : 0u;
    }
    CHECK(!borrow && compare_nm(delta, 1, info.fraction_bits-width) <= 0);
    return info.fraction_bits;
}

static void expect_nm(cosmos_context *ctx, cosmos_handle value, uint32_t expected) {
    uint32_t lo[LIMBS] = {0}, hi[LIMBS] = {0};
    const uint64_t f = bounds(ctx, value, 24, lo, hi);
    CHECK(compare_nm(lo, expected, f) <= 0 && compare_nm(hi, expected, f) >= 0);
    if (!expected) CHECK(compare_nm(hi, 0, f) == 0);
    OK(cosmos_v1_release(ctx, value));
}

#endif
