#include "query-test.h"

typedef cosmos_handle handle;

static handle select_at(cosmos_context *ctx, handle region, cosmos_region_selection mode,
                        const cosmos_point *points, uint32_t n) {
    handle h;
    OK(cosmos_v1_select_region_at_points(ctx, region, mode, points, n, &h));
    cosmos_shape shape;
    OK(cosmos_v1_shape(ctx, h, &shape));
    CHECK(shape.kind == COSMOS_KIND_ALGEBRAIC_REGION);
    return h;
}

static void equal_and_release(cosmos_context *ctx, handle result, handle expected) {
    cosmos_region_relation r;
    OK(cosmos_v1_relate_regions(ctx, result, expected, &r));
    CHECK(r.same_set);
    OK(cosmos_v1_release(ctx, result));
}

static void touching(cosmos_context *ctx) {
    const handle a = rect(ctx,0,0,4,4), b = rect(ctx,4,4,8,8);
    handle area;
    OK(cosmos_v1_union(ctx,a,b,&area));
    const cosmos_point seeds[] = {{2,2},{1,2},{2,2},{4,4},{5,5}};
    equal_and_release(ctx,select_at(ctx,area,COSMOS_SELECT_INTERIORS,seeds,3),a);
    equal_and_release(ctx,select_at(ctx,area,COSMOS_SELECT_CLOSED,seeds,1),area);
    equal_and_release(ctx,select_at(ctx,area,COSMOS_SELECT_CLOSED,seeds+3,1),area);
    equal_and_release(ctx,select_at(ctx,area,COSMOS_SELECT_INTERIORS,seeds+4,1),b);
    handle h = 71;
    STATUS(cosmos_v1_select_region_at_points(ctx,area,COSMOS_SELECT_INTERIORS,seeds,5,&h),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,area,COSMOS_SELECT_HOLES,seeds+3,1,&h),COSMOS_BAD_ARGUMENT);
    CHECK(h == 71);
    OK(cosmos_v1_release(ctx,a));
    OK(cosmos_v1_release(ctx,b));
    OK(cosmos_v1_release(ctx,area));
}

static void island(cosmos_context *ctx) {
    const handle outer = rect(ctx,0,0,40,40), gap = rect(ctx,5,5,35,35), pad = rect(ctx,12,12,28,28);
    handle frame, board, ring;
    OK(cosmos_v1_difference(ctx,outer,gap,&frame));
    OK(cosmos_v1_union(ctx,frame,pad,&board));
    OK(cosmos_v1_difference(ctx,gap,pad,&ring));
    const cosmos_point points[] = {{6,8},{7,6},{20,20},{50,50},{5,7}};
    const handle hole = select_at(ctx,board,COSMOS_SELECT_HOLES,points,2);
    const handle solid = select_at(ctx,board,COSMOS_FILL_HOLES,points,2);
    equal_and_release(ctx,select_at(ctx,board,COSMOS_FILL_HOLES,NULL,0),board);
    equal_and_release(ctx,select_at(ctx,board,COSMOS_FILL_ALL_HOLES,NULL,0),outer);
    handle h = 73;
    STATUS(cosmos_v1_select_region_at_points(ctx,board,COSMOS_FILL_HOLES,points,3,&h),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,board,COSMOS_SELECT_HOLES,points+3,1,&h),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,board,COSMOS_FILL_HOLES,points+4,1,&h),COSMOS_BAD_ARGUMENT);
    CHECK(h == 73);
    OK(cosmos_v1_release(ctx,board));
    OK(cosmos_v1_release(ctx,gap));
    OK(cosmos_v1_release(ctx,pad));
    OK(cosmos_v1_release(ctx,frame));
    equal_and_release(ctx,hole,ring);
    equal_and_release(ctx,solid,outer);
    OK(cosmos_v1_release(ctx,ring));
    OK(cosmos_v1_release(ctx,outer));
}

