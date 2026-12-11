#ifndef COSMOS_QUERY_TEST_H
#define COSMOS_QUERY_TEST_H

#include "cosmos.h"
#include <stdio.h>
#include <stdlib.h>

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #condition); \
        exit(1); \
    } \
} while (0)
#define STATUS(call, expected) do { \
    const cosmos_status actual = (call); \
    if (actual != (expected)) { \
        fprintf(stderr, "%s:%d: %s = %u，预期 %u\n", __FILE__, __LINE__, #call, actual, (unsigned)(expected)); \
        exit(1); \
    } \
} while (0)
#define OK(call) STATUS(call, COSMOS_OK)
#define ARRAY_SIZE(items) ((uint32_t)(sizeof(items) / sizeof((items)[0])))

static cosmos_handle rect(cosmos_context *ctx, int x0, int y0, int x1, int y1) {
    cosmos_handle value = 0;
    OK(cosmos_v1_rectangle(ctx, (cosmos_point){x0, y0}, (cosmos_point){x1, y1}, &value));
    return value;
}

static cosmos_handle disk3(cosmos_context *ctx) {
    const cosmos_fragment arcs[] = {
        {{3, 0}, {-3, 0}, {0, 0}, COSMOS_ARC_CCW}, {{-3, 0}, {3, 0}, {0, 0}, COSMOS_ARC_CCW}
    };
    const cosmos_contour contour[] = {{0, 2}};
    cosmos_handle value = 0;
    OK(cosmos_v1_region(ctx, arcs, ARRAY_SIZE(arcs), contour, 1, &value));
    return value;
}

static int rational_integer(cosmos_context *ctx, cosmos_scalar scalar) {
    cosmos_scalar_info info;
    cosmos_rational value;
    uint32_t words[2];
    OK(cosmos_v1_scalar_info(ctx, scalar, &info));
    CHECK(info.form == COSMOS_SCALAR_RATIONAL);
    OK(cosmos_v1_scalar_words(ctx, scalar, COSMOS_CONSTANT, 0, words, ARRAY_SIZE(words), &value));
    CHECK(value.numerator_words <= 1 && value.denominator_words == 1);
    CHECK(words[value.numerator_words] == 1);
    return value.sign == 0 ? 0 : value.sign * (int)words[0];
}

#endif
