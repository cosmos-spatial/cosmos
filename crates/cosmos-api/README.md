# COSMOS 库内 Rust 门面

本页说明工作区内部 `cosmos-api` 的类型与组合。外部应用通过 [COSMOS C ABI](../cosmos-ffi/README.md) 接入。区域自持，完成一轮公开布尔后可将结果直接传给下一轮。

```rust
use cosmos_api::{Region, Result, symmetric_difference};

fn changed_copper() -> Result<Region> {
    let old = Region::rectangle([0, 0], [6_000, 5_000])?;
    let new = Region::rectangle([1_000, 2_000], [4_000, 4_000])?;
    symmetric_difference(&old, &new)
}
```

`Region::rectangle` 接收同一坐标系的两个整纳米角点。每轴取值范围为 ±1 m，上界须严格大于下界。

`Region::from_directed_boundaries` 接收零条或多条非空闭轮廓。边界按材料在左提交，开边只能出现一次。原轮廓重绕、反向重走或围成的各面不满足严格材料合同，均返回 `CandidateRejected`。

`Region::from_filled_contours` 接收同样的闭轮廓格式。调用方须明确给出 `FillRule::EvenOdd`（奇数绕数）或 `FillRule::NonZero`（非零绕数）。原轮廓可以自交、相切、折返或重绕。每次经过都以其方向计入绕数，只有两侧材料位不同的边进入结果。

原料为整纳米直边且只需查点时，可调用 `Region::locate_filled_contours_batch(&rings, rule, &points)`。其中 `rings` 为 `&[&[Point]]`，每环至少有两个顶点，隐式从末顶点连回首顶点，且每条边的两端必须不同。此入口直接判定同一填充材料的内部、边界及外部，折返和被其他开面盖住的源边按实际材料处理。查询结果保留原序与重复点，可通过 `locate_filled_contours_batch_with_cancel` 使用同一结果合同及取消令牌。

```rust
use cosmos_api::{ArcDirection, DirectedFragment, FillRule, Region, Result};

fn filled_cap() -> Result<Region> {
    let cap = [
        DirectedFragment::Segment { start: [-500, 0], end: [500, 0] },
        DirectedFragment::Arc {
            start: [500, 0], end: [-500, 0], center: [0, 0],
            direction: ArcDirection::Counterclockwise,
        },
    ];
    Region::from_filled_contours(&[&cap], FillRule::NonZero)
}
```

端点和圆心均须以整纳米提交，每轴范围为 ±1 m。前一片段的终点须与后一片段的起点相等，末片段与首片段也须精确接续。片段不得为零长。圆弧的两端须到圆心等距，方向决定从起点首次到达终点的弧，包含大弧。整圆用多段同向弧表示。空批次得到空区域。生成的交点和圆极值保持精确，可以是非整数。容量、资源与输入错误由原调用返回。两个入口均有 `_with_cancel` 版本，接受 `cosmos_api::CancellationToken`。

`unite`、`intersect`、`difference` 和 `symmetric_difference` 分别返回二维正则并、交、有序差和对称差。它们借用输入，一次调用既有区域布尔与发布机制。几何、拓扑、精确坐标及结构化错误均沿用内核合同。

## 平台网格导出与按需精确消费

`export_grid` 把一份精确几何投影为自持的 `GridExport`，原对象可以先释放。
`Grid::new([ox, oy], pitch_nm)` 声明显式整纳米原点及两轴共用的正整纳米格距。
格号从原点按格距计数，正负半格都舍入到偶数格号。
`Grid::nanometer()` 使用零原点和 1 nm 格距，`position_nm` 将格号受检转为整纳米坐标。

```rust
use cosmos_api::{Grid, GridExport, GridGeometry, Region, Result, export_grid};

fn platform_boundary(source: &Region) -> Result<GridExport> {
    export_grid(Grid::new([0, 0], 10)?, GridGeometry::Region(source))
}
```

`point` 保留出现来源及 `exact_point`，后者引用该真点的首次出现。`points_at` 按格号
定位全部出现。`merged` 表示该格还有不同真点，同一真点的重复出现仍由 `exact_point`
关联。`edge` 的索引可在对应精确源读取同一边。端点塌缩由 `collapsed` 标出。
圆弧保留真实方向，并提供量化圆心和以格距为单位的量化半径。
`circle_compatible` 表示半径为正且量化端点满足整数圆方程。
`requires_exact_drawing()` 标出端点塌缩或参数不相容的边，可按该边的源索引请求精确消费。
真整圆的多段弧保持原片段和方向，落到同格的不同端点仍记录为塌缩。

`GridGeometry` 支持 `Point`、`PointSet`、`WireSet`、`Region`、紧凑与一般
`AlgebraicRegion`。普通交、线集普通交和闭内缩可从各自结果借出单维分量分别导出。
普通区域包含原分量及游走，孔是有界补集。一般代数区域提供材料在左的有向游走和后继，
`has_region_components()` 反映是否包含单独的分量目录。线集保留规范边、子区间、
有向来源和原轮廓片段的开闭及邻接记录。导出可用于读取或绘制，后续精确几何运算继续使用原 SDK 对象。
`export_grid_with_cancel` 在暂存释放后最后观察取消。超出 `i64` 格号、整纳米坐标或半径范围时整次失败。

