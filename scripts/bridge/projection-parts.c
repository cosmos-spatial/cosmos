#include "query-test.h"

static const cosmos_rational frame[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};

static cosmos_handle image(cosmos_context *ctx, cosmos_handle source) {
    cosmos_handle h;
    OK(cosmos_v1_project_algebraic(ctx, source, frame, unit, ARRAY_SIZE(unit), &h));
    return h;
}

static void count(cosmos_context *ctx, cosmos_handle h, uint64_t rows) {
    cosmos_projection_info info;
    OK(cosmos_v1_projection_info(ctx, h, &info));
    CHECK(info.count == rows);
}

static void interval(cosmos_context *ctx, cosmos_handle h, uint64_t row, int64_t a, int64_t b) {
    cosmos_algebraic_projection_interval item;
    OK(cosmos_v1_algebraic_projection_interval(ctx, h, row, &item));
    CHECK(item.is_point == (uint32_t)(a == b));
    for (uint32_t end = 0; end < 2; ++end) {
        const cosmos_projection_endpoint p = {h, row, end, 0};
        int32_t order = 9;
        OK(cosmos_v1_algebraic_projection_compare_integer(ctx, p, end ? b : a, &order));
        CHECK(order == 0);
    }
}

static cosmos_handle joined(cosmos_context *ctx, cosmos_handle a, cosmos_handle b) {
    cosmos_handle h;
    OK(cosmos_v1_union(ctx, a, b, &h));
    OK(cosmos_v1_release(ctx, a));
    OK(cosmos_v1_release(ctx, b));
    return h;
}

/* 一份报告中同时含有正面积、共边和孤点。只取面积将漏掉后两项。 */
static void mixed(cosmos_context *ctx) {
    const cosmos_handle base = rect(ctx,0,0,30,4);
    cosmos_handle area, report, parts[3];
    OK(cosmos_v1_offset(ctx, base, 0, &area));
    OK(cosmos_v1_release(ctx, base));
    const cosmos_handle ab = joined(ctx,rect(ctx,0,2,5,6),rect(ctx,10,4,16,8));
    const cosmos_handle windows = joined(ctx,ab,rect(ctx,30,4,32,6));
    OK(cosmos_v1_intersection_all(ctx, area, windows, &report));
    OK(cosmos_v1_release(ctx, area));
    OK(cosmos_v1_release(ctx, windows));

    cosmos_handle out = 93;
    STATUS(cosmos_v1_project(ctx, report, frame, unit, ARRAY_SIZE(unit), &out), COSMOS_BAD_HANDLE);
    const cosmos_rational invalid[4] = {{0,0,1},{0,0,1},{0,0,1},{0,0,1}};
    STATUS(cosmos_v1_project_algebraic(ctx, report, invalid, unit, 4, &out), COSMOS_BAD_ARGUMENT);
    CHECK(out == 93);
    const cosmos_handle whole = image(ctx,report);
    OK(cosmos_v1_take_parts(ctx, report, parts));
    STATUS(cosmos_v1_project_algebraic(ctx, report, frame, unit, ARRAY_SIZE(unit), &out), COSMOS_BAD_HANDLE);
    CHECK(out == 93);
    cosmos_handle projected[3];
    for (unsigned i = 0; i < 3; ++i) {
        projected[i] = image(ctx, parts[i]);
        OK(cosmos_v1_release(ctx, parts[i]));
        count(ctx, projected[i], 1);
    }
    const cosmos_handle first = joined(ctx,projected[0],projected[1]);
    const cosmos_handle merged = joined(ctx,first,projected[2]);
    const cosmos_handle images[] = {whole,merged};
    for (unsigned i = 0; i < ARRAY_SIZE(images); ++i) {
        count(ctx,images[i],3);
        interval(ctx,images[i],0,0,5);
        interval(ctx,images[i],1,10,16);
        interval(ctx,images[i],2,30,30);
        OK(cosmos_v1_release(ctx,images[i]));
    }
}

static void boundary(cosmos_context *ctx) {
    const cosmos_handle a = rect(ctx,0,0,10,4), b = rect(ctx,3,2,7,8);
    cosmos_handle h, parts[3];
    OK(cosmos_v1_intersect_boundaries(ctx, a, b, &h));
    OK(cosmos_v1_release(ctx,a));
    OK(cosmos_v1_release(ctx,b));
    const cosmos_handle whole = image(ctx,h);
    OK(cosmos_v1_take_parts(ctx, h, parts));
    CHECK(!parts[0]);
    const cosmos_handle curves = image(ctx,parts[1]), points = image(ctx,parts[2]);
    OK(cosmos_v1_release(ctx,parts[1]));
    OK(cosmos_v1_release(ctx,parts[2]));
    count(ctx,curves,0);
    OK(cosmos_v1_release(ctx,curves));
    const cosmos_handle images[] = {whole,points};
    for (unsigned i = 0; i < ARRAY_SIZE(images); ++i) {
        count(ctx,images[i],2);
        interval(ctx,images[i],0,3,3);
        interval(ctx,images[i],1,7,7);
        OK(cosmos_v1_release(ctx,images[i]));
    }
}

static void inset(cosmos_context *ctx) {
    const cosmos_handle strip = rect(ctx,0,0,8,2);
    cosmos_handle report;
    OK(cosmos_v1_inset_all(ctx,strip,1,&report));
    OK(cosmos_v1_release(ctx,strip));
    const cosmos_handle h = image(ctx,report);
    OK(cosmos_v1_release(ctx,report));
    count(ctx,h,1);
    interval(ctx,h,0,1,7);
    OK(cosmos_v1_release(ctx,h));
}

/* 直径恰好等于窄边时，普通凸内缩仍有可行中心。正则化后则为空。 */
static void convex(cosmos_context *ctx) {
    const cosmos_point square[] = {{0,0},{2,0},{2,2},{0,2}};
    const cosmos_point strip[] = {{0,0},{6,0},{6,2},{0,2}};
    cosmos_handle point, segment, regular, erased;
    OK(cosmos_v1_convex_inset(ctx,square,4,1,COSMOS_CONVEX_ORDINARY,&point));
    OK(cosmos_v1_convex_inset(ctx,strip,4,1,COSMOS_CONVEX_ORDINARY,&segment));
    OK(cosmos_v1_convex_inset(ctx,strip,4,1,COSMOS_CONVEX_REGULAR,&regular));
    OK(cosmos_v1_convex_inset(ctx,square,4,2,COSMOS_CONVEX_ORDINARY,&erased));
    cosmos_handle out = 93;
    STATUS(cosmos_v1_project(ctx,segment,frame,unit,ARRAY_SIZE(unit),&out),COSMOS_BAD_HANDLE);
    CHECK(out == 93);

    const cosmos_handle sources[] = {point,segment,regular,erased};
    for (unsigned i = 0; i < ARRAY_SIZE(sources); ++i) {
        const cosmos_handle projected = image(ctx,sources[i]);
        OK(cosmos_v1_release(ctx,sources[i]));
        count(ctx,projected,i < 2 ? 1 : 0);
        if (i < 2) interval(ctx,projected,0,1,i == 0 ? 1 : 5);
        OK(cosmos_v1_release(ctx,projected));
    }
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    mixed(ctx);
    boundary(ctx);
    inset(ctx);
    convex(ctx);
    OK(cosmos_v1_close(ctx));
    puts("代数分维报告及余曲、孤点的完整投影通过");
    return 0;
}
