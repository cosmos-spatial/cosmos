# 整纳米 PointSet

本 crate 提供 `create_point_set_i32`、`create_point_set_i64` 及相应的可取消入口。调用方以共享切片提交同质坐标记录，同步调用保留原始顺序与内容。结果按 x、y 字典序逐点遍历，重复记录合为一个点。结果的共享持有、按值读取及迭代由 `cosmos-pointset-checker` 定义和签发。

合法 P0 `Point` 支持按坐标判等，以及 `compare_xy`、`orientation`、`on_closed_segment`、`compare_squared_distance`。四项谓词也适用于由点集读回的按值点。`PointSet` 的 `Eq` 依据已检的规范坐标序列，忽略构造时的输入顺序和重复项。上述操作无动态分配。

`compare_point_segment_squared_distance` 和 `compare_segment_segment_squared_distance` 精确比较闭支撑间的最短平方距离与整数阈值。线段允许退化成点。内部垂足的距离比较使用拓宽后的整数交叉乘积，保留分数平方距离的真实次序。

`compare_segment_segment_quadrupled_squared_distance` 共享相同闭段判据，以 `u128` 比较最短平方距离的四倍。它供圆端走线按半纳米半径比较净距，保留半整数阈值的真次序。

构造在取得 Checker 的准入对象后物化平移键。每轴加 10⁹ 后落在 [0, 2×10⁹]，两个轴占用 `u64` 的高、低 32 位，键与坐标对一一对应且保持字典序。`cosmos-index::stable_sort` 使用两列排列。第一次去重扫描得到有效点数，定容建立候选；第二次扫描按排序位置从原始坐标记录取值，写入候选。整块排序存储在独立检查前归还。构造的最坏时间为 O(n log(n+1))，其中 n 是去重前点数；最终复制每段至多读 256 个排序位置。

[准入、独立 Checker 与结果](../../verification/cosmos-pointset-checker/README.md) · 任务与适用规范

集合运算共享已发布点集的严格有序约束。两个游标每次消费余下最小点，坐标相等时同时消费，分别按仅左、共有、仅右三种归属选择输出。第一次扫描确定实际点数，第二次写入定容候选。已证明必空的输入关系直接构造零容量候选。完整调用的时间为 O(n+m)，其中 n、m 为输入点数，除 k 个结果字与非空共享控制块外只需 O(1) 辅助空间。

两输入点数之和用于规划。独立存在的输入均已通过 P0 认证。有效结果过 10,000,000 点时返回 `RepresentationCapacityExceeded`，在分配候选前结束。公开入口和链式使用示例见 [COSMOS 应用接口](../../cosmos-api/README.md#整纳米点集)。
