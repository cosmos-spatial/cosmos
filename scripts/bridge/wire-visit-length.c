#include "wire-length-test.h"

static cosmos_handle measured(cosmos_context *ctx, cosmos_handle h, uint64_t first, uint64_t count,
                              uint32_t scope, uint64_t component) {
    cosmos_handle value;
    OK(cosmos_v1_measure_wire_visits(ctx, h, first, count, scope, component, 24, &value));
    return value;
}

static cosmos_handle report(cosmos_context *ctx, cosmos_handle region, const cosmos_fragment *segments) {
    const cosmos_exact_contour paths[] = {{0,1,COSMOS_CONTOUR_OPEN},{1,1,COSMOS_CONTOUR_OPEN},
                                          {2,1,COSMOS_CONTOUR_OPEN}};
    cosmos_handle line, h;
    OK(cosmos_v1_wire(ctx, segments, 3, paths, 3, &line));
    OK(cosmos_v1_trace_wire_visits(ctx, line, region, &h));
    OK(cosmos_v1_release(ctx, line));
    OK(cosmos_v1_release(ctx, region));
    return h;
}

static void wall_and_hole(cosmos_context *ctx) {
    const cosmos_fragment segments[] = {
        {{-2,10},{22,10},{0,0},COSMOS_SEGMENT}, {{0,0},{20,0},{0,0},COSMOS_SEGMENT},
        {{14,14},{6,14},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_handle a = rect(ctx,0,0,20,20), b = rect(ctx,6,6,14,14);
    cosmos_handle board, out = 93;
    OK(cosmos_v1_difference(ctx, a, b, &board));
    OK(cosmos_v1_release(ctx, b));
    OK(cosmos_v1_release(ctx, a));
    const cosmos_handle h = report(ctx, board, segments);
    cosmos_wire_visit_summary summary;
    OK(cosmos_v1_wire_visit_summary(ctx, h, &summary));
    const uint64_t n = summary.visits;
    CHECK(n == 7 && summary.holes == 1);
    const uint32_t expected[] = {52,12,28,12,40,12,40,4};
    for (uint32_t mode = 0; mode < ARRAY_SIZE(expected); ++mode)
        expect_nm(ctx, measured(ctx, h, 0, n, mode, 0), expected[mode]);
    expect_nm(ctx, measured(ctx, h, 0, n, COSMOS_VISITS_COMPLEMENT_COMPONENT, 1), 8);
    expect_nm(ctx, measured(ctx, h, n, 0, COSMOS_VISITS_CLOSED_COMPONENT, 0), 0);
    STATUS(cosmos_v1_measure(ctx, h, 24, &out), COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,0,n,8,0,24,&out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,0,n,COSMOS_VISITS_BOUNDARY,1,24,&out), COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,0,0,COSMOS_VISITS_COMPLEMENT_COMPONENT,2,24,&out), COSMOS_RANGE);
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,0,n+1,0,0,24,&out), COSMOS_RANGE);
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,1,UINT64_MAX,0,0,24,&out), COSMOS_RANGE);
    CHECK(out == 93);
    OK(cosmos_v1_release(ctx,h));
}

static void round_trip(cosmos_context *ctx) {
    const cosmos_fragment segments[] = {
        {{0,0},{12,0},{0,0},COSMOS_SEGMENT}, {{12,0},{0,0},{0,0},COSMOS_SEGMENT},
        {{20,0},{23,0},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_handle h = report(ctx, rect(ctx,3,-1,9,1), segments);
    cosmos_wire_visit_range rows;
    OK(cosmos_v1_wire_visit_range(ctx, h, 1, &rows));
    CHECK(rows.first == 3 && rows.count == 3);
    expect_nm(ctx, measured(ctx, h, rows.first, rows.count, COSMOS_VISITS_INTERIOR, 0), 6);
    expect_nm(ctx, measured(ctx, h, 1, 4, COSMOS_VISITS_COMPLEMENT, 0), 6);
    expect_nm(ctx, measured(ctx, h, 0, 7, COSMOS_VISITS_BOUNDARY, 0), 0);
    cosmos_handle value = measured(ctx, h, 0, 7, COSMOS_VISITS_ALL, 0), out = 93;
    STATUS(cosmos_v1_measure_wire_visits(ctx,value,0,0,0,0,24,&out), COSMOS_BAD_HANDLE);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx, stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_measure_wire_visits(ctx,h,0,UINT64_MAX,0,0,24,&out), COSMOS_CANCELLED);
    CHECK(out == 93);
    OK(cosmos_v1_release(ctx, h));
    cosmos_measure_interval info;
    STATUS(cosmos_v1_measure_words(ctx,value,COSMOS_SQUARE_NANOMETRE,NULL,0,&info), COSMOS_RANGE);
    expect_nm(ctx, value, 27);
    OK(cosmos_v1_set_cancel(ctx, NULL));
    OK(cosmos_v1_cancel_close(stop));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    wall_and_hole(ctx);
    round_trip(ctx);
    OK(cosmos_v1_close(ctx));
    puts("按实际经过计长、孔壁和补集筛选、局部反向与独立读取通过");
    return 0;
}
