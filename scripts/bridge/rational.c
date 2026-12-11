#include "cosmos.h"
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(cosmos_rational_value) == 172
    && offsetof(cosmos_rational_value, numerator) == 12
    && offsetof(cosmos_rational_value, denominator) == 92, "cosmos_rational_value");

#define CHECK(condition) do { \
    if (!(condition)) { \
        fprintf(stderr, "rational.c:%d: %s\n", __LINE__, #condition); \
        exit(1); \
    } \
} while (0)

static cosmos_rational_value fraction(int32_t sign, uint32_t n, uint32_t d) {
    cosmos_rational_value value = {{sign, n ? 1u : 0u, 1}, {n}, {d}};
    return value;
}

static void result(uint32_t op, const cosmos_rational_value *left,
    const cosmos_rational_value *right, cosmos_rational_value expected) {
    cosmos_rational_value out;
    memset(&out, 0xa5, sizeof out);
    CHECK(cosmos_v1_rational_calc(op, left, right, &out) == COSMOS_OK);
    CHECK(memcmp(&out, &expected, sizeof out) == 0);
}

static void rejects(uint32_t op, const cosmos_rational_value *left,
    const cosmos_rational_value *right, cosmos_status expected) {
    cosmos_rational_value out;
    memset(&out, 0xa5, sizeof out);
    const cosmos_rational_value previous = out;
    CHECK(cosmos_v1_rational_calc(op, left, right, &out) == expected);
    CHECK(memcmp(&out, &previous, sizeof out) == 0);
}

int main(void) {
    const cosmos_rational_value negative = fraction(-1, 7, 6);
    const cosmos_rational_value positive = fraction(1, 2, 3);
    const cosmos_rational_value zero = fraction(0, 0, 1);
    const cosmos_rational_value one = fraction(1, 1, 1);
    const cosmos_rational_value two = fraction(1, 2, 1);
    const cosmos_rational_value three = fraction(1, 3, 1);
    result(COSMOS_RATIONAL_ADD, &negative, &positive, fraction(-1, 1, 2));
    result(COSMOS_RATIONAL_SUB, &positive, &negative, fraction(1, 11, 6));
    result(COSMOS_RATIONAL_SUB, &negative, &negative, zero);
    result(COSMOS_RATIONAL_MUL, &negative, &negative, fraction(1, 49, 36));
    result(COSMOS_RATIONAL_DIV, &negative, &positive, fraction(-1, 7, 4));
    result(COSMOS_RATIONAL_DIV, &three, &two, fraction(1, 3, 2));

    /* 两个 640 位幅值在乘法后准确约分。平方则超出公开结果容量。 */
    cosmos_rational_value high = {{1, 20, 20}, {0}, {1}};
    high.numerator[19] = UINT32_C(0x80000000);
    high.denominator[19] = UINT32_C(0x80000000);
    result(COSMOS_RATIONAL_DIV, &high, &high, one);
    rejects(COSMOS_RATIONAL_MUL, &high, &high, COSMOS_LIMIT);

    cosmos_rational_value invalid = fraction(1, 2, 4);
    rejects(COSMOS_RATIONAL_ADD, &one, &invalid, COSMOS_BAD_ARGUMENT);
    invalid = fraction(0, 0, 2);
    rejects(COSMOS_RATIONAL_ADD, &invalid, &one, COSMOS_BAD_ARGUMENT);
    invalid = one;
    invalid.number.numerator_words = 21;
    rejects(COSMOS_RATIONAL_ADD, &invalid, &one, COSMOS_LIMIT);
    invalid = one;
    invalid.denominator[19] = 1;
    rejects(COSMOS_RATIONAL_ADD, &invalid, &one, COSMOS_BAD_ARGUMENT);
    invalid = one;
    invalid.number.sign = 2;
    rejects(COSMOS_RATIONAL_ADD, &invalid, &one, COSMOS_BAD_ARGUMENT);
    invalid = one;
    invalid.denominator[0] = 0;
    rejects(COSMOS_RATIONAL_ADD, &invalid, &one, COSMOS_BAD_ARGUMENT);
    rejects(COSMOS_RATIONAL_DIV, &one, &zero, COSMOS_BAD_ARGUMENT);
    rejects(UINT32_MAX, &one, &one, COSMOS_BAD_ARGUMENT);
    rejects(COSMOS_RATIONAL_ADD, NULL, &one, COSMOS_BAD_ARGUMENT);

    cosmos_rational_value aliased = one;
    CHECK(cosmos_v1_rational_calc(COSMOS_RATIONAL_ADD, &aliased, &one, &aliased) == COSMOS_BAD_ARGUMENT);
    CHECK(memcmp(&aliased, &one, sizeof one) == 0);
    puts("有理四则通过：精确半纳米、640 位输入、规范化、同址只读和失败原子性。");
    return 0;
}
