#include "query-test.h"

static cosmos_handle trace(cosmos_context *ctx, cosmos_handle region,
                            const cosmos_fragment *edges, uint32_t n,
                            const cosmos_exact_contour *paths, uint32_t m) {
    cosmos_handle line, h;
    OK(cosmos_v1_wire(ctx, edges, n, paths, m, &line));
    OK(cosmos_v1_trace_wire_visits(ctx, line, region, &h));
    OK(cosmos_v1_release(ctx, line));
    OK(cosmos_v1_release(ctx, region));
    return h;
}

/* 核对入行的终点和出行的起点，缺项不能跨开放轮廓补齐。 */
static void check_join(cosmos_context *ctx, cosmos_handle h, uint64_t from, uint64_t to,
                       cosmos_wire_transition kind) {
    for (uint32_t end = 0; end < 2; ++end) {
        const uint64_t row = end ? from : to;
        if (row == COSMOS_ABSENT) continue;
        cosmos_wire_visit_junction j;
        OK(cosmos_v1_wire_visit_junction(ctx, h, row, end, &j));
        CHECK(j.incoming == from && j.outgoing == to && j.transition == kind && j.reserved == 0);
    }
}

static void repeated(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{0,0},{3,0},{0,0},COSMOS_SEGMENT}, {{3,0},{0,0},{0,0},COSMOS_SEGMENT},
        {{0,0},{3,0},{0,0},COSMOS_SEGMENT}, {{3,0},{0,0},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {{0,2,COSMOS_CONTOUR_OPEN},{2,2,COSMOS_CONTOUR_CLOSED}};
    const cosmos_handle h = trace(ctx,rect(ctx,0,-3,8,3),edges,4,paths,2);
    cosmos_handle last = 0;
    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx, (cosmos_point){0,0}, &last));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    uint64_t count;
    OK(cosmos_v1_wire_visit_contour_count(ctx,h,&count));
    CHECK(count == 2);
    cosmos_wire_visit_contour c;
    for (uint64_t i = 0; i < count; ++i) {
        OK(cosmos_v1_wire_visit_contour(ctx,h,i,&c));
        CHECK(c.first_source == 2*i && c.source_count == 2 && c.first_visit == 2*i && c.visit_count == 2);
        CHECK(c.closure == paths[i].closure && c.reserved == 0);
    }
    check_join(ctx,h,COSMOS_ABSENT,0,COSMOS_WIRE_START);
    check_join(ctx,h,0,1,COSMOS_WIRE_CONTINUE);
    check_join(ctx,h,1,COSMOS_ABSENT,COSMOS_WIRE_END);
    check_join(ctx,h,2,3,COSMOS_WIRE_CONTINUE);
    check_join(ctx,h,3,2,COSMOS_WIRE_INTERIOR_CONTACT);
    cosmos_wire_visit_junction j = {56,57,58,59};
    STATUS(cosmos_v1_wire_visit_junction(ctx,h,4,0,&j),COSMOS_RANGE);
    STATUS(cosmos_v1_wire_visit_junction(ctx,h,1,2,&j),COSMOS_RANGE);
    STATUS(cosmos_v1_wire_visit_contour(ctx,h,2,&c),COSMOS_RANGE);
    STATUS(cosmos_v1_wire_visit_contour_count(ctx,last,&count),COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx,h));
    STATUS(cosmos_v1_wire_visit_junction(ctx,h,0,0,&j),COSMOS_BAD_HANDLE);
    CHECK(j.incoming == 56 && j.outgoing == 57 && j.transition == 58 && j.reserved == 59);
    CHECK(count == 2 && c.first_visit == 2 && c.visit_count == 2);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
}

static void corners(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{-5,-5},{5,5},{0,0},COSMOS_SEGMENT}, {{5,-5},{-5,5},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {{0,1,COSMOS_CONTOUR_OPEN},{1,1,COSMOS_CONTOUR_OPEN}};
    const cosmos_handle a = rect(ctx,-10,-10,0,0), b = rect(ctx,0,0,10,10), box = rect(ctx,-20,-20,20,20);
    cosmos_handle board, holes;
    OK(cosmos_v1_union(ctx,a,b,&board));
    OK(cosmos_v1_difference(ctx,box,board,&holes));
    OK(cosmos_v1_release(ctx,a));
    OK(cosmos_v1_release(ctx,b));
    OK(cosmos_v1_release(ctx,box));
    const cosmos_handle h = trace(ctx,board,edges,2,paths,2);
    check_join(ctx,h,0,1,COSMOS_WIRE_INTERIOR_CHANGE);
    check_join(ctx,h,2,3,COSMOS_WIRE_COMPLEMENT_CONTACT);
    cosmos_wire_visit v;
    OK(cosmos_v1_wire_visit(ctx,h,0,&v));
    CHECK(v.endpoints[1].piece_count == 4);
    OK(cosmos_v1_release(ctx,h));
    const cosmos_handle other = trace(ctx,holes,edges,2,paths,2);
    check_join(ctx,other,0,1,COSMOS_WIRE_COMPLEMENT_CHANGE);
    check_join(ctx,other,2,3,COSMOS_WIRE_INTERIOR_CONTACT);
    OK(cosmos_v1_release(ctx,other));
}

static void along_and_across(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{-2,0},{7,0},{0,0},COSMOS_SEGMENT}, {{7,0},{2,0},{0,0},COSMOS_SEGMENT},
        {{2,0},{2,5},{0,0},COSMOS_SEGMENT}, {{-1,6},{11,6},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {{0,3,COSMOS_CONTOUR_OPEN},{3,1,COSMOS_CONTOUR_OPEN}};
    const cosmos_handle h = trace(ctx,rect(ctx,0,0,10,10),edges,4,paths,2);
    cosmos_wire_visit_range second, cross;
    OK(cosmos_v1_wire_visit_range(ctx,h,1,&second));
    OK(cosmos_v1_wire_visit_range(ctx,h,3,&cross));
    CHECK(second.first >= 2 && second.count > 0 && cross.count == 3);
    check_join(ctx,h,0,1,COSMOS_WIRE_BEGIN_BOUNDARY);
    check_join(ctx,h,second.first-1,second.first,COSMOS_WIRE_FOLLOW_BOUNDARY);
    const uint64_t leave = second.first + second.count;
    check_join(ctx,h,leave-1,leave,COSMOS_WIRE_END_BOUNDARY);
    check_join(ctx,h,cross.first,cross.first+1,COSMOS_WIRE_ENTER);
    check_join(ctx,h,cross.first+1,cross.first+2,COSMOS_WIRE_EXIT);
    OK(cosmos_v1_release(ctx,h));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    uint64_t count = 99;
    const cosmos_handle empty = trace(ctx,rect(ctx,0,0,1,1),NULL,0,NULL,0);
    OK(cosmos_v1_wire_visit_contour_count(ctx,empty,&count));
    CHECK(count == 0);
    OK(cosmos_v1_release(ctx,empty));
    corners(ctx);
    along_and_across(ctx);
    repeated(ctx);
    OK(cosmos_v1_close(ctx));
    puts("开放与闭合、反向重走、跨片接续、十二类材料接点及满槽读取通过");
    return 0;
}