`with_exact_export(produce, consume)` 在需要时生产一次精确对象，将借用交给当前作用域
的消费者。消费者可以返回标量或独立派生结果。编译器限制本次所有者的引用及借用视图的寿命。
生产失败保留原错误。消费成功、失败或展开均结束本次所有权。共享页在最后一个合法所有者释放时归还。
此入口也支持三种最近点对报告及各自代表空输入的 `Option`，供调用方直接用原最近点对算子。

```rust
use std::cmp::Ordering;
use cosmos_api::{DistanceGeometry, Point, Result, nearest_points, with_exact_export};

fn selected_distance(left: Point, right: Point, threshold_nm: u64) -> Result<Option<Ordering>> {
    with_exact_export(
        || nearest_points(DistanceGeometry::Point(left), DistanceGeometry::Point(right)),
        |exact| exact.as_ref().map(|pair| pair.distance_nm().compare_integer_nm(threshold_nm)).transpose(),
    )
}
```

## 多区域布尔与有序 CAM

`unite_regions`、`intersect_regions` 和 `symmetric_difference_regions` 接受同一次操作的区域引用切片。空族求并或对称差得到空区域，全交要求至少一个操作数。重复出现的同一掩模按出现次数参与运算，几何只投影一次。

需要按工艺顺序加铜、扣孔或裁边时，可将种子和指令一次交给 `evaluate_region_chain`。差运算用当前累计材料减去指令中的区域。调用只发布最后的区域，保留其真实线段、圆弧和孔。下面先从板形扣除槽口，再把槽口内的一小块材料加回。

```rust
use cosmos_api::{Region, RegionBooleanOperation, RegionInstruction, Result, evaluate_region_chain};

fn copper_with_island() -> Result<Region> {
    let board = Region::rectangle([0, 0], [30_000_000, 10_000_000])?;
    let slot = Region::rectangle([4_000_000, 2_000_000], [8_000_000, 6_000_000])?;
    let island = Region::rectangle([5_000_000, 3_000_000], [7_000_000, 5_000_000])?;
    let steps = [
        RegionInstruction { operation: RegionBooleanOperation::Difference, operand: &slot },
        RegionInstruction { operation: RegionBooleanOperation::Union, operand: &island },
    ];
    evaluate_region_chain(&board, &steps)
}
```

四个入口各有接受 `CancellationToken` 的 `_with_cancel` 版本。失败或取消时，通过本次返回值接收原因。应用可在输入释放后继续使用成功结果。

## 普通闭集合交与区域关系

`intersect_ordinary` 返回两份闭区域的完整普通交。用 `area()`、`contact_curves()`、`isolated_points()` 借读三个部分，或用 `into_parts()` 取得可独立释放的所有者。三个部分均为空时，`is_empty()` 为真。

```rust
use cosmos_api::{Region, RegionIntersectionDimension, Result, intersect_ordinary};

fn shared_edge() -> Result<()> {
    let a = Region::rectangle([0, 0], [100, 100])?;
    let b = Region::rectangle([100, 0], [200, 100])?;
    let common = intersect_ordinary(&a, &b)?;
    assert_eq!(common.dimension(), RegionIntersectionDimension::Curve);
    assert!(common.area().is_empty());
    assert_eq!(common.contact_curves().curve_count(), 1);
    assert_eq!(common.isolated_points().point_count(), 0);
    Ok(())
}
```

三部分从同一精确排列取得，并一次交付。面积部分可继续参加区域布尔。曲段可为闭线段或解析圆弧，`curve(i)` 返回有序精确端点和载体。曲段端点可以与面积边界重合，孤立点仅包含在面积与全部曲段之外的公共点，按精确坐标字典序读取。

使用 `intersection_dimension` 查询普通交的最高维，`intersects` 判断是否存在公共点，`touches` 判断是否有且仅有低维接触。两份符合规范双半圆表示的圆盘直接比较精确圆心距，一般区域查询直接判读已检排列。查询均省去构造输出载荷。上述普通交及三个查询均提供 `_with_cancel` 版本。取消或失败时，当前调用的全部候选会在返回前回收。

### 批量闭圆盘关系

已知一批孔或圆形焊盘的圆心和直径时，`disk_contacts` 一次查全部相交对。保留从零开始的原输入序号，每对较小序号在前。类别区分外切、圆周穿越、两种方向的内切及严格内含和重合。外切的普通交是点，其他命中的普通交均有面积。

```rust
use cosmos_api::{Disk, DiskContacts, Point, RawPoint32, Result, disk_contacts};

fn drill_contacts() -> Result<DiskContacts> {
    let first = Disk { center: Point::try_from_i32(RawPoint32::new(0, 0))?, diameter_nm: 501 };
    let second = Disk { center: Point::try_from_i32(RawPoint32::new(501, 0))?, diameter_nm: 501 };
    let hits = disk_contacts(&[first, second])?;
    for hit in hits.iter() {
        assert_eq!(hit.indices, [0, 1]);
        assert_eq!(hit.kind, cosmos_api::DiskContactKind::ExternalTangent);
    }
    Ok(hits)
}
```

圆心为同一 P0 坐标系下的 `Point`，奇数整纳米直径保持精确半纳米半径。零直径表示空材料，其他来源的序号保持原值。不同输入序号上的相同圆盘报告为重合。结果自持，支持 `get` 和 `iter`，行间顺序由实现决定。可用 `cost` 获取闭盒候选数和本次受控字节数。`disk_contacts_with_cancel` 接受取消令牌。需要能继续参加布尔的独立圆形区域时，可用 `buffer_points_by_diameter` 构造 `Region`。

