# COSMOS C SDK v1

适用于 Windows x64 / MSVC。分发目录提供 C 头文件、`lib/cosmos.dll.lib` 和 `bin/cosmos.dll`。长度单位默认为纳米。

下面的 C11 程序创建两个共享一条边的矩形，读取普通交的维度。维度为 `COSMOS_DIM_CURVE` 时，两个区域共边接触。

```c
#include <cosmos/cosmos.h>
#include <stdio.h>

int main(void) {
    cosmos_context *ctx = NULL;
    if (cosmos_v1_open(&ctx) != COSMOS_OK) {
        return 1;
    }

    cosmos_handle left = 0;
    cosmos_handle right = 0;
    cosmos_dimension dimension = COSMOS_DIM_EMPTY;
    cosmos_status status = cosmos_v1_rectangle(
        ctx, (cosmos_point){0, 0}, (cosmos_point){1000, 1000}, &left);
    if (status == COSMOS_OK) {
        status = cosmos_v1_rectangle(
            ctx, (cosmos_point){1000, 0}, (cosmos_point){2000, 1000}, &right);
    }
    if (status == COSMOS_OK) {
        status = cosmos_v1_intersection_dimension(ctx, left, right, &dimension);
        if (status == COSMOS_OK) {
            printf("Intersection dimension: %d\n", (int)dimension);
        }
    }

    cosmos_status closed = cosmos_v1_close(ctx);
    return status == COSMOS_OK && closed == COSMOS_OK && dimension == COSMOS_DIM_CURVE ? 0 : 1;
}
```

在 MSVC 开发者 PowerShell 中进入 SDK 目录，把示例保存为 `touch.c`，再编译并运行。预期输出为 `Intersection dimension: 1`。

```powershell
cl.exe /nologo /std:c11 /utf-8 /W4 /WX /Iinclude touch.c lib/cosmos.dll.lib /Fe:bin/touch.exe
& './bin/touch.exe'
```

上下文关闭时回收该上下文仍持有的对象。需要提前释放单个对象时，使用 `cosmos_v1_release`。各入口的输入域、返回值和寿命合同见随附头文件。

SDK 按 `MIT OR Apache-2.0` 发布。两份许可文本位于分发目录根部。
