#include "query-test.h"

/* 普通走线沿 x 轴覆盖 [8,12]。圆焊盘覆盖 [−5,5]，投影的实际净距是 3 nm。 */
static const cosmos_rational x_axis[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};

static void endpoint(cosmos_context *ctx, cosmos_handle h, uint32_t side, int64_t n) {
    const cosmos_projection_endpoint p = {h,0,side,0};
    int32_t cmp = 3;
    OK(cosmos_v1_algebraic_projection_compare_integer(ctx,p,n,&cmp));
    CHECK(cmp == 0);
}

static void run(cosmos_context *ctx) {
    const cosmos_round_support item = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,10};
    const cosmos_fragment path[] = {{{8,1},{12,1},{0,0},COSMOS_SEGMENT}};
    const cosmos_exact_contour contour = {0,1,COSMOS_CONTOUR_OPEN};
    cosmos_handle pad, wire, ordinary, exact;
    OK(cosmos_v1_round_union(ctx,&item,1,&pad));
    OK(cosmos_v1_wire(ctx,path,1,&contour,1,&wire));
    OK(cosmos_v1_project(ctx,wire,x_axis,unit,ARRAY_SIZE(unit),&ordinary));
    OK(cosmos_v1_project_algebraic(ctx,pad,x_axis,unit,ARRAY_SIZE(unit),&exact));
    OK(cosmos_v1_release(ctx,wire));
    OK(cosmos_v1_release(ctx,pad));
    cosmos_handle converted = 13;
    cosmos_projection_comparison result = {9,9};
    STATUS(cosmos_v1_projection_compare_gap(ctx,ordinary,exact,3,&result),COSMOS_BAD_HANDLE);
    CHECK(result.has_pair == 9 && result.order == 9);
    STATUS(cosmos_v1_projection_to_algebraic(ctx,exact,&converted),COSMOS_BAD_HANDLE);
    CHECK(converted == 13);

    cosmos_cancel *source;
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_set_cancel(ctx,source));
    OK(cosmos_v1_cancel_request(source));
    STATUS(cosmos_v1_projection_to_algebraic(ctx,ordinary,&converted),COSMOS_CANCELLED);
    CHECK(converted == 13);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(source));

    OK(cosmos_v1_projection_to_algebraic(ctx,ordinary,&converted));
    CHECK(converted != ordinary && converted != exact);
    cosmos_projection_interval row;
    OK(cosmos_v1_projection_interval(ctx,ordinary,0,&row));
    CHECK(rational_integer(ctx,row.endpoints[0]) == 8);
    OK(cosmos_v1_release(ctx,ordinary));
    cosmos_handle span = 21;
    STATUS(cosmos_v1_projection_to_algebraic(ctx,ordinary,&span),COSMOS_BAD_HANDLE);
    CHECK(span == 21);
    OK(cosmos_v1_projection_compare_gap(ctx,converted,exact,3,&result));
    CHECK(result.has_pair && result.order == 0);
    OK(cosmos_v1_projection_closest_span(ctx,converted,exact,&span));
    OK(cosmos_v1_release(ctx,converted));
    OK(cosmos_v1_release(ctx,exact));
    endpoint(ctx,span,0,5);
    endpoint(ctx,span,1,8);
    OK(cosmos_v1_release(ctx,span));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    run(ctx);
    OK(cosmos_v1_close(ctx));
    puts("普通投影无损转为代数投影，保留原句柄和精确净距");
    return 0;
}