### 异径圆盘并集

`union_disks(&[Disk])` 一次发布整批闭圆盘的二维正则并集。`union_disks_with_cancel` 接受取消令牌。结果是自持的 `Region`，可读取解析圆弧、精确交点、闭游走和分量，也可继续参与布尔。零直径贡献空材料，奇数直径保持半纳米半径。重复、内含、外切、由多个盘围出的孔以及位于孔内的材料均保持精确集合语义。

## 圆端走线净距

`compare_round_segment_clearance` 精确比较两条圆端直段的净距与整纳米阈值。输入依次是第一条中心段的两个 `Point` 与直径、第二条中心段的两个 `Point` 与直径，最后是阈值。两个直径和阈值均为 `u32`，单位是纳米。`Some(Ordering::Equal)` 表示净距正好等于阈值，阈值为零时覆盖材料相交和相切。任一直径为零返回 `None`，正直径的零长中心段按圆盘处理。比较保留奇直径产生的半纳米半径，无需构造区域。

`round_segment_clearances` 接受左右两份 `&[RoundSegment]` 和一个整纳米阈值，交付全部
小于或等于阈值的对。每行的 `indices` 按左右角色保留两个从零开始的原位置，
`kind` 为 `Less` 或 `Equal`。同一切片可同时传到两侧，每次出现按其角色参与。输入释放后
仍可用 `get` 或 `iter` 读取，行间次序由执行选择。`cost` 给出闭盒候选数、输入借用
字节数、受控峰值及结果申请量。需要取消时传 `CancellationToken` 给
`round_segment_clearances_with_cancel`。

~~~rust
use cosmos_api::{Point, RawPoint32, Result, RoundSegment, RoundSegmentClearanceKind, round_segment_clearances};

fn touching_clearance() -> Result<()> {
    let a = Point::try_from_i32(RawPoint32::new(0, 0))?;
    let b = Point::try_from_i32(RawPoint32::new(5, 0))?;
    let left = [RoundSegment { center: [a; 2], diameter_nm: 3 }];
    let right = [RoundSegment { center: [b; 2], diameter_nm: 3 }];
    let found = round_segment_clearances(&left, &right, 2)?;
    let hit = found.get(0).expect("两圆盘净距为 2 nm");
    assert_eq!(hit.indices, [0, 0]);
    assert_eq!(hit.kind, RoundSegmentClearanceKind::Equal);
    Ok(())
}
~~~

## 整纳米点集

`create_point_set_i32`、`create_point_set_i64` 从同质坐标记录构造 `PointSet`。坐标单位为纳米，每轴允许 ±1 m（含端点），重复点合为一点。

`unite_point_sets`、`intersect_point_sets`、`difference_point_sets` 和 `symmetric_difference_point_sets` 分别求并、交、左减右和对称差。结果按带符号的 `(x, y)` 字典序排列，可在输入释放后读取，也可继续参加集合运算。结果支持至多 10,000,000 个有效点，超过时返回 `RepresentationCapacityExceeded`。构造和集合运算都有 `_with_cancellation` 入口，接受共享的 `CancellationState`。

```rust
use cosmos_api::{RawPoint32, Result, create_point_set_i32, difference_point_sets};

fn removed_points() -> Result<()> {
    let old = create_point_set_i32(&[RawPoint32::new(-20, 3), RawPoint32::new(0, 3)])?;
    let new = create_point_set_i32(&[RawPoint32::new(0, 3)])?;
    let removed = difference_point_sets(&old, &new)?;
    assert_eq!(removed.len(), 1);
    assert_eq!(removed.get(0u64)?.x(), -20);
    Ok(())
}
```

## 一维闭曲线支撑

`WireSet::from_directed_contours` 接收多条有序 `DirectedContour`，每条显式声明 `Open` 或 `Closed`。输入线段和解析圆弧沿用 `DirectedFragment` 的整纳米与坐标范围合同。相邻片段须精确相接，闭轮廓还须首尾相接。开放轮廓可有同坐标的首尾，仍保留两个真实端部。`source(i)` 和 `subinterval(e, i)` 可追溯原始出现、开闭、邻接及方向。重复出现只增加来源记录。

`WireSet` 提供一维正则并、交、有序差和对称差。运算选中非零开线段和开弧后取其闭包，纯点交时正则交为空。`intersect_ordinary` 同时交付共曲段与孤立点，曲段端点一并保留。`into_parts` 可分开持有两个结果，共曲段可继续参加一维布尔。`intersection_dimension` 可跳过载荷构造查询最高维。构造、运算和查询均提供 `_with_cancel` 版本。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment, Result, WireSet};

