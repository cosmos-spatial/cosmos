#include "wire-length-test.h"

/* 走完两个铜区后回到起始铜区。首条独立走线使下一条轮廓从全局经过号 1 开始。 */
static cosmos_handle strips(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{-4,2},{-4,3},{0,0},COSMOS_SEGMENT},
        {{0,0},{10,0},{0,0},COSMOS_SEGMENT}, {{10,0},{10,10},{0,0},COSMOS_SEGMENT},
        {{10,10},{0,10},{0,0},COSMOS_SEGMENT}, {{0,10},{0,0},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {{0,1,COSMOS_CONTOUR_OPEN},{1,4,COSMOS_CONTOUR_CLOSED}};
    cosmos_handle a = rect(ctx,-1,-1,3,11), b = rect(ctx,7,-1,11,11), region, wire, h;
    OK(cosmos_v1_union(ctx,a,b,&region));
    OK(cosmos_v1_wire(ctx,edges,ARRAY_SIZE(edges),paths,2,&wire));
    OK(cosmos_v1_trace_wire_visits(ctx,wire,region,&h));
    OK(cosmos_v1_release(ctx,wire));
    OK(cosmos_v1_release(ctx,region));
    OK(cosmos_v1_release(ctx,a));
    OK(cosmos_v1_release(ctx,b));
    return h;
}

static void crossing(cosmos_context *ctx) {
    const cosmos_handle h = strips(ctx);
    const uint32_t scope = COSMOS_VISITS_MATERIAL;
    cosmos_wire_run runs[3] = {0};
    cosmos_wire_run_membership m[8];
    uint64_t n = 91;
    OK(cosmos_v1_wire_runs(ctx,h,1,scope,0,NULL,0,&n));
    CHECK(n == 2);
    runs[0].point_visit = 87;
    runs[2].point_visit = 89;
    STATUS(cosmos_v1_wire_runs(ctx,h,1,scope,0,runs,1,&n),COSMOS_RANGE);
    CHECK(n == 2 && runs[0].point_visit == 87);
    OK(cosmos_v1_wire_runs(ctx,h,1,scope,0,runs,ARRAY_SIZE(runs),&n));
    CHECK(n == 2 && runs[2].point_visit == 89);
    for (uint64_t i = 0; i < n; ++i) {
        CHECK(runs[i].kind == COSMOS_WIRE_RUN_SPAN && runs[i].point_visit == COSMOS_ABSENT);
        CHECK(runs[i].start_included == 1 && runs[i].end_included == 1);
    }
    CHECK(runs[0].first.first == 7 && runs[0].first.count == 2);
    CHECK(runs[0].second.first == 1 && runs[0].second.count == 1);
    CHECK(runs[1].first.first == 3 && runs[1].first.count == 3);
    CHECK(runs[1].second.first == 0 && runs[1].second.count == 0);
    OK(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,NULL,0,&n));
    CHECK(n == ARRAY_SIZE(m));
    m[0].start = 88;
    n = 91;
    STATUS(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,m,7,&n),COSMOS_RANGE);
    CHECK(n == 91 && m[0].start == 88);
    OK(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,m,ARRAY_SIZE(m),&n));
    const uint64_t x = COSMOS_ABSENT;
    const uint64_t ids[][3] = {
        {0,0,0},{0,x,1},{1,1,1},{1,1,1},{1,1,1},{1,x,0},{0,0,0},{0,0,0}
    };
    CHECK(n == ARRAY_SIZE(ids));
    for (uint64_t i = 0; i < n; ++i)
        CHECK(m[i].start == ids[i][0] && m[i].span == ids[i][1] && m[i].end == ids[i][2]);

    OK(cosmos_v1_wire_runs(ctx,h,0,scope,0,runs,1,&n));
    CHECK(n == 0 && runs[0].first.first == 7);
    OK(cosmos_v1_wire_run_memberships(ctx,h,0,scope,0,m,1,&n));
    CHECK(n == 1 && m[0].start == x && m[0].span == x && m[0].end == x);
    OK(cosmos_v1_wire_runs(ctx,h,1,COSMOS_VISITS_ALL,0,runs,1,&n));
    CHECK(n == 1 && runs[0].kind == COSMOS_WIRE_RUN_CYCLE);
    CHECK(runs[0].first.first == 1 && runs[0].first.count == 8 && runs[0].second.count == 0);
    cosmos_handle value = 93;
    STATUS(cosmos_v1_measure_wire_run(ctx,h,1,scope,0,2,24,&value),COSMOS_RANGE);
    STATUS(cosmos_v1_measure_wire_run(ctx,h,0,scope,0,0,24,&value),COSMOS_RANGE);
    STATUS(cosmos_v1_wire_runs(ctx,h,2,scope,0,NULL,0,&n),COSMOS_RANGE);
    STATUS(cosmos_v1_wire_runs(ctx,h,1,scope,1,NULL,0,&n),COSMOS_BAD_ARGUMENT);
    STATUS(cosmos_v1_wire_runs(ctx,h,1,COSMOS_VISITS_CLOSED_COMPONENT,2,NULL,0,&n),COSMOS_RANGE);
    CHECK(value == 93 && n == 1);
    OK(cosmos_v1_measure_wire_run(ctx,h,1,scope,0,0,24,&value));
    STATUS(cosmos_v1_wire_runs(ctx,value,1,scope,0,NULL,0,&n),COSMOS_BAD_HANDLE);
    OK(cosmos_v1_release(ctx,h));
    STATUS(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,NULL,0,&n),COSMOS_BAD_HANDLE);
    CHECK(n == 1);
    expect_nm(ctx,value,16);
}