static void drills(cosmos_context *ctx) {
    const cosmos_round_support pad = {{0,0},{0,0},{0,0},COSMOS_ROUND_POINT,31};
    const cosmos_round_support holes[] = {
        {{-3,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}, {{3,0},{0,0},{0,0},COSMOS_ROUND_POINT,6}
    };
    handle board, right_missing, left, base;
    OK(cosmos_v1_round_boolean(ctx,COSMOS_DIFFERENCE,&pad,1,holes,2,&board));
    OK(cosmos_v1_round_boolean(ctx,COSMOS_DIFFERENCE,&pad,1,holes+1,1,&right_missing));
    OK(cosmos_v1_round_union(ctx,holes,1,&left));
    OK(cosmos_v1_round_union(ctx,&pad,1,&base));
    const cosmos_point points[] = {{-3,0},{-3,0},{3,0},{0,0}};
    equal_and_release(ctx,select_at(ctx,board,COSMOS_SELECT_HOLES,points,2),left);
    equal_and_release(ctx,select_at(ctx,board,COSMOS_FILL_HOLES,points,2),right_missing);
    equal_and_release(ctx,select_at(ctx,board,COSMOS_FILL_HOLES,points,3),base);
    equal_and_release(ctx,select_at(ctx,board,COSMOS_FILL_ALL_HOLES,NULL,0),base);
    handle h = 67;
    STATUS(cosmos_v1_select_region_at_points(ctx,board,COSMOS_FILL_HOLES,points,4,&h),COSMOS_BAD_ARGUMENT);
    CHECK(h == 67);
    OK(cosmos_v1_release(ctx,board));
    OK(cosmos_v1_release(ctx,right_missing));
    OK(cosmos_v1_release(ctx,left));
    OK(cosmos_v1_release(ctx,base));
}

static void errors(cosmos_context *ctx) {
    const cosmos_point points[] = {{1,1},{INT32_MAX,0}};
    const handle a = rect(ctx,0,0,4,4);
    const handle empty = select_at(ctx,a,COSMOS_SELECT_HOLES,NULL,0);
    cosmos_shape s;
    OK(cosmos_v1_shape(ctx,empty,&s));
    CHECK(s.dimension == COSMOS_DIM_EMPTY);
    equal_and_release(ctx,select_at(ctx,empty,COSMOS_FILL_ALL_HOLES,NULL,0),empty);
    handle report, last, out = 91;
    OK(cosmos_v1_locate_components(ctx,a,points,1,&report));
    STATUS(cosmos_v1_select_region_at_points(ctx,report,COSMOS_SELECT_CLOSED,points,1,&out),COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_select_region_at_points(ctx,empty,COSMOS_SELECT_CLOSED,points,1,&out),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,a,COSMOS_FILL_ALL_HOLES,points,1,&out),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,a,UINT32_MAX,NULL,0,&out),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_select_region_at_points(ctx,a,COSMOS_SELECT_CLOSED,points,2,&out),COSMOS_COORDINATE_OUT_OF_RANGE);
    CHECK(out == 91);
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    STATUS(cosmos_v1_select_region_at_points(ctx,a,COSMOS_SELECT_CLOSED,points,1,&out),COSMOS_CANCELLED);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
    for (uint32_t i = 3; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx,points[0],&last));
    STATUS(cosmos_v1_select_region_at_points(ctx,a,COSMOS_SELECT_CLOSED,points,1,&out),COSMOS_LIMIT);
    CHECK(out == 91);
    OK(cosmos_v1_release(ctx,report));
    equal_and_release(ctx,select_at(ctx,a,COSMOS_SELECT_CLOSED,points,1),a);
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    touching(ctx);
    island(ctx);
    drills(ctx);
    errors(ctx);
    OK(cosmos_v1_close(ctx));
    puts("按点选区、相切双孔、孔中岛、定向填孔、空批与失败保持通过");
    return 0;
}