fn overlap() -> Result<WireSet> {
    let a = [Segment { start: [0, 0], end: [8, 0] }];
    let b = [Segment { start: [4, 0], end: [12, 0] }];
    let cross = [Segment { start: [2, -1], end: [2, 1] }];
    let [a, b, cross] = [&a, &b, &cross].map(|fragments| DirectedContour { fragments, closure: Open });
    let first = WireSet::from_directed_contours(&[a])?;
    let second = WireSet::from_directed_contours(&[b, cross])?;
    let (curves, points) = first.intersect_ordinary(&second)?.into_parts();
    assert_eq!(curves.edge_count(), 1);
    assert_eq!(points.point_count(), 1);
    Ok(curves)
}
```

`contour_self_relation` 从提交的原始轮廓查一处自身关系，`cross_contour_relation` 查不同原轮廓间的一处关系。报告区分穿越、接触和重叠，位置按本次原始批次和顺序解释。两条查询也支持取消。

## 区域边界与线面裁剪

`Region::boundary` 将全部外缘与孔壁提取为自持的 `WireSet`，保留闭游走的方向与来源。
`WireSet::intersect_region` 保留闭材料内的非零曲段，包括与边界重合的部分。
`difference_region` 从支撑扣除闭材料，再取所剩开曲段的闭包，切口端点随曲段保留。
`intersect_region_ordinary` 同时返回共曲段与其覆盖之外的孤立点，例如仅从外侧相切的点。
三个裁剪入口都借用同坐标系的已发布输入，并保留解析弧和精确切口。四个入口均支持 `_with_cancel`。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment, Region, Result, WireSet};

fn clip() -> Result<(WireSet, WireSet)> {
    let region = Region::rectangle([0, 0], [10, 10])?;
    let fragments = [Segment { start: [-5, 4], end: [15, 4] }];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &fragments, closure: Open }])?;
    let inside = wire.intersect_region(&region)?;
    let outside = wire.difference_region(&region)?;
    assert_eq!(inside.edge_count(), 1);
    assert_eq!(outside.edge_count(), 2);
    Ok((inside, outside))
}
```

## 向有理直线正交投影

`Region::project_onto_line` 与 `WireSet::project_onto_line` 返回自持的 `LineProjection`。调用方可以释放原几何和参数，再从结果读取锚、方向和每个区间端点。输入可用整值帧，也可用 `LineProjectionFrame::from_limbs` 提交任意有限精度的规范有理分量，仍受单次资源准入约束。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let board = Region::rectangle([2, 1], [8, 7])?;
let projected = board.project_onto_line(LineProjectionFrame::from_integers([1, 1], [1, 1]))?;
drop(board);

let frame = projected.frame()?;
let first = projected.interval(0).unwrap();
assert!(!first.is_point);
assert_eq!(first.start.center().numerator_limbs(), &[1]);
assert_eq!(first.start.center().denominator_limbs(), &[2]);
assert_eq!(frame.direction[1].numerator_limbs(), &[1]);
# Ok::<(), cosmos_api::Error>(())
```

每条记录是实际投影的非空闭区间。区间按直线参数 `t` 递增，重叠或相接的区间已经归并。线集的垂向闭段可能成为独立单点，此时 `is_point` 为真。端点提供准确的有理中心和可选根项，帧按 `Q=O+t·d` 恢复世界坐标，沿线有向距离为 `t√(d·d)`。带取消或资源账目的调用分别使用 `project_onto_line_with_cancel` 和 `project_onto_line_with_cost`。

## 已发布几何的有证度量

`Region::measure(k)` 返回面积和全部边界长，包括孔壁。面积单位为 nm²，长度单位为 nm。两个闭区间各自包含真实值，宽度至多为相应单位的 `2^-k`。线集的 `WireSet::measure_length(k)` 返回真实一维支撑总长，重复与回走按已归并的支撑计量一次。

```rust
use cosmos_api::{MeasureUnit, Region};

let plate = Region::rectangle([0, 0], [4, 3])?;
let measured = plate.measure(24)?;
drop(plate);

let area = measured.area()?;
assert_eq!(area.unit, MeasureUnit::SquareNanometre);
assert_eq!(area.requested_width_bits, 24);
assert_eq!(area.lower_numerator, area.upper_numerator);
# Ok::<(), cosmos_api::Error>(())
```

每个界用规范的低字在前 `u32` 分子乘 `2^-fraction_bits` 表示，空分子表示零。按界的实际小数位读取，精度请求与内部使用位数分别公开。`measure_with_cancel` / `measure_length_with_cancel` 接受取消令牌，对应 `_with_cost` 版本同时返回受控工作集峰值、已发布源借用、结果分配和实际精化轮数。测量过程只借用冻结几何，结果持有自己的幅值。来源构造和结果后续读取分别计时。

## 线网真面、造面与有限分割

`WireSet::network()` 建立自持的 `WireNetwork`。点号和边号沿用输入的规范目录，
可以读取半边方向、相接、两侧真面、有向来源子区间及原轮廓的开闭。悬线和重复经过保留在线网中。
`face_region(face)` 按本线网的真面号直接构造一件独立的 `Region`。冻结的分界目录只读取
所选面的边，保留其孔。同面桥不进入结果。面 0 返回 `ContractMismatch`，
越界返回 `ResultIndexOutOfRange`。`face_region_with_cancel` 在检查编号前观察取消。
`polygonize()` 分别交付所有有界真面的闭包，两个嵌套闭环形成环带和内盘两件。
`merge_bounded_faces()` 显式合并这些真面。

`Region::split_by_wire(&wire)` 以有限闭支撑分割区域，交付每个剩余连通开面的闭包。
两侧处于同一个真面的悬线或桥不增加件数。真正的内部共缝沿两件的不同边界方向保留。
`RegionParts::part(i)` 借读一件的精确边、点、游走及内外分量。
`extract(i)` 仅复制这一件的冻结记录，得到可以单独持有和继续布尔的常规 `Region`。
构造和提取均有 `_with_cancel` 版本。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment, Region, Result, WireSet};

fn split_panel() -> Result<Region> {
    let panel = Region::rectangle([0, 0], [12, 8])?;
    let seam = [Segment { start: [-2, 4], end: [14, 4] }];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &seam, closure: Open }])?;
    let parts = panel.split_by_wire(&wire)?;
    assert_eq!(parts.len(), 2);
    parts.extract(0)
}
```