/* 同一折返分别声明开放和闭合，几何重合不能改变接点数量。 */
static void contacts(cosmos_context *ctx) {
    const cosmos_fragment edges[] = {
        {{0,0},{3,-4},{0,0},COSMOS_SEGMENT}, {{3,-4},{0,0},{0,0},COSMOS_SEGMENT},
        {{0,0},{3,-4},{0,0},COSMOS_SEGMENT}, {{3,-4},{0,0},{0,0},COSMOS_SEGMENT}
    };
    const cosmos_exact_contour paths[] = {{0,2,COSMOS_CONTOUR_OPEN},{2,2,COSMOS_CONTOUR_CLOSED}};
    const cosmos_handle region = rect(ctx,0,0,5,5);
    cosmos_handle wire, h, value;
    OK(cosmos_v1_wire(ctx,edges,4,paths,2,&wire));
    OK(cosmos_v1_trace_wire_visits(ctx,wire,region,&h));
    OK(cosmos_v1_release(ctx,wire));
    OK(cosmos_v1_release(ctx,region));
    cosmos_wire_run r[2];
    uint64_t n = 0;
    for (uint64_t contour = 0; contour < 2; ++contour) {
        OK(cosmos_v1_wire_runs(ctx,h,contour,COSMOS_VISITS_BOUNDARY,0,r,2,&n));
        CHECK(n == 2-contour);
        CHECK(r[0].kind == COSMOS_WIRE_RUN_POINT && r[0].point_visit == 2*contour && r[0].point_end == 0);
        CHECK(!r[0].first.count && !r[0].second.count && !r[0].start_included && !r[0].end_included);
        if (contour == 0)
            CHECK(r[1].kind == COSMOS_WIRE_RUN_POINT && r[1].point_visit == 1 && r[1].point_end == 1);
        OK(cosmos_v1_measure_wire_run(ctx,h,contour,COSMOS_VISITS_BOUNDARY,0,n-1,24,&value));
        expect_nm(ctx,value,0);
        OK(cosmos_v1_wire_runs(ctx,h,contour,COSMOS_VISITS_COMPLEMENT_COMPONENT,0,r,2,&n));
        CHECK(n == 1 && r[0].kind == COSMOS_WIRE_RUN_SPAN && r[0].first.count == 2);
        CHECK(!r[0].start_included && !r[0].end_included && !r[0].second.count);
    }
    OK(cosmos_v1_release(ctx,h));
}

static void full_and_cancelled(cosmos_context *ctx) {
    const cosmos_handle h = strips(ctx);
    cosmos_handle last = 0, out = 93;
    for (uint32_t i = 1; i < COSMOS_MAX_OBJECTS; ++i)
        OK(cosmos_v1_point(ctx,(cosmos_point){0,0},&last));
    cosmos_wire_run r[2];
    cosmos_wire_run_membership m[8];
    const uint32_t scope = COSMOS_VISITS_INTERIOR;
    uint64_t n;
    OK(cosmos_v1_wire_runs(ctx,h,1,scope,0,r,2,&n));
    CHECK(n == 2 && !r[0].start_included && !r[0].end_included);
    OK(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,m,8,&n));
    CHECK(n == 8 && m[0].span == 0 && m[0].end == COSMOS_ABSENT);
    STATUS(cosmos_v1_measure_wire_run(ctx,h,1,scope,0,0,24,&out),COSMOS_LIMIT);
    CHECK(out == 93);
    OK(cosmos_v1_release(ctx,last));
    cosmos_cancel *stop;
    OK(cosmos_v1_cancel_open(&stop));
    OK(cosmos_v1_set_cancel(ctx,stop));
    OK(cosmos_v1_cancel_request(stop));
    n = 94;
    m[0].span = 95;
    STATUS(cosmos_v1_wire_runs(ctx,h,1,scope,0,NULL,0,&n),COSMOS_CANCELLED);
    STATUS(cosmos_v1_wire_run_memberships(ctx,h,1,scope,0,m,8,&n),COSMOS_CANCELLED);
    STATUS(cosmos_v1_measure_wire_run(ctx,h,1,scope,0,0,24,&out),COSMOS_CANCELLED);
    CHECK(n == 94 && m[0].span == 95 && out == 93);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(stop));
    OK(cosmos_v1_release(ctx,h));
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    crossing(ctx);
    contacts(ctx);
    full_and_cancelled(ctx);
    OK(cosmos_v1_close(ctx));
    puts("自持轮廓跨缝行程、逐行归属、孤点、单项长度和失败保留输出通过");
    return 0;
}
