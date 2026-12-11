# P0 三角网候选

消费不可变 P0 站点或严格线段环。有限凸包分治在可回收 quad-edge 槽内构建 Delaunay。
约束输入复用同一初始网，在实际相邻三角走廊恢复源边，沿受影响的邻边执行 Lawson
翻转，并传播材料标签。向 `cosmos-triangulation-checker` 返回同账临时候选。

使用 `cosmos-pointset-checker` 的 P0 坐标、`cosmos-runtime` 的受控暂存和
`cosmos-intersection` 的可取消堆排序。只有独立 Checker 可以发布永久结果。