## 区域点定位

`Region::locate` 接收当前区域坐标系内的整纳米 `Point`，返回 `Interior`、`Boundary` 或 `Exterior`。已发布的线段、解析圆弧、孔和二次端点按精确几何判定。区域为空时每个查询都为 `Exterior`。

```rust
use cosmos_api::{Point, RawPoint32, Region, RegionPointLocation, RegionPointLocations, Result};

fn locate_pads() -> Result<RegionPointLocations> {
    let copper = Region::rectangle([0, 0], [40, 30])?;
    let center = Point::try_from_i32(RawPoint32::new(10, 10))?;
    let edge = Point::try_from_i32(RawPoint32::new(40, 10))?;
    let results = copper.locate_batch(&[center, edge, center])?;
    assert_eq!(results.get(1), Some(RegionPointLocation::Boundary));
    assert_eq!(results.get(2), Some(RegionPointLocation::Interior));
    Ok(results)
}
```

`locate_batch` 建立当次调用的索引，结果按原序返回，包含每次重复查询。`get`、`iter` 和 `len` 可在释放区域及查询点后继续使用。`cost` 给出已成功调用的借用、结果申请和受控工作集峰值。单点和批量均有 `_with_cancel` 入口，支持在最终提交前取消，失败时回收本次暂存和未交付结果。

### 到闭材料和到真实边界的距离

`nearest_material` 度量到整个闭材料的距离，材料内点和边界点的最近材料为查询点自身，平方距为零。`nearest_boundary` 只度量到实际边界，孔边、孔中岛边和外壳边都参与。对下面的正方形中心，材料查询返回零和自身，边界查询返回平方距 2,500 nm² 与四个并列垂足。

```rust
use cosmos_api::{Point, RawPoint32, Region, Result};

fn compare_distances() -> Result<()> {
    let copper = Region::rectangle([100, 100], [200, 200])?;
    let center = Point::try_from_i32(RawPoint32::new(150, 150))?;
    let material = copper.nearest_material(center)?;
    let boundary = copper.nearest_boundary(center)?;
    assert_eq!(material.get().nearest.unwrap().point_count(), 1);
    let nearest = boundary.get().nearest.unwrap();
    assert_eq!(nearest.squared_distance.center().numerator_limbs(), &[2500]);
    assert_eq!(nearest.point_count(), 4);
    Ok(())
}
```

两种查询共用 `PointRegionDistanceResult` 和 `PointRegionDistances`。平方距离以有理数或一层带号根式读取，见证可含全部孤立点、最大闭弧和整圆。空区域的 `nearest` 为 `None`。用 `nearest_material_batch` 或 `nearest_boundary_batch` 按输入顺序消费多个查询，单点及批量均支持 `_with_cancel`。结果自持，可在释放输入后继续读回。

### 闭几何之间的最近点对

`nearest_points` 接受任意顺序的 `DistanceGeometry::Point`、`Wire`、`Region`、`RegionPoint` 和 `WirePoint`。普通区域交或线集交的精确交点可直接传入对应的 `*Point` 变体。`WireSet` 由真实闭线段和解析圆弧组成，`Region` 表示包含边界的材料，允许孔和多个分量。入口先观察取消，再检查空集。两侧之一为空时直接返回 `Ok(None)`，两侧均非空时要求普通精确点的两轴在同一个有理或实二次域内，独立拼装的两个坐标若跨越不同二次域，返回 `ContractMismatch`。非空结果自持，`left()` 和 `right()` 分别给出各自操作数上达到最小距离的一组实际点。发生接触、重叠或包含时，两点为同一个实际公共点。并列时返回任意一组，点面查询若需全部并列可调用 `nearest_material`。

```rust
use cosmos_api::{DistanceGeometry, Point, RawPoint32, nearest_points};
use core::cmp::Ordering;

fn example() -> cosmos_api::Result<()> {
    let a = Point::try_from_i32(RawPoint32::new(0, 0))?;
    let b = Point::try_from_i32(RawPoint32::new(3, 4))?;
    let pair = nearest_points(DistanceGeometry::Point(a), DistanceGeometry::Point(b))?
        .expect("两个点均存在");
    assert_eq!(pair.distance_nm().compare_integer_nm(5)?, Ordering::Equal);
    let squared = pair.squared_distance(); // 精确的平方纳米值 25。
    assert_eq!(squared.source_root_count(), 0);
    Ok(())
}
```

`distance_nm()` 表示 `squared_distance()` 的非负平方根，整纳米阈值比较保留精确等号。平方距及两点坐标可通过 `AlgebraicScalarView` 读取有理系数、共用有理源根及外层平方根。`nearest_points_with_cancel` 支持量测取消，`compare_integer_nm_with_cancel` 支持阈值比较取消。

### 闭圆盘外扩后的最近点对

