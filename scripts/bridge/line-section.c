#include "query-test.h"

/* 测量线 y=0 穿过一块有孔铜区。投影会覆盖孔，实际截面保留中间的空隙。 */
static const cosmos_rational axis[] = {{0,0,1},{0,0,1},{1,1,1},{0,0,1}};
static const uint32_t unit[] = {1,1,1,1,1};

static cosmos_handle section(cosmos_context *ctx, cosmos_handle region) {
    cosmos_handle h;
    OK(cosmos_v1_section_on_line(ctx,region,axis,unit,ARRAY_SIZE(unit),&h));
    return h;
}

static void expect_ring(cosmos_context *ctx, cosmos_handle h) {
    const int64_t limits[][2] = {{-8,-3},{3,8}};
    cosmos_projection_info info;
    OK(cosmos_v1_projection_info(ctx,h,&info));
    CHECK(info.count == 2);
    for (uint32_t row = 0; row < 2; ++row) {
        for (uint32_t end = 0; end < 2; ++end) {
            const cosmos_projection_endpoint p = {h,row,end,0};
            int32_t order = 2;
            OK(cosmos_v1_algebraic_projection_compare_integer(ctx,p,limits[row][end],&order));
            CHECK(order == 0);
        }
    }
}

int main(void) {
    cosmos_context *ctx;
    OK(cosmos_v1_open(&ctx));
    const cosmos_handle plane = rect(ctx,-8,-5,8,5);
    const cosmos_handle hole = disk3(ctx);
    cosmos_handle ring, raised;
    OK(cosmos_v1_difference(ctx,plane,hole,&ring));
    OK(cosmos_v1_offset(ctx,ring,0,&raised));
    OK(cosmos_v1_release(ctx,plane));
    OK(cosmos_v1_release(ctx,hole));

    const cosmos_rational invalid[4] = {{0,0,1},{0,0,1},{0,0,1},{0,0,1}};
    cosmos_handle unchanged = 73;
    STATUS(cosmos_v1_section_on_line(ctx,ring,invalid,unit,4,&unchanged),COSMOS_BAD_ARGUMENT);
    CHECK(unchanged == 73);
    cosmos_cancel *source;
    OK(cosmos_v1_cancel_open(&source));
    OK(cosmos_v1_set_cancel(ctx,source));
    const cosmos_handle first = section(ctx,ring);
    OK(cosmos_v1_cancel_request(source));
    STATUS(cosmos_v1_section_on_line(ctx,raised,axis,unit,5,&unchanged),COSMOS_CANCELLED);
    CHECK(unchanged == 73);
    OK(cosmos_v1_set_cancel(ctx,NULL));
    OK(cosmos_v1_cancel_close(source));

    const cosmos_handle second = section(ctx,raised);
    OK(cosmos_v1_release(ctx,ring));
    OK(cosmos_v1_release(ctx,raised));
    STATUS(cosmos_v1_section_on_line(ctx,ring,axis,unit,5,&unchanged),COSMOS_BAD_HANDLE);
    STATUS(cosmos_v1_section_on_line(ctx,first,axis,unit,5,&unchanged),COSMOS_BAD_HANDLE);
    CHECK(unchanged == 73);
    expect_ring(ctx,first);
    expect_ring(ctx,second);
    cosmos_handle common;
    OK(cosmos_v1_intersection(ctx,first,second,&common));
    OK(cosmos_v1_release(ctx,first));
    OK(cosmos_v1_release(ctx,second));
    expect_ring(ctx,common);
    OK(cosmos_v1_release(ctx,common));
    OK(cosmos_v1_close(ctx));
    puts("圆孔两侧的实际截面均保留，释放原材料后仍可使用");
    return 0;
}