`nearest_offset_points` 直接接受由 `AlgebraicRegion::offset_region` 或 `offset_convex_polygon` 返回的外扩，以 `OffsetDistanceOperands::OffsetLeft`、`OffsetRight` 或 `Both` 表达实际顺序。普通侧接受 `DistanceGeometry` 的全部几何。入口先观察取消，再检查每个代数操作数的外扩资格。可用 `disk_offset_measurement_radius_nm()` 查询，真实零半径外扩返回 `Some(0)`。内缩（含零半径）、缓冲及代数布尔结果报 `ContractMismatch`。资格检查通过后，任一操作数为空时直接返回 `Ok(None)`，否则进入普通源量测并检查普通精确点的数域。

一般外扩增持同一次构造经过核验的原料 `Region` 冻结页。紧凑凸外扩从已核规范顶点重建量测所需的原料。量测按实际源闭集求精确最近点对，并沿连线按外扩半径移动见证。源距为 `D`，两侧外扩半径和为 `r` 时，外扩后的距离为 `max(D−r, 0)`。孔、多分量、非有理载线和高次端点均保持真实闭集语义。外扩原料的 SDK 对象和量测输入均可分别释放。

`OffsetNearestCoordinate::Original` 直接给出 `AlgebraicScalarView`。`Shifted` 给出源坐标 `origin`、另一侧最近源坐标 `toward`、正的源平方距 `s` 和半径 `r`，轴值为 `origin + r·(toward−origin)/√s`。两轴共享同一正根。平方距为 `OffsetSquaredDistance::Zero` 或由源平方距与半径和复合出的 `(√s−r)²`。`distance_nm().compare_integer_nm(t)` 直接作精确整纳米阈值比较，量测和比较均有 `_with_cancel` 形式。

```rust
use cosmos_api::{AlgebraicRegion, DistanceGeometry, OffsetDistanceOperands, Region, nearest_offset_points};
use core::cmp::Ordering;

fn gap() -> cosmos_api::Result<()> {
    let copper = Region::rectangle([0, 0], [4, 4])?;
    let expanded = AlgebraicRegion::offset_region(&copper, 1)?;
    let pad = Region::rectangle([7, 1], [8, 3])?;
    let pair = nearest_offset_points(OffsetDistanceOperands::OffsetLeft(&expanded, DistanceGeometry::Region(&pad)))?
        .expect("两份材料均非空");
    assert_eq!(pair.distance_nm().compare_integer_nm(2)?, Ordering::Equal);
    Ok(())
}
```

### 已发布代数闭几何直接量测

`nearest_algebraic_points(left, right)` 的两侧可独立选用 `AlgebraicDistanceGeometry`。用 `Region` 接收凸或一般内缩、线弧缓冲、代数布尔以及外扩产生的 `AlgebraicRegion`。用 `Inset` 量测 `AlgebraicInset` 的二维材料、闭余曲线和孤点的并集，用 `ConvexInset` 接收凸内缩的各维度结果。普通几何用 `DistanceGeometry::… .into()` 传入。也可以传入已发布的紧凑代数点、精确点视图或紧凑闭线段。

孔中的几何只在接触实际孔壁或其他材料时取得零距。两份闭几何的接触、重叠和包含会返回同一个实际公共点，左右点始终对应输入顺序。空集返回 `Ok(None)`，并列时交付一组点对。平方距和坐标的 `expression_roots()` 给出分子、正分母的节点号。通过 `expression(i)` 可读取规范有理常数、算术节点和非负平方根节点，所有子节点号指向当前结果中更早的节点。结果在输入释放后继续可用。`distance_nm().compare_integer_nm(t)` 保留整纳米阈值的精确等号。`nearest_algebraic_points_with_cancel` 和 `compare_integer_nm_with_cancel` 提供可取消形式。

```rust
use cosmos_api::{AlgebraicDistanceGeometry, AlgebraicRegion, DistanceGeometry, Region, nearest_algebraic_points};
use core::cmp::Ordering;

fn gap_after_erosion() -> cosmos_api::Result<()> {
    let copper = Region::rectangle([0, 0], [10, 10])?;
    let inset = AlgebraicRegion::inset_region_ordinary(&copper, 2)?;
    let pad = Region::rectangle([10, 4], [11, 6])?;
    let pair = nearest_algebraic_points(
        AlgebraicDistanceGeometry::Inset(&inset),
        DistanceGeometry::Region(&pad).into(),
    )?.expect("两份材料均非空");
    assert_eq!(pair.distance_nm().compare_integer_nm(2)?, Ordering::Equal);
    Ok(())
}
```

## 区域结果读取

已在同一工作区通过库内入口取得 `PublishedRegion` 的调用者可用 `Region::from(published)` 接管它。原发布载荷直接移交，线段、解析圆弧、孔与精确坐标均可参加四种具名运算。

使用 `point`、`edge`、`walk` 和 `component` 借出当前结果的精确数据。分量 0 为无界外部，孔分量可查询以它为右邻的边号。编号仅在同一结果内有意义。

## 凸多边形与闭圆盘的精确外扩

`AlgebraicRegion::offset_convex_polygon` 接收顺序排列的 P0 整纳米顶点与 `u32` 整纳米半径。首尾隐式连边，支持顺逆方向、起点轮换与同向共线细分。输入须为一个满维简单凸多边形，至多 10,000,000 个点。零半径保留原多边形。派生边界可超出 P0 的坐标范围。

`boundary_piece_count` 和 `boundary_piece(i)` 读取结果中的闭曲段。有向边界材料在左。匹配 `Segment(segment)` 后可读取 `normal()`、`offset()` 和 `endpoints()`。匹配 `Arc(arc)` 后可读取 `center()`、`radius()`、`endpoints()` 和 `direction()`。点通过 `coordinates()` 读取两轴。端点、圆心和半径以纳米计。圆盘外扩的载线法向分量以纳米计，载线方程右端以平方纳米计。

这些几何值通过只读访问方法返回。标量的 `radical_quotient()` 在采用 `constant + numerator / √radicand` 的表达时返回三个参数，平方根取正实根。调用者可在原顶点销毁后继续查询。

```rust
use cosmos_api::{AlgebraicBoundaryPiece, AlgebraicPointLocation, AlgebraicRegion, Point, RawPoint32, Result};

fn rounded_triangle() -> Result<()> {
    let [a, b, c] = [[0, 0], [4, 0], [4, 4]]
        .map(|[x, y]| Point::try_from_i32(RawPoint32::new(x, y)));
    let rounded = AlgebraicRegion::offset_convex_polygon(&[a?, b?, c?], 1)?;
    let Some(AlgebraicBoundaryPiece::Segment(edge)) = rounded.boundary_piece(4) else {
        panic!("应读到斜边");
    };
    assert_eq!(edge.offset().radical_quotient(), Some((0, 32, 32))); // 精确载线 y = x + √2
    assert!(rounded.try_to_region()?.is_none());
    assert_eq!(rounded.locate(Point::default())?, AlgebraicPointLocation::Interior);
    Ok(())
}
```

`try_to_region` 返回 `Ok(Some(region))` 时保留完整闭集合，可继续 `Region` 布尔。此入口在存在无理载线时返回 `Ok(None)`。取消、预算、容量和实际分配失败使用 `Err`。构造、转换及 P0 三态定位均有 `_with_cancel` 入口。

## 已发布区域的精确闭圆盘外扩

`AlgebraicRegion::offset_region(&region, radius_nm)` 计算旧 `Region` 与闭圆盘的精确 Minkowski 和。输入可含非凸外形、孔、多分量和解析圆弧。零半径保持原闭材料。结果可在原区域释放后继续读取，取消版本为 `offset_region_with_cancel`。

`boundary_piece_view(i)` 提供完整载体、起终点与弧向。一般标量按 `(A+B√Δ)/D` 读取，外根取非负实根，`D` 真实严格正。先读 `source_root_count` 和 `source_radicand`，再按源根掩码读四个系数表的规范有理幅值。凸外扩与凸内缩的原紧凑值仍可通过 `boundary_piece` 按值独立读取。该入口对一般结果的合法编号返回 `Expanded`，同编号的借用视图包含完整精确值。用 `boundary_piece_topology` 读取游走编号和后继，编号仅对当前结果有效。

`locate` 按实际出边的闭关联和开面材料区分内部、边界与外部。现有旧域能够表示全部所留载体时，`try_to_region` 重建必要二次或有理端点并重新签发。几何超域为 `Ok(None)`，容量、预算、实际申请失败及取消各自返回运行错误。

## 代数区域的二维正则布尔

`AlgebraicRegion::{unite, intersect, difference, symmetric_difference}` 接受一个有序二元组，支持 `(&AlgebraicRegion, &AlgebraicRegion)`、`(&Region, &AlgebraicRegion)` 和 `(&AlgebraicRegion, &Region)`。每个运算都有接受 `CancellationToken` 的 `_with_cancel` 版本。两个旧 `Region` 继续使用 SDK 同名自由函数。

这些入口接受凸外扩、凸内缩面积结果、一般外扩和此前代数布尔的结果。输出是二维材料开面的闭包，交集只有共点或共边时为空。差集从左侧去除右侧材料。结果保留实际边界的解析圆弧与必要精确端点，可在操作数释放后继续读取或参加下一次布尔。使用 `boundary_piece_view`、`boundary_piece_topology` 和 `locate` 读取结果，或用 `try_to_region` 尝试无损回转。

```rust
use cosmos_api::{AlgebraicRegion, Region, Result};

fn clip_clearance(copper: &Region, window: &Region) -> Result<AlgebraicRegion> {
    let enlarged = AlgebraicRegion::offset_region(copper, 10)?;
    AlgebraicRegion::intersect((&enlarged, window))
}
```

## 点集与线网的闭圆盘缓冲

`buffer_points(&points, radius_nm)` 以普通 `Region` 返回全部点盘的并。输入是 P0 点集，结果的圆弧端点可以超出整纳米入口范围。`wire.buffer(radius_nm)` 将实际闭线段和圆弧扫成自持 `AlgebraicRegion`，适用于开闭线网、分支和多分量。原源方向或重复经过不改变材料。空输入或零半径返回空二维区域。

两类接口都可按整纳米直径调用 `buffer_points_by_diameter` 或 `WireSet::buffer_by_diameter`。奇数直径使用精确半纳米半径。半径及直径入口都有对应的 `_with_cancel` 版本。

单点缓冲以两个完整半圆直接发布普通 `Region`。所得圆盘支持读取解析弧和精确端点，也可用于普通交、维度查询和区域布尔。

```rust
use cosmos_api::{AlgebraicRegion, PointSet, Region, Result, WireSet, buffer_points_by_diameter};

fn manufacturing_layers(drills: &PointSet, signal: &WireSet) -> Result<(Region, AlgebraicRegion)> {
    Ok((buffer_points_by_diameter(drills, 300_000)?, signal.buffer_by_diameter(150_000)?))
}
```

## 凸多边形的精确闭圆盘内缩

`AlgebraicRegion::inset_convex_polygon_ordinary` 返回可以把闭圆盘完整放入原凸材料的全部圆心。输入顶点和半径合同与凸外扩相同。匹配 `ConvexInset` 可区分 `Empty`、`Point(point)`、`Segment(segment)`、`Area(region)`。点和闭线段的准确坐标可直接读取。正则入口 `inset_convex_polygon` 返回 `AlgebraicRegion`，闭结果消失或只剩点、线段时返回空区域。零半径保留原材料。两个入口均有可取消版本。

内缩角点的坐标可通过 `radical_sum()` 读取 `(constant, weights, roots, denominator)`，即 `(constant + weights[0]√roots[0] + weights[1]√roots[1]) / denominator`。面积结果可用同一组边界读取、精确 P0 定位及无损回转方法。转换只要求结果中具有非零长度的实际载线属于旧 `Region` 的有理域。

```rust
use cosmos_api::{AlgebraicRegion, ConvexInset, Point, RawPoint32, Result};

fn unique_center() -> Result<()> {
    let [a, b, c] = [[0, 0], [4, 0], [0, 3]]
        .map(|[x, y]| Point::try_from_i32(RawPoint32::new(x, y)));
    let ConvexInset::Point(center) =
        AlgebraicRegion::inset_convex_polygon_ordinary(&[a?, b?, c?], 1)? else {
        panic!("应保留唯一中心");
    };
    let [x, y] = center.coordinates(); // 实际位置 (1, 1)
    assert!(x.radical_sum().is_some() && y.radical_sum().is_some());
    Ok(())
}
```

## 已发布线弧区域的闭圆盘内缩

`AlgebraicRegion::inset_region(&region, radius_nm)` 返回可放置整只闭圆盘的中心集的二维正则化。`inset_region_ordinary` 同时交付面积、余曲线和孤立点。两者都接受含孔、多分量和解析弧的普通 `Region`，半径以整纳米计，零半径保留原材料。两种入口都有 `_with_cancel` 版本。

普通结果的 `area` 可继续参与代数布尔。通过 `curves.piece(i)` 读取解析余曲线，通过 `points.point(i)` 读取孤立点的两个精确标量。余曲线的端点可以与面积接触。释放源输入或其余分维结果后，各结果均可继续读取。

```rust
use cosmos_api::{AlgebraicInset, AlgebraicRegion, Region, Result};

fn available_centers(copper: &Region, disc_radius_nm: u32) -> Result<AlgebraicInset> {
    AlgebraicRegion::inset_region_ordinary(copper, disc_radius_nm)
}
```

## P0 Delaunay 与线段材料约束三角网

`delaunay(&points)` 消费已发布的整纳米 `PointSet`。`dimension()` 区分空集、孤点、
共线链和平面网。`constrained_delaunay(CdtInput { outer, holes })` 消费一个简单线段外环
与零个或多个严格内孔。环由端点顺序给出并隐式闭合，外环和孔均可反向输入。同向共线
分点和两侧实际原边全部保留，边界接触、交叉、折返、嵌套孔和外置孔返回合同错误。
两个入口均有 `_with_cancel` 版本，返回结果自持。

`point(i)`、`edge(i)` 和 `triangle(i)` 按值读取。同一个三角形的顶点逆时针，第 i 侧
从顶点 i 到下一顶点，可读邻面及其对应侧号。约束边保留 `ring`、`edge` 和输出边方向上的
`material_left`，环 0 是外环，孔按输入顺序自 1 编号。材料消费者只选择 `material == true`
的有限三角形，孔或位于凸包内的外部区域仍可按有限面读取。

```rust
use cosmos_api::{CdtInput, Point, RawPoint32, Result, constrained_delaunay};

fn frame() -> Result<()> {
    let point = |[x, y]: [i32; 2]| Point::try_from_i32(RawPoint32::new(x, y));
    let [a, b, c, d] = [[0, 0], [20, 0], [20, 20], [0, 20]].map(point);
    let outer = [a?, b?, c?, d?];
    let [a, b, c, d] = [[6, 6], [14, 6], [14, 14], [6, 14]].map(point);
    let hole = [a?, b?, c?, d?];
    let mesh = constrained_delaunay(CdtInput { outer: &outer, holes: &[&hole] })?;
    assert_eq!(mesh.material_triangle_count(), 8);
    Ok(())
}
```

## 整纳米直边材料的 Minkowski 和

`polygon_minkowski_sum(a, b)` 计算所有 `p + q` 的闭集合，其中 `p`、`q` 分别取自两份材料。
非空操作数用 `Some(CdtInput { outer, holes })`，其环方向可任意。`None` 表示空材料，即使一侧
为空也核对另一侧的原环和孔。`polygon_minkowski_sum_with_cancel` 接受取消 token。

结果是可继续做精确布尔运算的自主 `Region`。原料使用 P0 整纳米顶点，派生顶点可达到每轴
±2 m，非凸子和合并生成的有理交点原样保留。严格内孔可在求和后缩小或消失。

```rust
use cosmos_api::{CdtInput, Point, Region, polygon_minkowski_sum};

fn closed_sum(a: &[Point], b: &[Point]) -> cosmos_api::Result<Region> {
    polygon_minkowski_sum(
        Some(CdtInput { outer: a, holes: &[] }),
        Some(CdtInput { outer: b, holes: &[] }),
    )
}
```
