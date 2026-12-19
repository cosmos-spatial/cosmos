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

### 按工艺顺序组合普通和代数区域

`evaluate_mixed_region_chain` 的种子和每个右操作数可以分别选用 `Region` 或 `AlgebraicRegion`。例如，从板形中减去一个带圆角的避让区，再在其中补回一个焊盘。若颠倒这两步，最后扣除避让区会同时移走焊盘。

```rust
use cosmos_api::{
    AlgebraicRegion, MixedRegionInstruction, Region, RegionBooleanOperation::{Difference, Union},
    evaluate_mixed_region_chain, relate_regions,
};

let board = Region::rectangle([0, 0], [100, 60])?;
let slot = Region::rectangle([25, 15], [75, 45])?;
let clearance = AlgebraicRegion::offset_region(&slot, 3)?;
let pad = Region::rectangle([40, 20], [60, 40])?;
let cut = MixedRegionInstruction { operation: Difference, operand: (&clearance).into() };
let add = MixedRegionInstruction { operation: Union, operand: (&pad).into() };
let with_pad = evaluate_mixed_region_chain(&board, &[cut, add])?;
let without_pad = evaluate_mixed_region_chain(&board, &[add, cut])?;
let restored = AlgebraicRegion::difference((&with_pad, &without_pad))?;
assert!(relate_regions(&restored, &pad)?.same_set());
# Ok::<(), cosmos_api::Error>(())
```

所有步骤按原序执行二维正则布尔。相同掩模的多次出现保留各自作用，只有接触点或共边的交集没有面积。整条链共用一次精确排列，交付一份可继续使用的 `AlgebraicRegion`。空链保留种子的几何。带取消令牌的版本为 `evaluate_mixed_region_chain_with_cancel`。

### 追溯有序链的成品边界

`trace_mixed_region_chain` 在完成同一条有序布尔链时记录边界来源。沿成品片方向读取正长子段，左侧是成品材料，右侧是外部。每个 `source(i)` 是一条与子段重合的输入规范边，附带原输入位置、操作和反向位。输入位置 0 表示并入种子，位置 1 对应指令下标 0，以此类推。同一掩模重复出现时分别列出。

`left` 和 `right` 各有三项。覆盖数 `depth` 只计这一侧开面被多少输入位置覆盖。`last_write` 指向最后一条能直接确定当前值的输入，其中并入真写真，与假求交或减去真写假。`inverted` 表示其后有奇数次异或真。没有强制赋值时，从假开始计全部异或。赋值项可能来自另一块完全覆盖或完全避开这里的掩模，几何来源只记录共段的边。

```rust
use cosmos_api::{MixedRegionInstruction, Region, RegionBooleanOperation::Difference, trace_mixed_region_chain};

let copper = Region::rectangle([0, 0], [5, 6])?;
let cut = Region::rectangle([5, 0], [10, 6])?;
let trace = trace_mixed_region_chain(&copper, &[
    MixedRegionInstruction { operation: Difference, operand: (&cut).into() },
])?;
drop((copper, cut));

let mut found = false;
for piece in 0..trace.boundary_piece_count() {
    for i in 0..trace.span_count(piece).unwrap() {
        let s = trace.span(piece, i).unwrap();
        if s.source_count() == 2 {
            assert_eq!((s.left.depth, s.right.depth), (1, 1));
            assert_eq!(s.right.last_write.unwrap().operation, Difference);
            assert!(s.source(1).unwrap().reversed);
            found = true;
        }
    }
}
assert!(found);
let material = trace.into_region();
assert!(!material.is_empty());
# Ok::<(), cosmos_api::Error>(())
```

`trace_mixed_region_chain_with_cancel` 接受取消令牌。成功结果自持，`into_region` 移出材料并释放追溯目录。

### 混合区域中有几层材料重叠

`region_coverage` 接受普通区域和代数区域组成的切片。每个开面按覆盖它的输入位置计数，最后把选中开面的边界补齐。相邻的两张版图只有共边时，不会产生两层重叠的面积。相同的输入列两次就算两层。

```rust
use cosmos_api::{AlgebraicRegion, Region, RegionCoverage::*, region_coverage, relate_regions};

let pad = Region::rectangle([0, 0], [12, 6])?;
let copper = AlgebraicRegion::offset_region(&pad, 2)?;
let mask = Region::rectangle([5, 0], [16, 6])?;
let layers = [(&pad).into(), (&copper).into(), (&mask).into()];

let triple = region_coverage(&layers, Exactly(3))?;
let expected = Region::rectangle([5, 0], [12, 6])?;
assert!(relate_regions(&triple, &expected)?.same_set());
let overlap = region_coverage(&layers, AtLeast(2))?;
assert!(relate_regions(&overlap, &triple)?.covers());
# Ok::<(), cosmos_api::Error>(())
```

`AtLeast(1)` 取并集，非空族的 `AtLeast(layers.len())` 取全交，`Odd` 取对称差。两种阈值都必须为正，零会选中无界外部，返回 `ContractMismatch`。合法规则作用于空族或阈值超过输入份数时得到空区域。`region_coverage_with_cancel` 支持取消。结果为自持 `AlgebraicRegion`。

### 追溯覆盖边界的层数和输入边

`trace_region_coverage` 在同一次排列里保留结果边界各段的解释。沿结果规范边前进，左边是选中的材料，右边是未选中的开面。例如，恰好两层的区域可能紧邻三层区域。反向来源表示这份输入的材料在结果边的右边。

```rust
use cosmos_api::{Region, RegionCoverage::Exactly, trace_region_coverage};

let left = Region::rectangle([0, 0], [4, 5])?;
let right = Region::rectangle([4, 0], [9, 5])?;
let inputs = [(&left).into(), (&right).into(), (&left).into()];
let trace = trace_region_coverage(&inputs, Exactly(2))?;
let mut shared = 0;
for i in 0..trace.boundary_piece_count() {
    for j in 0..trace.span_count(i).unwrap() {
        let span = trace.span(i, j).unwrap();
        if span.right_depth != 1 { continue; }
        shared += 1;
        assert_eq!((span.left_depth, span.source_count()), (2, 3));
        let neighbor = span.source(1).unwrap();
        assert_eq!(neighbor.input, 1);
        assert!(neighbor.reversed && right.edge(neighbor.edge as usize).is_some());
    }
}
assert_eq!(shared, 1);
let material = trace.into_region();
assert!(!material.is_empty());
# Ok::<(), cosmos_api::Error>(())
```

`span.geometry` 给出实际有向子段。一条规范边可以由多个来源不同的子段组成。来源只列与该段共线或共弧且覆盖整个开段的输入边，端点接触不计。输入位置和局部边号均从零起。普通区域以 `edge` 查询，代数区域以 `boundary_piece_view` 查询。输入可在调用后释放。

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

### 两区域的九格空间关系

`relate_regions(&left, &right)` 接受任意两份 `Region` 或 `AlgebraicRegion`。用 `dimension(row, column)` 分别指定点相对左、右材料的位置，取两种位置同时成立的最高维。行、列均可选内部、边界、外部。相交的面积可能遮住其他位置的孤立接触点，需要这些点的坐标时用普通交。

```rust
use cosmos_api::{Region, RegionPointLocation::Boundary, RegionIntersectionDimension::Curve,
    Result, relate_regions};

fn flush_pad() -> Result<()> {
    let copper = Region::rectangle([0, 0], [30, 20])?;
    let pad = Region::rectangle([0, 4], [12, 16])?;
    let r = relate_regions(&copper, &pad)?;
    assert!(r.covers());
    assert!(!r.contains_in_interior());
    assert_eq!(r.dimension(Boundary, Boundary), Curve);
    assert!(!r.touches()); // 焊盘内部也落在铜形内部
    Ok(())
}
flush_pad().unwrap();
```

`covers()` 表示左侧覆盖右侧，`covered_by()` 反向判断。允许贴边，任何集合都覆盖空集。`contains_in_interior()` 要求右侧非空且全部落在左侧开内部。`same_set()` 包含两空相等。`overlaps()` 要求有共同开面且互不覆盖。用 `intersection_dimension()`、`intersects()`、`touches()` 读取普通交最高维、是否相交和是否仅接触。所有读取共用一次查询的内联结果。可取消版本为 `relate_regions_with_cancel`。

### 静态场景的邻居和冲突

把一件焊盘、走线或成品铜区作为一个 `SceneObject`。材料为 `Region` 或 `AlgebraicRegion`，应用指定同批唯一的 `id`。规则引用从零开始的对象位置。下例中，焊盘贴近铜区左边，包覆余量恰好 2 nm。它与另一个焊盘间隔 6 nm，虽在 3 nm 邻域之外，仍违反整批 7 nm 的净距下限。

```rust
use cosmos_api::{Region, SceneObject, SceneRule, SceneRequirement::*, query_scene};
let copper = Region::rectangle([0,0],[10,12])?;
let pad = Region::rectangle([2,3],[8,9])?;
let next = Region::rectangle([14,3],[18,9])?;
let items = [
    SceneObject { id: 51, material: (&copper).into() },
    SceneObject { id: 23, material: (&pad).into() },
    SceneObject { id: 90, material: (&next).into() },
];
let rules = [
    SceneRule { pair: None, requirement: Clearance(7) },
    SceneRule { pair: Some([0,1]), requirement: Covers(2) },
];
let scene = query_scene(&items, &rules, 3)?;
let row = scene.pair(2).unwrap();
assert_eq!(row.ids, [23,90]);
assert!(!row.is_neighbor());
assert_eq!(row.conflicts, [0]);
assert_eq!(scene.incident(1).unwrap(), [0,2]);
let margin = scene.nearest_boundaries(0)?.unwrap();
assert_eq!(margin.distance_nm().compare_integer_nm(2)?, core::cmp::Ordering::Equal);
# Ok::<(), cosmos_api::Error>(())
```

`incident(i)` 给出对象 i 的全部关联行号，按 `is_neighbor()` 可筛选邻居。`pair(k)` 读两侧原号、标识、九格、距离次序和全部冲突，通过 `rule(j)` 查回原规则及方向。全批规则先列，指定规则后列，组内按原号。统一净距下限也适用于相互覆盖的两件材料，应用可改用指定规则。净距下限为零时相切合格。禁止任何接触用 `Disjoint`，允许接触但禁止共同开面用 `NoCommonInterior`。有向的 `Covers(nm)` 允许空右件，`ContainsInInterior` 要求右件非空且不贴边。

`nearest(k)` 取一组材料最近点。正包覆余量另可用 `nearest_boundaries(k)` 读取真边界间距，孔壁与岛边都参与。没有对应量测时返回 `None`。见证独立持有，接触时两点相同。并列任选一组。要读完整接触曲段或分维交，保留原始对象并按行内原号取普通交。业务标识不会自动恢复造面前已经丢弃的历史。可取消入口为 `query_scene_with_cancel`。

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

## 行程净距与可行位置

行程描述一个点沿指定路径移动。先确定要比较的对象和允许的时刻，再选用对应的查询。最小距离和净距下限是两种不同的问题。目标阈值各不相同时，最近的目标未必是违反下限最严重的目标。

| 要回答的问题 | 入口与结果 |
|---|---|
| 沿途何处低于、等于或高于阈值 | [直段](#沿直段的净距分段)、[普通圆弧](#沿解析圆弧的净距分段)和[整圆一周](#从给定起点沿整圆走一周)的分段与事件 |
| 沿多片段连续路径比较一个目标，怎样识别同一次经过 | [多片段路径的净距与接头](#多片段路径的净距与接头)同时保留相邻两片的局部坐标 |
| 整条等宽走线与哪些材料达到或低于净距下限 | [圆焊盘](#等宽走线与圆焊盘的全程净距)或[混合线弧目标](#等宽走线与其他线弧的全程净距)的命中表给出类别和首个见证片号 |
| 两批独立图元之间哪些原号对达到或低于共同下限 | [两批材料的全部命中对](#两批独立线弧与焊盘的全部命中对)逐对返回原号和净距类别 |
| 哪些原号直接接触，交集是孤立点、曲段还是含有面积 | [普通交最高维](#哪些材料相交普通交的最高维是多少)给出全部不同原号对及维度 |
| 一批材料分成几组，哪些接触能把每组连起来 | [闭材料连通分量与接触见证](#闭材料连通分量与接触见证)给出最小原号和生成森林 |
| 两件材料仅在一点相切时，并集内部是否连通 | [材料并集的内部连通分量](#材料并集的内部连通分量)按公共曲段或面积交分组，可经其他图元间接连接 |
| 指定位置上的圆盘离哪些材料最近，哪些达到或低于下限 | 分别查询[全部最近材料来源](#找到材料净距最小的全部目标)与[逐目标的净距命中](#在同一位置检查不同线宽和下限) |
| 哪些目标沿复合路径曾达到或低于各自净距阈值 | [整条路径的命中查询](#一次找出整条路径命中的目标)按原目标号给出关系和最早原片 |
| 复合路径上何时同时满足所有目标的净距下限 | 用[最小裕量分段](#复合路径上的共同净距下限)配合 `feasible(AtLeast)` 或逐目标 `feasible_by_target` |
| 满足净距条件时，哪几个位置离指定点最近 | 在[可行域上求最近位置](#在满足净距条件的路径上找最近位置)，区分达值与只能逼近的极限 |
| 多个目标和各自的阈值共同允许哪些位置 | 用[混合目标](#点线弧与整圆的混合净距目标)建图，调用 [`feasible`](#同一行进位置上的净距约束) 或 [`feasible_by_group`](#按目标组求解净距关系) |
| 给定时刻在哪个区间，哪些目标恰好达到阈值 | 从[原图定位](#在一个精确位置查看全部目标)，或[只在可行及最优分量中定位](#判断时刻是否属于可行域或最优解)，再读 `states()` |
| 给定位置离哪些目标最近，最近点在哪里 | 用 [`nearest_among`](#找到距离最近的全部目标) 取全部来源，用 [`nearest_on`](#查询一个位置的全部最近足点) 取单个支撑的全部足点 |
| 整个行程中哪些位置或目标达到最小距离 | [直段位置](#整条直段的全部最近位置)、[直段来源](#整条直段的全部最近目标)、[圆行程位置](#解析圆弧和整圆一周的全部最近位置)、[圆行程来源](#圆行程的全部最近目标) |
| 只考虑部分行程时，哪些可行位置离参考点最近 | 先用 [`within`](#限定可行行程与读取最早最晚位置) 限定时段，再从[直段](#直段可行域内离给定点最近的位置)或[圆行程](#圆行程可行域内离给定点最近的时刻)的可行域调用 `nearest_to` |
| 需要一个可表示的参数，或者设备只能走固定步号 | [限分母有理样点](#从一个精确分量取有理样点)允许分母变化。固定等分数的直段用 [`step_ranges` 和步号最优查询](#直段上离给定点最近的可行步号) |

完整示例见[圆角走线上的两个净距下限](#圆角走线上的两个净距下限)、[直段上的连续解与可执行步号](#直段上的连续解与可执行步号)和[圆心参考点与开窗口](#圆心参考点与开窗口)。

## 沿直段的净距分段

`segment_clearance_profile([a, b], target, threshold_nm)` 返回沿有向直段行进时，到单个闭线段或解析圆弧的距离与阈值的比较。这里比较的是点到目标支撑的欧氏距离，未扣除线宽。目标使用一个 `DirectedFragment`，起终点相异。弧向决定从起点到终点经过的圆弧。阈值是非负的 `u32` 整纳米数。

位置由 P(t)=(1−t)a+tb 表示。结果自持，保留 `source()`、`target()` 和 `threshold_nm()`。即使 a=b，参数仍从 0 到 1。按升序读取 `knots()`，每个切点的 `at()` 表示该点的比较，`after()` 表示到下一个切点的整个开区间的比较，末点返回 `None`。孤立接触与整段等号均保留。需要取消时使用 `segment_clearance_profile_with_cancel`。

例如从 (0,1) 走到 (4,1)，目标是以原点为圆心、从 (1,−1) 逆时针到 (1,1) 的短弧，阈值为 1 nm。

| 参数 t | 该点的距离 | 到下一切点的开区间 |
|---|---|---|
| 0 | 等于 1 nm | 小于 1 nm |
| √(2+2√2)/4 | 等于 1 nm | 大于 1 nm |
| 1 | 大于 1 nm | 无 |

~~~rust
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{ArcDirection, DirectedFragment, Point, RawPoint32, Result, segment_clearance_profile};

fn main() -> Result<()> {
    let a = Point::try_from_i32(RawPoint32::new(0, 1))?;
    let b = Point::try_from_i32(RawPoint32::new(4, 1))?;
    let arc = DirectedFragment::Arc {
        start: [1, -1], end: [1, 1], center: [0, 0], direction: ArcDirection::Counterclockwise,
    };
    let result = segment_clearance_profile([a, b], arc, 1)?;
    let cuts = result.knots();
    assert_eq!(cuts.len(), 3);
    assert_eq!((cuts[0].at(), cuts[0].after()), (Equal, Some(Less)));
    assert_eq!(cuts[1].parameter().compare_ratio(1, 2)?, Greater);
    assert_eq!(cuts[1].after(), Some(Greater));
    Ok(())
}
~~~

`parameter()` 可单独保存。用 `compare` 比较两个参数值，用 `compare_ratio(n, d)` 比较参数和非负有理数 n/d，两项均为 `u32`，d 必须为正。跨路径参数相等只表示行程比例相同。`parts()` 以整数系数给出精确根式，等值参数可以有不同编码。此查询不枚举最近足点，也不解释目标所属的网络、线宽和工艺规则。

### 多个目标的净距与来源

`segment_clearance_map([a, b], &targets)` 沿同一段路径合并全部目标的变化。每个 `ClearanceTarget` 用 `fragment` 和 `threshold_nm` 指定闭目标及自身的阈值。切片中从零开始的位置是来源编号，重复的目标分别计数。结果保留路径和来源编号，调用方按本次输入顺序解释编号。取消版本为 `segment_clearance_map_with_cancel`。

用 `iter()` 按参数升序读组，或用 `get(i)` 取第 i 组。每组的 `at()` 和 `after()` 分别给出点和右侧开区间的全部目标计数，末点没有后继。可用 `less()`、`equal()`、`greater()` 分别读取三类数量。`changes()` 在首末组列出每个目标，在内部只列出自身比较改变的目标。恢复逐位置状态时，未列出的目标沿用前一开区间的比较。结果按值保存每个精确参数，不借用输入。空批仍有两个端点，三类计数都为零，最小裕量为 `None`。

例如路径沿 x 轴从 0 到 4，两条重合于该轴的闭目标分别覆盖 [0,3] 和 [1,4]，阈值都为 0。

| 参数 | 本组列出的来源 | 该点等于阈值的目标数 | 右侧开区间等于阈值的目标数 |
|---|---|---|---|
| 0 | 0、1 | 1 | 1 |
| 1/4 | 1 | 2 | 2 |
| 3/4 | 0 | 2 | 1 |
| 1 | 0、1 | 1 | 无 |

`minimum_margin()` 比较所有「距离减各自阈值」的最小值与零。有一个目标严格小于阈值时，另一个恰好等于阈值的目标仍计入 `equal()`，最小裕量为 `Some(Ordering::Less)`。批次非空、阈值相同且片段并集等于所查对象的完整支撑时，最小裕量的符号给出到该对象的距离相对公共阈值的三态比较。部分片段已严格小于时可判整体严格小于，但部分片段恰等不能排除其余片更近。此查询不返回距离数值。仅传轮廓时求的是到轮廓的距离，不能据此判断材料内部点到材料的距离。

### 同一行进位置上的净距约束

`map.feasible(&rules)` 将每个目标的距离下限用在同一个 t 上，交付所有满足条件的位置。按原切片顺序给出规则，每个目标恰好一项。`ClearanceRule::AtLeast` 允许恰好达到阈值，`ClearanceRule::StrictlyGreater` 要求严格大于阈值。没有目标时全部位置可行。有约束但无解时 `is_empty()` 为真。规则数量不符会返回输入错误。

结果借用原分段，按行进方向给出互不相接的极大区间。用 `get(i)` 或 `iter()` 读取。每个区间自持 `lower()`、`upper()` 两个精确参数，`includes_lower()` 和 `includes_upper()` 指明是否含端点。孤立点的两个端点相同且都包含。非空解的第一个左端是 t 的下确界，只有左闭时才存在最小 t。

`interval.steps(q)` 对这个区间求 0≤k≤q 且 k/q 落在区间内的全部整数 k，返回闭整数范围或 `None`。正整数 q 指定等分数，每一步的实际位移由源段决定。相邻连续分量的格点编号范围可能相邻。可取消版本为 `feasible_with_cancel` 和 `steps_with_cancel`。

若需要整条直段或限定窗口的完整结果，用 `solution.step_ranges(q)` 或 `window.step_ranges(q)`，带取消的入口为 `step_ranges_with_cancel(q, cancel)`。返回自持的 `FeasibleSteps`。用 `get(i)`、`iter()` 读最大连续步号段，用 `len()` 读段数，`step_count()` 读可行编号总数。`first_step()`、`last_step()` 取首尾可行编号，空解返回 `None`。`contains(k)` 判断 k 是否可行。`divisions()` 保留原行程的等分数 q。

例如只排除直段中点。三等分时没有步号落在中点，结果为 `0..=3`。四等分时正好排除编号 2，结果为 `0..=1` 和 `3..=4`。两次都有 4 个可行编号。

例如从 (1,1) 走到 (4,1)，到右侧短弧的距离必须严格大于 1 nm，到上方直段的距离允许等于 1 nm。令 α=√(2+2√2)，全部可行横坐标为 (α,4]。在连续参数域上没有第一个可行点。把路径等分成三步后，编号 2 和 3 分别对应横坐标 3 和 4 nm。

~~~rust
use cosmos_api::{
    ArcDirection, ClearanceRule, ClearanceTarget, DirectedFragment,
    Point, RawPoint32, Result, segment_clearance_map,
};

fn main() -> Result<()> {
    let a = Point::try_from_i32(RawPoint32::new(1, 1))?;
    let b = Point::try_from_i32(RawPoint32::new(4, 1))?;
    let arc = DirectedFragment::Arc {
        start: [1, -1], end: [1, 1], center: [0, 0], direction: ArcDirection::Counterclockwise,
    };
    let edge = DirectedFragment::Segment { start: [0, 2], end: [4, 2] };
    let targets = [
        ClearanceTarget { fragment: arc, threshold_nm: 1 },
        ClearanceTarget { fragment: edge, threshold_nm: 1 },
    ];
    let map = segment_clearance_map([a, b], &targets)?;
    let solution = map.feasible(&[ClearanceRule::StrictlyGreater, ClearanceRule::AtLeast])?;
    assert_eq!(solution.len(), 1);
    let interval = solution.get(0).unwrap();
    assert!(!interval.includes_lower());
    assert_eq!(interval.steps(3)?, Some(2..=3));
    Ok(())
}
~~~

## 沿解析圆弧的净距分段

`arc_clearance_profile(source, target, threshold_nm)` 按源弧行进方向返回到一个闭直段或解析圆弧的三态净距分段。两个输入均为 `DirectedFragment`，源必须为 `Arc`。输入的端点与圆心各轴在 ±1 m 内，起终点相异，弧两端到圆心等距。整周行程使用 [circle_obstacle_map](#从给定起点沿整圆走一周)，整圆目标使用 [ClearanceSupport::Circle](#点线弧与整圆的混合净距目标)。弧的内部位置允许超出输入窗口。阈值为非负整纳米。可取消入口为 `arc_clearance_profile_with_cancel`。

`knots()` 从原起点排到原终点。每个 `at()` 和 `after()` 分别比较该点及到下一切点的开区间上的距离与阈值。末点没有后继。原两端始终保留，内部只保留比较发生变化的点。例如单位上半圆到从 (−2,2) 到 (2,2) 的线段，阈值为 1 时，最高点等号且两侧都大于阈值，结果共三个切点。

`parameter().chart_index()` 是从零开始的图号。自源起点沿弧向每 90° 一图，最后一图可以较短。图内 t 是从该图起点转过的正角的一半的正切，范围为 [0,1]。人工接缝归入前图 t=1。若 U 是图起点相对圆心 O 的向量，W 是 U 沿弧向转 90° 得到的向量，位置为 O+((1−t²)U+2tW)/(1+t²)。

用 `compare_ratio(n,d)` 比较图内 t 和非负比值，用 `compare(other)` 按图号和图内 t 比较，只有同一有向源弧上的次序才有行程意义。两者均返回 `Result<Ordering>`。图内参数不等于弧长比例。`parts()` 的整数给出 (a+h√r)t²+2bt+c+h√r=0。二次式分支 −1 和 1 按实根大小选取，一次式为 0。结果自持，读取系数不分配。

### 弧源的多目标净距与连续解

`arc_clearance_map(source, &targets)` 返回 `ArcClearanceMap`。沿用[多目标输入与来源计数](#多个目标的净距与来源)和[逐目标下限规则](#同一行进位置上的净距约束)。目标为按原位置编号的 `ClearanceTarget`。同位事件按实值合组，每个原目标分别计数。空目标仍校验源弧，返回行程首尾两个空组。`arc_clearance_map_with_cancel` 支持取消。

`get(i)` 或 `iter()` 读出 `ArcClearanceEvent`。调用 `feasible(&rules)` 或 `feasible_with_cancel` 得到 `ArcFeasibleParameters`。跨图仍连续可行时只有一个区间。读出的 `ArcFeasibleInterval` 使用带图号的行程位置和端点开闭标志，可独立保存。圆弧上的区间可[按图内半角参数取有理样点](#从一个精确分量取有理样点)。直段的 `steps(q)` 不适用于弧源。

例如源弧为半径 5 的第一象限弧，圆心在原点，起点 (5,0)，终点 (0,5)。到从 (−8,6) 到 (8,−6) 的直段距离至多 5，仅 (3,4) 达到 5。另一目标从 (−5,0) 到 (5,5)，恰好在 (3,4) 与弧相交。阈值依次为 5、0，两条规则均允许等号时，只有图 0 的 t=1/2 可行。任意一条规则改成严格大于，可行集就为空。

## 从给定起点沿整圆走一周

`circle_obstacle_map(source, &targets)` 接收 `CircleTraversal { center, start, direction }` 和一组 `ClearanceObstacle`。圆心和起点为两个相异的 P0 点，方向决定顺时针或逆时针走一周。其余圆周位置可以越出输入窗口。取消版本为 `circle_obstacle_map_with_cancel`。

`CircleClearanceMap` 采用[弧源参数](#沿解析圆弧的净距分段)。四张图各覆盖 90°。从图 0 的 t=0 出发，到图 3 的 t=1 返回。内部的三个分图接缝按前图 t=1 表示，三态没有变化时省去。每个目标在出发和返回点的比较相同，两个时刻在行程上分别列出。刚出发和即将返回的开区间可以有不同的比较。

`feasible` 与 `feasible_by_group` 返回 `CircleFeasibleParameters`，连续分量沿行程解释。以起点为零阈值点目标，条件为 `Equal` 时，解为出发与返回两个独立的孤立点。若只在起点附近满足条件，行程开头和末尾分别有一段解。若全程满足，只有一个闭区间。此接口不将行程首尾粘合成循环参数域。

## 多片段路径的净距与接头

`route_clearance_profile(&pieces, domain, obstacle)` 沿原片顺序比较一个闭目标与自身阈值，返回借用原路径的 `RouteClearanceProfile`。取消版本为 `route_clearance_profile_with_cancel`。每片用 `RoutePiece::Line([a,b])`、`Arc(fragment)` 或 `Circle(traversal)` 表示。相邻端必须精确重合。直段可以停驻，圆弧必须指定方向，整周独立成片。路径不能为空。

| 参数域 | 同位的起点和终点 | 最后一个切点的 `after()` |
|---|---|---|
| `RouteDomain::Travel` | 分两次经过 | `None` |
| `RouteDomain::Loop` | 合成一次经过，首尾不相接时报错 | 回到第一点的开区间状态 |

用 `iter()` 顺序读取，或用 `get(i)` 读取第 i 个切点。`at()` 表示该点的距离相对阈值的比较。`after()` 只描述到下一个切点的开区间。原接头在状态不变时也会保留。自交、重复片和停驻按行进次序区分。

`position()` 给出零基原片号 `piece` 和局部参数 `parameter`。在接头处，它指向出发片零参数，`incoming()` 同时给出到达片的真实尾参数。直段用比例，圆弧和整周用[图号与半角正切](#沿解析圆弧的净距分段)。例如逆时针从 (5,0) 走到 (3,4)，圆心为原点，接着沿直段离开。接头的两份来源分别为圆弧图 0 的 1/2 和直段的 0。

### 回查原片上的经过

把 `RoutePosition { piece, parameter }` 传给 `profile.locate(position)`。直段使用 `RouteParameter::Line(t)`，普通圆弧和整周使用 `RouteParameter::Circular(t)`。原片号、参数种类和实际行程域必须匹配。参数取自另一个查询时，只取它的数值，在本路径上重新解释。

返回的 `RouteLocation` 保留传入的位置。`group_index()` 给出事件号或开区间左侧的事件号，`is_event()` 区分这两种情形。`relation()` 给出查询位置的比较，`knot()` 取对应切点，`point()` 可继续用于[精确坐标和足点查询](#在一个精确位置查看全部目标)。同一接头从任一侧查询都命中同一事件。闭环从末片尾端查询会回到第 0 组。

### 复合路径的可行分量

`profile.feasible(condition)` 使用一个 `ClearanceCondition`，比较该目标的距离与阈值。结果 `RouteFeasible` 按行进顺序给出全部极大连通分量。用 `get(i)`、`iter()` 读取，或用 `locate(position)` 查询具体经过。合法位置不满足条件返回 `Ok(None)`，空集同样检查输入。定位与求解都有 `_with_cancel` 版本。

`RouteInterval` 的 `start()` 和 `end()` 返回两端切点，`includes_start()` 和 `includes_end()` 给出开闭性。闭环分量含最后一个回到起点的开区间时 `wraps()` 为真，起点能否取到由实际条件决定。若首尾两段在起点连通，合成的分量排在第一位。独立行程即使回到原位也保持两个时刻。

例如沿整圆走一周，取起点作零阈值的点目标，按 `Loop` 求解。下表中每行都只有一个分量，两端都指向起点。

| 条件 | 实际解集 | 包含两端 | `wraps()` | `is_full_loop()` |
|---|---|---|---|---|
| `Equal` | 仅起点 | 是 | 否 | 否 |
| `StrictlyGreater` | 除起点之外的整个闭环 | 否 | 是 | 否 |
| `AtLeast` | 整个闭环 | 是 | 是 | 是 |

### 从复合路径的可行分量取一个有理位置

`solution.simplest_ratio(index, max_denominator)` 在 `solution.get(index)` 对应的分量内寻找约分后分母最小的有理参数，返回已定位的 `RouteLocation`。单目标和多目标的可行域都支持此方法。取消版为 `simplest_ratio_with_cancel`。分量号从零开始，分母上限用正 `u32`。无效编号或零上限返回输入错误。

比较的是直段的局部插值参数或圆图的半角正切参数。分母相同时，按从原路径起点出发的顺序取最早位置。接头使用出发片的零参数。跨切口的分量若含周期起点，优先取起点。独立行程的终点使用末片的真实尾参数。参数分母不表示弧长份数、设备步号或制造网格。

例如短弧从 (5, 0) 绕原点逆时针到 (3, 4)，图内参数从 0 到 1/2。若两个端点都被排除，分母上限为 2 时返回 `Ok(None)`，上限为 3 时取得 1/3，实际点为 (4, 3)。若该分量连续经过弧尾进入下一片，接头的出发参数 0/1 已经可取。

`Ok(None)` 表示这个分量内没有满足上限的有理参数。孤立无理位置仍是精确可行解。已返回的样点可直接调用 `position()`、`point()` 和 `relation()`，多目标分段还可调用 `states()`。

### 在满足净距条件的路径上找最近位置

对单目标或多目标的 `RouteFeasible` 调用 `safe.nearest_to(q)?`，参考点 `q` 使用整纳米坐标。返回的 `RouteFeasibleNearest` 借用可行集。

| 结果 | 含义 |
|---|---|
| `None` | 没有可行时刻 |
| `Some(r)` 且 `!r.attained()` | 可以逼近下确界，但没有可行时刻达到它 |
| `Some(r)` 且 `r.attained()` | `r.iter()` 给出所有达到最小距离的极大连通分量 |

`r.infimum_pair().compare_distance_nm(s)?` 比较下确界和整纳米距离 s。`r.infimum_visit()` 给出表示这个距离的位置。检查 `r.pair_attained()` 可以判断该时刻是否可行。例如以圆心为参考、排除整周的起点和返回点时，弧内处处等距，表示距离的端点本身却不可选。

每个 `RouteOptimalInterval` 的 `start()`、`end()` 都是原片上的 `RouteVisit`。选择位置前用 `includes_start()` 和 `includes_end()` 区分开闭界。`is_singleton()`、`wraps()`、`is_full_loop()` 分别识别单点、绕回和整环。`r.locate(position)?` 只返回真正达值的可行位置，多目标时可继续调用 `states()`。求解和定位都提供 `_with_cancel` 版本。

需要一个可取的最优位置时，调用 `r.simplest_ratio(index, max_denominator)?`。它按[可行分量的分母与原序规则](#从复合路径的可行分量取一个有理位置)选择，但范围仅限该最优分量。比如圆心为原点，从 (5,0) 到 (3,4) 的逆时针短弧两端都被排除，参考点为圆心。上限 3 可选到参数 1/3，对应 (4,3)。若最优解是单独的无理参数，返回 `None`。未达到下确界时没有有效分量号。取消版为 `simplest_ratio_with_cancel`。

### 复合路径上离指定点最近的全部经过

`route_nearest_to(&pieces, domain, reference)` 以同一整纳米坐标系的 `Point` 为参考，比较原路径的全部位置。它不施加额外净距条件。需要取消时调用 `route_nearest_to_with_cancel`。

`RouteNearest` 借用原片，按 `get(i)` 或 `iter()` 读取所有最近时刻组成的极大闭分量。每个 `RouteNearestInterval` 的 `start()` 和 `end()` 都能取到。用 `is_singleton()` 判断孤立时刻，用 `wraps()` 和 `is_full_loop()` 识别闭环跨缝分量和整环。若起点是唯一足点，独立走完一周的结果有两个单点，周期域只有一个。

两端各是一份 `RouteVisit`。用 `position()` 和 `incoming()` 读取原片身份，`point()` 给出精确位置，`feet().compare_distance_nm(s)` 比较全局最短距离和整纳米值 s。比如先从 (−5,5) 走到 (5,5)，再走到 (15,10)，最后绕 (15,0) 逆时针走到 (15,−10)。到原点的最短距离是 5 nm，直段上的 (0,5) 和弧上的 (5,0) 都会保留。

### 一次找出整条路径命中的目标

`route_clearance_hits(&pieces, domain, &targets)` 检查路径是否曾进入每个目标的净距范围。每个 `ClearanceObstacle` 自带闭支撑和整纳米阈值。取消版为 `route_clearance_hits_with_cancel`。两批输入各至多 `u32::MAX` 项。空目标会返回空表，仍校验路径。

按 `iter()` 或 `get(i)` 读取命中，`target_index` 是从零开始的原目标号。同一目标输入多次会分别保留。结果按原目标号递增，每项有以下两种可能。

| `relation` | `piece_index` |
|---|---|
| `Ordering::Less` | 第一片曾严格低于阈值的原片号 |
| `Ordering::Equal` | 全程没有低于阈值，第一片恰好接触阈值的原片号 |

例如第一片的终点刚好达到阈值，第二片继续靠近，返回 `Less` 和片号 1。只有接头发生接触时，两片都含该点，取较小片号。片号不能确定全程最小距离出现的位置。需要完整经过时，用 `targets[hit.target_index as usize]` 取出目标，再调用 `route_clearance_profile`。

`candidate_pairs()` 给出外扩闭盒相交的片与目标对数，允许含精确判定后排除的对。设两批总长为 L、候选对数为 B、局部切点总数为 J，时间为 O((L+B) log(L+1)+J)，受控暂存为 O(L)，另加一份按需复用的数值字区。全部盒重叠时，B 可达两批长度之积。

### 等宽走线与圆焊盘的全程净距

`route_pad_clearance_hits(&pieces, domain, width_nm, &pads)?` 沿完整路径检查圆端走线。直段、解析弧、整周和停驻可以混用。每个 `RoutePadTarget` 由圆心、直径和自己的下限组成。线宽与直径均为 `u32`，下限为 `u64`，单位为纳米。奇数直径保留半纳米半径。整周沿圆周加宽，中心可以有孔。

例如宽 2 nm 的直线向原点靠近。对直径 2 nm、圆心在原点的焊盘，第一片到达 x=4 nm 时净距恰为 2 nm，第二片继续靠近。另一焊盘在接头处刚好与走线外缘相切。

~~~rust
use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    Point, RawPoint32, Result, RouteDomain::Travel, RoutePadTarget, RoutePiece::Line,
    route_pad_clearance_hits,
};

fn main() -> Result<()> {
    let p = |x, y| Point::try_from_i32(RawPoint32::new(x, y));
    let pieces = [Line([p(6, 0)?, p(4, 0)?]), Line([p(4, 0)?, p(0, 0)?])];
    let pads = [
        RoutePadTarget { center: p(0, 0)?, diameter_nm: 2, threshold_nm: 2 },
        RoutePadTarget { center: p(4, 2)?, diameter_nm: 2, threshold_nm: 0 },
    ];
    let hits = route_pad_clearance_hits(&pieces, Travel, 2, &pads)?;
    assert!(hits.iter().map(|h| (h.target_index, h.piece_index, h.relation))
        .eq([(0, 1, Less), (1, 0, Equal)]));
    Ok(())
}
~~~

`RoutePadClearanceHits` 借用原路径与焊盘切片。用 `width_nm()` 读取线宽，`targets()` 按原号索引。每个命中保留全程比较类别与首个出现该类别的原片号。零下限时相切和重叠都为 `Equal`。零宽或零直径无命中，仍校验路径接续与闭合。空表可以正常读取。可取消版本为 `route_pad_clearance_hits_with_cancel`。

`candidate_pairs()` 统计进入精确判定的闭盒对数。建盒向外取整，精确比较使用原始半径。两批总长 L、候选数 B 的时间为 O((L+B) log(L+1))，额外暂存为 O(L) 和按需借用的数值区。

### 等宽走线与其他线弧的全程净距

用 `route_round_clearance_hits(&pieces, domain, width_nm, &targets)?` 可以同时筛查圆盘、圆端直段、圆端弧和加宽的整圆周。目标采用与[单位置检查](#在同一位置检查不同线宽和下限)相同的 `RoundClearanceTarget`，包含原闭支撑、直径和净距下限。每个目标独立判定，原号从零开始。

例如半径 5 nm 的右半圆弧与右侧半径 3 nm 的整圆，圆心相距 12 nm，最近的两点在两圆心的连线上。中心支撑间距为 4 nm。源线宽 3 nm，三个目标线宽依次为 2、3、4 nm，材料净距依次为 1.5、1、0.5 nm。

~~~rust
use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ArcDirection::Counterclockwise, ClearanceSupport, DirectedFragment, Point, RawPoint32, Result,
    RoundClearanceTarget, RouteDomain::Travel, RoutePiece::Arc, route_round_clearance_hits,
};

fn main() -> Result<()> {
    let pieces = [Arc(DirectedFragment::Arc {
        start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise,
    })];
    let support = ClearanceSupport::Circle {
        center: Point::try_from_i32(RawPoint32::new(12, 0))?,
        through: Point::try_from_i32(RawPoint32::new(15, 0))?,
    };
    let targets = [2, 3, 4].map(|diameter_nm| RoundClearanceTarget {
        support, diameter_nm, threshold_nm: 1,
    });
    let hits = route_round_clearance_hits(&pieces, Travel, 3, &targets)?;
    assert!(hits.iter().map(|h| (h.target_index, h.relation)).eq([(1, Equal), (2, Less)]));
    Ok(())
}
~~~

`RouteRoundClearanceHits` 绑定线宽、路径和原目标切片。只要有片低于下限就返回首个这样的片号，否则命中给出首个等号所在片。该片号只见证比较类别。接触与覆盖均为零净距。零宽或零直径不产生命中，仍检查路径和原目标支撑。可取消版本为 `route_round_clearance_hits_with_cancel`。对于总长 L 的两批输入，只有通过闭盒筛查的 B 对进入几何判定，时间 O((L+B) log(L+1))，另有线性暂存和按需复用的数值区。

### 两批独立线弧与焊盘的全部命中对

要逐项定位两组材料间的间距问题，可用 `round_support_clearances(&left, &right, threshold_nm)?`。每项 `RoundSupport` 用点、直段、圆弧或整圆周作中心支撑，沿支撑扫过给定直径的闭圆盘。各项独立，无需首尾接续。直径和共同下限用整纳米表示，奇数直径保留半纳米半径。

下例中，两条相距 8 nm 的平行线段宽度分别为 3、5 nm。直径 3 nm 的焊盘位于中间，距两条材料的净距分别为 1、0 nm。下限为 1 nm 时，同一焊盘会出现在两条记录中。

~~~rust
use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ClearanceSupport, DirectedFragment, Point, RawPoint32, Result, RoundSupport, round_support_clearances,
};

fn main() -> Result<()> {
    let traces = [(0, 3), (8, 5)].map(|(y, diameter_nm)| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [-5, y], end: [5, y] }),
        diameter_nm,
    });
    let pads = [RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(0, 4))?),
        diameter_nm: 3,
    }];
    let hits = round_support_clearances(&traces, &pads, 1)?;
    let mut rows: Vec<_> = hits.iter().map(|h| (h.left_index, h.right_index, h.relation)).collect();
    rows.sort_unstable();
    assert_eq!(rows, [(0, 0, Equal), (1, 0, Less)]);
    Ok(())
}
~~~

每行的 `left_index` 和 `right_index` 分别是左右切片的零基原号。结果自持，行顺序不作保证。只需查严格违规时筛选 `Less`。下限为零时，相切和交叠均为 `Equal`。重复图元逐次保留。同一切片传入两侧时包括自配对和异号的两个方向，`cost()` 对重叠输入只计一次借用。

零直径表示空材料。任一侧无材料时返回空表，仍按先左后右校验所有支撑，错误下标按两批拼接计算。每批长度至多 `u32::MAX`。取消版为 `round_support_clearances_with_cancel`，失败无部分结果。

两批总长 N、`candidate_pairs()` 给出的闭盒候选数 B、实际命中数 K 对应 O((N+B) log(N+1)) 时间及 O(N+K) 暂存与结果，另有按需复用的数值区。全部材料重合时，B 与 K 均可达到两批数量之积。

### 哪些材料相交，普通交的最高维是多少

`round_support_contacts(&items)?` 列出同批加宽图元的直接接触。它能区分三种零净距情形。下表中的“交”指两个闭材料的普通交。

| `dimension` | 几何含义 |
|---|---|
| `Point` | 交集由一个或多个孤立点组成 |
| `Curve` | 交集含非零直段或圆弧，没有面积，也可能另有孤立点 |
| `Area` | 交集含二维开集，包括一件材料被另一件完全覆盖的情形 |

例如三条宽 3 nm 的线段分别与基准线段比较。第一条仅端部相切，第二条沿侧边接触，第三条与基准线段覆盖同一片面积。四条线段任意两条之间的接触都会列出，示例只读取含基准线段的行。

~~~rust
use cosmos_api::{
    ClearanceSupport, DirectedFragment, RegionIntersectionDimension::{Area, Curve, Point},
    Result, RoundSupport, round_support_contacts,
};

fn main() -> Result<()> {
    let trace = |a, b, y| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [a, y], end: [b, y] }),
        diameter_nm: 3,
    };
    let items = [trace(-5, 5, 0), trace(5, 10, 3), trace(-4, 4, 3), trace(-4, 4, 2)];
    let result = round_support_contacts(&items)?;
    let mut rows: Vec<_> = result.iter().filter(|h| h.indices[0] == 0)
        .map(|h| (h.indices[1], h.dimension)).collect();
    rows.sort_by_key(|row| row.0);
    assert_eq!(rows, [(1, Point), (2, Curve), (3, Area)]);
    Ok(())
}
~~~

`RoundSupportContacts` 自持。每个 `indices` 都是从小到大排列的两个不同零基原号，每对只列一次，行序不固定。空交省略。重复输入分别保留，零直径不参与。每个支撑均须有效，最多 `u32::MAX` 项。取消版为 `round_support_contacts_with_cancel`。发生错误时整批失败。

`candidate_pairs()` 是不同原号的无序闭盒对数 B，`cost()` 为受控费用。N 个输入、K 个实际接触对需要 O((N+B) log(N+1)) 时间、O(N+K) 暂存与结果，另有按需数值区。稠密时 B 和 K 可达 N(N−1)/2。只需判断间接连通时可用[连通分量查询](#闭材料连通分量与接触见证)，只保留生成森林。

### 闭材料连通分量与接触见证

`round_support_components(&items)?` 按一批 `RoundSupport` 加宽后的闭材料分组。两件材料只在一点相切就能连通，也能通过其他材料间接连通。圆环孔中的焊盘若与环带分离，仍属于另一组。这个查询回答的是同一坐标系内的几何接触，电气导通还需结合层、网络和工艺规则判断。

例如下面的三个焊盘直径均为 3 nm，圆心相隔 3 nm。首尾焊盘由中间焊盘连接，三者的组代表都是原号 0。零直径项没有代表。

~~~rust
use cosmos_api::{ClearanceSupport, Point, RawPoint32, Result, RoundSupport, round_support_components};

fn main() -> Result<()> {
    let pad = |x, diameter_nm| -> Result<_> {
        let center = Point::try_from_i32(RawPoint32::new(x, 0))?;
        Ok(RoundSupport { support: ClearanceSupport::Point(center), diameter_nm })
    };
    let items = [pad(0, 3)?, pad(3, 0)?, pad(6, 3)?, pad(3, 3)?];
    let result = round_support_components(&items)?;
    assert_eq!(result.component_count(), 1);
    assert_eq!(result.representative(2), Some(0));
    assert_eq!(result.representative(1), None);
    let mut contacts: Vec<_> = result.witnesses().collect();
    contacts.sort_unstable();
    assert_eq!(contacts, [[0, 3], [2, 3]]);
    Ok(())
}
~~~

- `source_count()` 是原切片长度，至多 `u32::MAX`。`material_count()` 只计正直径出现。重复图元各有原号，孤立材料单独成组。空批或全零批次有零组。
- `representative(i)` 给出同组中的最小零基原号，零直径或越界返回 `None`。这个代表只在本次输入的编号下有效。
- `witnesses()` 每组给出一棵生成树，M 件非空材料分成 C 组共需 M−C 条边。每条边是两个直接接触的原号，小号在前。树的选择和边序不作保证。需要全部直接接触对时用[普通交最高维查询](#哪些材料相交普通交的最高维是多少)。
- 结果自持，`cost()` 可读受控费用。取消版本为 `round_support_components_with_cancel`。所有支撑均须有效，错误或取消不交付部分分组。

若按原序相邻的端盘已经连成一组，直接用这些真实接触作证。否则按闭盒筛查可能连通不同组的图元。对 N 个出现和实际展开的 B 个有序闭盒对，时间为 O((N+B) log(N+1))，暂存与结果为 O(N)，另有按需数值区。最坏情况下 B 可达 M²。

### 材料并集的内部连通分量

如果希望把仅靠孤立点接触的两件材料分开，用 `round_support_interior_components(&items)?`。它先取所有闭材料的并集，再看这个并集的内部。两件材料有面积交，或沿非零直段或圆弧共同接触，都能直接连接。即使只有孤立点接触，也可能经第三件材料间接连通。

例如两个圆端直段沿侧边接触，第三个圆盘只在一点与其中一条直段外切。按闭集看只有一组，按并集内部看有两组。

~~~rust
use cosmos_api::{
    ClearanceSupport, DirectedFragment, Point, RawPoint32, Result, RoundSupport,
    RoundSupportConnectivity::{Closed, UnionInterior},
    round_support_components, round_support_interior_components,
};

fn main() -> Result<()> {
    let stripe = |y| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [0, y], end: [8, y] }),
        diameter_nm: 3,
    };
    let pad = RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(11, 3))?),
        diameter_nm: 3,
    };
    let items = [stripe(0), stripe(3), pad];
    let closed = round_support_components(&items)?;
    let open = round_support_interior_components(&items)?;
    assert_eq!((closed.connectivity(), closed.component_count()), (Closed, 1));
    assert_eq!((open.connectivity(), open.component_count()), (UnionInterior, 2));
    assert_eq!(open.representative(1), Some(0));
    assert_eq!(open.representative(2), Some(2));
    assert!(open.witnesses().eq([[0, 1]]));
    Ok(())
}
~~~

两种入口都返回 `RoundSupportComponents`。用 `connectivity()` 查看本次查询的连通定义。内部查询的 `witnesses()` 只包含普通交最高维为 `Curve` 或 `Area` 的边。`component_count()` 只计材料内部，孔和无界外部不参与。原号、空输入与资源约定同[闭材料连通分量](#闭材料连通分量与接触见证)。取消版为 `round_support_interior_components_with_cancel`。

### 复合路径上的共同净距下限

`route_margin_profile(&pieces, domain, &targets)` 把各目标的距离减去各自的阈值，再比较其中最小的裕量与零。返回 `RouteMarginProfile`，同时借用原片和目标切片。取消版为 `route_margin_profile_with_cancel`。两批长度各为 1 至 `u32::MAX`。空组没有最小裕量，返回 `ContractMismatch`。

- `profile.feasible(ClearanceCondition::AtLeast)` 给出所有目标同时满足下限的时段，允许恰好接触阈值。要求全程严格大于各自阈值时用 `StrictlyGreater`。
- `StrictlyLess` 给出存在违规目标的时段。`Equal` 给出没有违规且至少一项恰等的时刻或时段。其余规则见[组内条件](#按目标组求解净距关系)。
- `locate(position)`、`get(i)` 和 `iter()` 沿用原片、接头和周期约定。`targets()` 返回原目标切片。

各目标是否允许接触阈值可以分别指定。`profile.feasible_by_target(&rules)` 按原目标号接受一一对应的 `ClearanceRule::AtLeast` 或 `ClearanceRule::StrictlyGreater`，规则数量不符返回 `ContractMismatch`。结果借用这份切片，用 `rules()` 读回。取消版为 `feasible_by_target_with_cancel`。同一目标重复出现时每项都要满足。

混合使用两种规则时，最小裕量为零的位置可能可行，也可能被排除。用解集的 `locate(position)` 判断可行性，用原图的 `locate(position)?.states()?` 查看每项的真实比较。统一规则直接使用已签发的组图。混合规则会重新检查闭盒选出的片与目标对，保留全部切点和接头身份。可行位置仍能取有理样点、求最近位置。

例如沿 x 轴从 0 走到 10 nm，两个点目标在 2 和 9 nm，阈值分别为 3 和 4 nm。只有 x=5 nm 同时满足两个下限。再加入 x=5 nm、阈值 1 nm 的点目标，可行域即为空。原来的接触点仍是分段中的一个切点，此处最小裕量已经严格小于零。

同一片上的内部切点按实值合组，参数表达式取自该组中最小的原目标号。这个原号不代表最近来源。阈值相同时可借此比较到一组支撑并集的距离，只传轮廓时仅比较到轮廓的距离。设两批总长为 L、闭盒交对数为 B、实际内部切点出现数为 J，时间 O((L+B) log(L+1)+J log(J+1))，受控暂存 O(L+J)，另加一份按需数值字区。

### 在复合路径的一个位置区分所有目标

`profile.locate(position)?.states()?` 按原目标号给出每个目标的比较和最近足点。这里的 `profile` 由 `route_margin_profile` 建立。也可以对可行域中查到的 `RouteLocation` 调用 `states()`。可取消版本为 `states_with_cancel`。

用 `counts()` 读取低于、等于和高于各自阈值的数量。`get(i)` 返回第 i 个原目标的 `(Ordering, ClearanceFeet)`，`iter()` 另带原目标号。`location()` 保留来参，`targets()` 返回原目标切片。每个足点集可按值保存，保留双端并列、圆心处的整条弧或整圆。开区间内即使比较不变，投影或径向足点仍可移动，查询使用传入的实际位置。

在上面的三目标例子中，x=5 nm 处的最小裕量小于零，三个来源依次为 `Equal`、`Equal` 和 `Less`。只读最小裕量无法看出前两项都恰好达到下限。一次展开对 M 个目标执行 O(M) 次精确查询，结果每目标占 1 字节，另有共享控制和本次查询的方向、距离暂存。

### 圆角走线上的两个净距下限

下例沿直段进入半径 50 µm 的四分之一圆弧，再沿竖直段向下走。目标 A 在圆心，要求距离至少 50 µm。目标 B 在竖直段上，要求距离至少 20 µm。这里检查中心轨迹到两个点的距离，代码中的坐标和阈值均用纳米。

| 路段 | 到目标 A 的距离 | 到目标 B 的距离 |
|---|---|---|
| 水平段 | 仅在末端达到下限 | 始终大于下限 |
| 圆弧 | 整段恰好达到下限 | 始终大于下限 |
| 竖直段 | 仅在起点达到下限 | 在 −50 µm < y < −10 µm 时低于下限 |

共同可行域分为两段。第一段从路径起点到 (50, −10) µm，第二段从 (50, −50) µm 到路径终点。两处临界点都可取。

~~~rust
use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ArcDirection::Clockwise, ClearanceCondition::AtLeast, ClearanceObstacle,
    ClearanceSupport, DirectedFragment, Point, RawPoint32, Result, RouteDomain::Travel,
    RoutePiece::{Arc, Line}, route_clearance_hits, route_margin_profile, route_nearest_to,
};

fn main() -> Result<()> {
    let point = |x, y| Point::try_from_i32(RawPoint32::new(x, y));
    let a = point(0, 0)?;
    let b = point(50_000, -30_000)?;
    let pieces = [
        Line([point(-60_000, 50_000)?, point(0, 50_000)?]),
        Arc(DirectedFragment::Arc {
            start: [0, 50_000], end: [50_000, 0], center: [0, 0], direction: Clockwise,
        }),
        Line([point(50_000, 0)?, point(50_000, -60_000)?]),
    ];
    let targets = [
        ClearanceObstacle { support: ClearanceSupport::Point(a), threshold_nm: 50_000 },
        ClearanceObstacle { support: ClearanceSupport::Point(b), threshold_nm: 20_000 },
    ];

    // A 在第一片末端接触，B 在第三片内违反下限。
    let hits = route_clearance_hits(&pieces, Travel, &targets)?;
    let mut rows = hits.iter().map(|h| (h.target_index, h.piece_index, h.relation));
    assert_eq!(rows.next(), Some((0, 0, Equal)));
    assert_eq!(rows.next(), Some((1, 2, Less)));
    assert_eq!(rows.next(), None);

    let margin = route_margin_profile(&pieces, Travel, &targets)?;
    let safe = margin.feasible(AtLeast)?;
    assert_eq!(safe.len(), 2);
    let first = safe.get(0).unwrap();
    let last = safe.get(1).unwrap();
    assert!(first.includes_end() && last.includes_start());
    for (knot, y) in [(first.end(), -10_000), (last.start(), -50_000)] {
        let hit = safe.locate(knot.position())?.unwrap();
        assert_eq!(hit.relation(), Equal);
        assert_eq!(hit.point().compare_nm([50_000, y])?, [Equal, Equal]);
        let states = hit.states()?;
        let (relation, feet) = states.get(1).unwrap();
        assert_eq!(relation, Equal);
        assert_eq!(feet.get(0).unwrap().compare_nm([50_000, -30_000])?, [Equal; 2]);
    }

    // 满足两项下限时，到 B 最近的两个位置正是这两个临界点。
    let best = safe.nearest_to(b)?.unwrap();
    assert!(best.attained() && best.pair_attained());
    assert_eq!(best.len(), 2);
    assert_eq!(best.infimum_pair().compare_distance_nm(20_000)?, Equal);
    for component in best.iter() {
        assert!(component.is_singleton());
        let hit = best.locate(component.start().position())?.unwrap();
        assert_eq!(hit.states()?.get(1).unwrap().0, Equal);
    }

    // 只允许 A 取等号。圆弧仍可用，B 的两个临界点都被排除。
    let rules = [cosmos_api::ClearanceRule::AtLeast, cosmos_api::ClearanceRule::StrictlyGreater];
    let mixed = margin.feasible_by_target(&rules)?;
    assert!(mixed.locate(first.end().position())?.is_none());
    assert!(mixed.locate(last.start().position())?.is_none());
    let closest = mixed.nearest_to(a)?.unwrap();
    assert_eq!(closest.len(), 1);
    assert!(!closest.get(0).unwrap().is_singleton());
    assert_eq!(closest.infimum_pair().compare_distance_nm(50_000)?, Equal);
    let chosen = closest.simplest_ratio(0, 1)?.unwrap();
    assert_eq!(chosen.position().piece, 1);
    assert_eq!(chosen.point().compare_nm([0, 50_000])?, [Equal; 2]);
    assert_eq!(chosen.states()?.get(0).unwrap().0, Equal);

    // 若要求严格大于各自下限，仍可逼近 20 µm，但这两个位置都被排除。
    let strict = margin.feasible(cosmos_api::ClearanceCondition::StrictlyGreater)?;
    let limit = strict.nearest_to(b)?.unwrap();
    assert!(!limit.attained());
    assert_eq!(limit.infimum_pair().compare_distance_nm(20_000)?, Equal);

    // 到 A 最近的是整段圆弧。从到达片和出发片查询同一接头。
    let nearest = route_nearest_to(&pieces, Travel, a)?;
    assert_eq!(nearest.len(), 1);
    let arc = nearest.get(0).unwrap();
    assert!(!arc.is_singleton());
    assert_eq!(arc.start().position().piece, 1);
    assert_eq!(arc.end().incoming().unwrap().piece, 1);
    let arrival = safe.locate(arc.start().incoming().unwrap())?.unwrap();
    let departure = safe.locate(arc.start().position())?.unwrap();
    assert_eq!(arrival.group_index(), departure.group_index());
    Ok(())
}
~~~

## 点、线弧与整圆的混合净距目标

用 `segment_obstacle_map([a,b], &targets)` 或 `arc_obstacle_map(source, &targets)` 在同一行程上查询多类目标。返回类型及 `get`、`iter`、`feasible`、`feasible_by_group` 与原有直段或弧源分段相同。两个入口均提供 `_with_cancel` 版本。每个 `ClearanceObstacle` 包含 `support` 和 `threshold_nm`，同一目标也可重复出现。每个输入位置始终只占一个目标编号。

| `ClearanceSupport` | 比较所用的闭支撑 |
|---|---|
| `Point(p)` | 单个 P0 点 |
| `Fragment(fragment)` | 有效的 `DirectedFragment`，含闭直段、长弧和短弧 |
| `Circle { center, through }` | 以 center 为圆心并经过 through 的整个圆周 |

圆心和圆上点是两个相异的 P0 点，半径可以是无理数。其余圆周位置可以超出输入窗口。`through` 只确定半径，不产生接缝。圆心到圆周的距离是半径。将整圆作为一个目标时，无需构造第二个整纳米圆上点。单目标可直接传递长度为一的切片。原有 `ClearanceTarget` 可通过 `ClearanceObstacle::from` 转换。

例如沿 x 轴从 (−5,0) 到 (5,0)，以原点为圆心、(1,0) 为圆上点。阈值为 3 nm 时，到圆周的距离仅在 x=−4 和 x=4 处等于阈值，在两点之间严格小于。若换成原点这个点目标，等号点为 x=−3 和 x=3。

## 在一个精确位置查看全部目标

直段、圆弧和整周的多目标图都支持 `map.locate(parameter)`。参数可以取自某个事件、单对切点或可行区间端点，也可按以下方式指定。参数仅表示坐标。跨图使用时，由调用方确认两条路径的方向和参数对应关系。

| 构造 | 范围 |
|---|---|
| `ClearanceParameter::from_ratio(n, d)` | 直段位置 n/d，两个数为 u32，0≤n≤d 且 d>0 |
| `ArcClearanceParameter::from_chart_ratio(i, n, d)` | 第 i 图的半角正切 n/d，图号 0～3，两个数为 u64，0≤n≤d 且 d>0 |

图号大于零的 t=0 归到前图的 t=1。定位时检查此坐标是否越过实际尾图的末端。整周出发和返回分别为 (0,0) 和 (3,1)。参数比较按实值，允许不同表达式命中同一事件。

返回的 `ClearanceLocation` 借用原图。`group_index()` 给出事件组号，`is_event()` 为假时表示该组与下一组之间的开区间。`counts()` 可直接查看三态计数。H 组的定位用 O(log(H+1)) 次精确比较。

用 `position.states()` 取得 `ClearanceStates`。按原序号调用 `get(i)`，或用 `iter()` 遍历 (序号, Ordering)。它列全目标，包含在本组没有发生变化的来源。每次请求按行程前缀回放，按需调用。两个入口都有 `_with_cancel` 版本。

例如源段从 (0,0) 到 (4,0)，目标 0 为左半段、目标 1 为右半段，两者阈值为零。目标 2 为点 (2,1)，阈值为 2 nm。中点既有严格小于，也有等于。执行 `map.locate(ClearanceParameter::from_ratio(1, 2)?)?.states()?` 得到的状态依次为 `Equal`、`Equal`、`Less`。仅查看最小裕量会遗漏两个等号来源。

### 读取实际行程点

用 `position.point()` 得到自持的 `ClearancePoint`。原图释放后仍能比较坐标。调用 `point.compare_nm([x,y])` 得到两个 `Ordering`，分别表示真实横坐标与 x、真实纵坐标与 y 的关系。两个参照值均为 i64 整纳米。

给定两个行程点 `a`、`b` 和整纳米参考点 `q`，`a.compare_distance_to(b, q)?` 在原始坐标上比较到 `q` 的距离。`Less` 表示 `a` 更近，`Equal` 只表示等距。两点可来自不同路径。例如直段上的 (−3,4) 和圆弧上的 (4,3) 到原点都相距 5 nm，参考点移到 (1,0) 后，圆弧点更近。可取消入口为 `compare_distance_to_with_cancel`。

需要显示时，显式调用 `grid.clearance_indices(point)` 取最近格号，再用 `grid.position_nm(indices)` 得到格点坐标。正负半格都选偶数格号。两条计算入口均有 `_with_cancel` 版本。单点转换不生成边、塌缩或重合报告。不同真点可映到同一格，所有距离关系仍在原始精确位置上求值。

```rust
use cosmos_api::{ClearanceParameter, Grid, Point, RawPoint32, Result, segment_obstacle_map};

fn show_midpoint() -> Result<[i64; 2]> {
    let path = [Point::try_from_i32(RawPoint32::new(0, 0))?,
                Point::try_from_i32(RawPoint32::new(3, -3))?];
    let map = segment_obstacle_map(path, &[])?;
    let point = map.locate(ClearanceParameter::from_ratio(1, 2)?)?.point();
    // 真点为 (1.5, −1.5) nm，在 1 nm 格上显示为 (2, −2)。
    Grid::nanometer().clearance_indices(point)
}

fn main() -> Result<()> {
    assert_eq!(show_midpoint()?, [2, -2]);
    Ok(())
}
```

### 查询一个位置的全部最近足点

`point.nearest_on(target)` 返回 `ClearanceFeet`，可用 `nearest_on_with_cancel` 取消。传入单个 `ClearanceSupport`，可取自原目标，也可另给。用 `source()` 和 `target()` 读取查询点与目标，用 `kind()` 区分几何情形。

| `ClearanceFootKind` | 最近足点 | `finite_count()` |
|---|---|---|
| `Point` | 点目标自身 | `Some(1)` |
| `Start`、`End` | 原片段的起点或终点，包含投影恰落在端点的情形 | `Some(1)` |
| `SegmentInterior` | 直段内部的正交投影 | `Some(1)` |
| `Radial` | 从圆心朝查询点出发的射线与圆周的交点 | `Some(1)` |
| `BothEndpoints` | 圆弧两端同为最近点 | `Some(2)` |
| `WholeSupport` | 查询点在圆心，整条弧或整圆圆周都达到最小距离 | `None` |

例如在上半圆正下方的对称轴上，两端同时最近。移动到圆心时，最近足点变为上半圆上的全部点。净距三态相同的开区间内，最近特征也可能发生变化，应在实际位置查询。

### 读取有限足点的坐标

用 `feet.get(i)` 取出自持的 `ClearanceFoot`。下标从 0 开始，两端并列时先起点、后终点，`foot.kind()` 分别为 `Start` 和 `End`。越界或最近集合为整族时返回 `None`。整族用 `feet.target()` 读取。

`foot.compare_nm([x,y])` 分别比较两个真实坐标与整纳米参照。`grid.clearance_foot_indices(foot)` 返回两轴格号，半格取偶。两者都有 `_with_cancel` 入口。下例中，(3,0) nm 投影到斜线段上的真点为 (1.5,−1.5) nm，在 1 nm 的零原点网格上输出格号 (2,−2)。

```rust
use cosmos_api::{ClearancePoint, ClearanceSupport, DirectedFragment, Grid, Result};

fn projected_indices(point: ClearancePoint) -> Result<[i64; 2]> {
    let target = ClearanceSupport::Fragment(DirectedFragment::Segment {
        start: [-5,5], end: [5,-5],
    });
    let feet = point.nearest_on(target)?;
    let foot = feet.get(0).expect("非退化闭直段有唯一最近足点");
    Grid::nanometer().clearance_foot_indices(foot)
}

fn main() -> Result<()> {
    use cosmos_api::{ClearanceParameter, Point, RawPoint32, segment_obstacle_map};

    let start = Point::try_from_i32(RawPoint32::new(0, 0))?;
    let end = Point::try_from_i32(RawPoint32::new(4, 0))?;
    let map = segment_obstacle_map([start, end], &[])?;
    let point = map.locate(ClearanceParameter::from_ratio(1, 2)?)?.point();
    assert_eq!(projected_indices(point)?, [1, -1]);
    Ok(())
}
```

### 行程点上的圆盘与等宽走线净距

用 `feet.compare_round_clearance_nm(a, b, s)?` 比较当前圆盘与目标材料之间的净距和阈值。a 是以行程点为中心的圆盘直径，b 是目标支撑沿全长加宽后的线宽。两者均为 `u32` 整纳米，奇数直径保留半纳米半径。s 为 `u64` 整纳米。可取消版本为 `compare_round_clearance_nm_with_cancel`。

目标为点时得到圆盘，为直段或普通弧时带圆端帽，为整圆周时沿圆周加宽，中心可能仍有孔。任一直径为零返回 `None`。其余返回 `Some(Ordering)`。交叠和相切时净距都为零。原足点仍描述中心几何，不能当作加宽材料的最近点对。

例如沿中心线移动直径 3 nm 的圆盘，在 x=0.5 nm 处与中心为 (5,0) nm、直径 2 nm 的圆盘相比，中心距为 4.5 nm，材料净距恰好为 2 nm。

~~~rust
use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceParameter, ClearanceSupport, Point, RawPoint32, Result, segment_obstacle_map,
};

fn main() -> Result<()> {
    let p = |x| Point::try_from_i32(RawPoint32::new(x, 0));
    let path = segment_obstacle_map([p(0)?, p(1)?], &[])?;
    let center = path.locate(ClearanceParameter::from_ratio(1, 2)?)?.point();
    let feet = center.nearest_on(ClearanceSupport::Point(p(5)?))?;
    assert_eq!(feet.compare_round_clearance_nm(3, 2, 2)?, Some(Equal));
    Ok(())
}
~~~

在整条路径上给定固定直径时，可由 `route_nearest_to` 的任一最近经过调用 `feet()` 比较最小材料净距。同一目标的中心距越大，材料净距不会变小。若有重叠，中心距最小的时刻只覆盖零净距时刻的一部分或全部。不同目标线宽不同时，按中心距离找到的最近目标也可能与按材料净距找到的不同。

### 在同一位置检查不同线宽和下限

`center.round_clearance_hits(diameter_nm, &targets)?` 返回全部低于或恰好达到各自下限的原目标。每项 `RoundClearanceTarget` 给出闭支撑、`u32` 直径和 `u64` 净距下限，单位均为纳米。下限允许等号时只有 `Less` 违规，要求严格大于下限时还须计入 `Equal`。零下限不会出现 `Less`。

例如在 x=0.5 nm 放置直径 3 nm 的圆盘。x=4 nm 处宽 1 nm 的直线与它有 1.5 nm 净距。x=6 nm 处的直线虽然离圆心更远，宽度达到 6 nm 时净距就只有 1 nm。

~~~rust
use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ClearanceParameter, ClearanceSupport, DirectedFragment, Point, RawPoint32, Result,
    RoundClearanceTarget, segment_obstacle_map,
};

fn main() -> Result<()> {
    let p = |x| Point::try_from_i32(RawPoint32::new(x, 0));
    let map = segment_obstacle_map([p(0)?, p(1)?], &[])?;
    let center = map.locate(ClearanceParameter::from_ratio(1, 2)?)?.point();
    let trace = |x, width| RoundClearanceTarget {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: [x, -3], end: [x, 3],
        }),
        diameter_nm: width,
        threshold_nm: 1,
    };
    let targets = [trace(4, 1), trace(6, 6), trace(6, 7)];
    let hits = center.round_clearance_hits(3, &targets)?;
    assert!(hits.iter().map(|(i, order, _)| (i, order)).eq([(1, Equal), (2, Less)]));
    Ok(())
}
~~~

结果借用原目标切片。按命中序号调用 `get(i)`，或用 `iter()` 依原号递增读取原号、比较结果和中心支撑的全部最近足点。重复输入各自保留。零直径不命中，非法支撑仍报原号。空结果合法。可取消版本为 `round_clearance_hits_with_cancel`，取消或出错不交付部分命中。M 项输入顺序扫描一次几何关系，暂存每项一字节和固定数值区，结果每个命中占一个 64 位记录。

### 找到材料净距最小的全部目标

`center.nearest_round_among(diameter_nm, &targets)?` 接受一组 `RoundSupport`。每项给出原支撑和 `u32` 直径，单位为纳米。以当前圆盘到各个目标材料的真实净距排序。凡是与源盘接触或交叠的目标都达到零净距，全部并列。若所有目标都与源盘分开，线宽不同也可能产生相等的正净距。

~~~rust
use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceParameter, ClearanceSupport, Point, RawPoint32, Result, RoundSupport, segment_obstacle_map,
};

fn main() -> Result<()> {
    let p = |x| Point::try_from_i32(RawPoint32::new(x, 0));
    let map = segment_obstacle_map([p(0)?, p(1)?], &[])?;
    let center = map.locate(ClearanceParameter::from_ratio(1, 2)?)?.point();
    let targets = [
        RoundSupport { support: ClearanceSupport::Point(p(4)?), diameter_nm: 1 },
        RoundSupport { support: ClearanceSupport::Point(p(6)?), diameter_nm: 6 },
        RoundSupport { support: ClearanceSupport::Point(p(5)?), diameter_nm: 4 },
    ];
    let nearest = center.nearest_round_among(3, &targets)?.unwrap();
    // 三个目标的材料净距分别为 1.5、1 和 1 nm。
    assert!(nearest.iter().map(|(i, _)| i).eq([1, 2]));
    let (id, feet) = nearest.get(0).unwrap();
    let width = nearest.targets()[id as usize].diameter_nm;
    assert_eq!(feet.compare_round_clearance_nm(nearest.source_diameter_nm(), width, 1)?, Some(Equal));
    Ok(())
}
~~~

源直径为零、目标切片为空或全为零直径时返回 `None`。其他合法输入返回 `Some(NearestRoundSupports)`。结果借用原切片，按输入顺序保留所有并列目标，零直径不参与排序。每项足点仍属于原支撑，不能解释为材料上的接触点。可取消版本为 `nearest_round_among_with_cancel`。总工作量随输入项数线性增长，结果每项一个 64 位记录。

### 找到距离最近的全部目标

`point.nearest_among(&targets)` 接受同一坐标系中的 `&[ClearanceSupport]`，按真实最短距离比较。空切片返回 `Ok(None)`。其余合法输入返回 `Some(NearestSupports)`，借用这次查询的切片。下标始终相对于该切片。

用 `len()` 读取并列来源数，用 `get(i)` 或 `iter()` 取得原下标和完整的 `ClearanceFeet`。同一支撑出现两次就保留两个来源。单项可以脱离切片使用。`feet.compare_distance_nm(n)` 以 `Ordering` 返回真实最短距离与 `u64` 整纳米阈值 n 的关系。两个计算入口均有 `_with_cancel` 版本。

例如点到直段的正交距离和到整圆圆周的距离同为 1 nm 时，两个来源都出现在结果中。若查询点还恰在圆心，圆周这一项的足点是整个圆周。求最近来源时不使用工艺阈值。要查全部严格违规和恰达阈值的来源，使用 `position.states()`。

对 N 个非空输入至多进行 2(N−1) 次距离比较。暂存为固定数值区和 N 个 64 位记录，冻结表为每个并列来源一个 64 位记录。

## 整条直段的全部最近位置

`segment_nearest_positions([a,b], target)` 求沿源段到单个 `ClearanceSupport` 距离最小的全部时刻。参数按从 a 到 b 的方向从 0 增至 1。目标可以是点、直段、有向解析圆弧或整圆圆周。静止源保留整个参数域。

结果 `SegmentNearestPositions` 自持原始输入。`len()` 计算最大闭分量数，`get(i)` 和 `iter()` 按原行程返回 `FeasibleInterval`。孤立位置的两个端点相等。用 `run.steps(q)` 取得落入分量的全部等分步号。非有理的孤立交点可能没有对应步号。

给定精确参数 t，`result.at(t)` 在最小集内返回 `Some(ClearanceFeet)`，在其余位置返回 `None`。可用 `feet.source()` 读源点，用 `feet.compare_distance_nm(n)` 比较最短距离与整纳米阈值。目标的双端并列与整族沿用足点接口。查询和解码都有 `_with_cancel` 版本。

例如从 (0,0) 到 (8,0) 的直段与从 (2,1) 到 (6,1) 的直段相距 1 nm。最小时刻为整个 [1/4,3/4]，八等分时包括第 2 到第 6 步。若源段横穿圆周两次，两处交点各自形成单点分量。

## 整条直段的全部最近目标

`segment_nearest_among([a,b], &targets)` 同时对行程和目标取最小值。空切片返回 `Ok(None)`。非空时，`SegmentNearestSources` 借用原始目标切片，按原序号保留所有并列来源。用 `source()` 读取有方向的源段，用 `get(i)` 或 `iter()` 取得原号和支撑，重复出现也各有原号。

`hits.positions(i)` 对第 i 个结果显式求解，i 从零开始。返回的 `SegmentNearestPositions` 自持该目标的全部最近位置，可继续用 `at(t)` 读取足点。越界返回 `Ok(None)`。批量查询与按项求解各有 `_with_cancel` 版本，资源或取消失败均可见。

例如沿 (0,0) 到 (10,0) 的行程，起点离 (0,2) 比离 (9,1) 近。看完整条源段时，只有 (9,1) 能达到 1 nm。若只关心起点的最近名单，用该处的 `point.nearest_among(&targets)`。

## 解析圆弧和整圆一周的全部最近位置

`arc_nearest_positions(arc, target)` 在原方向的普通弧上查询。`circle_nearest_positions(traversal, target)` 从指定出发点恰走一周。两者接受相同的 `ClearanceSupport` 目标，返回自持的 `CircularNearestPositions`。用 `source()` 区分 `CircularSource::Arc` 和 `CircularSource::Traversal`，用 `target()` 读取原支撑。

`get(i)` 和 `iter()` 给出按行程排列的最大闭分量。图内参数仍为该图的半角正切。`at(t)` 在获胜位置返回全部最近足点，合法的其他位置返回 `None`，超出实际弧域则返回错误。查询和按位置解码都有 `_with_cancel` 版本。

从 (5,0) 沿原点半径 5 的圆逆时针一周，到点 (9,0) 的最近位置是出发和返回两个时刻。若目标为同心半径 7 的下半圆，出发时刻和后半周都达到 2 nm，结果由一个孤点和一个闭区间组成。

## 圆行程的全部最近目标

`arc_nearest_among(arc, &targets)` 在普通弧的真实角域内求全程最小值，`circle_nearest_among(traversal, &targets)` 在指定方向的一周内求全程最小值。空切片仍会校验源，合法空批返回 `Ok(None)`。其余合法批次返回 `Some(CircularNearestSources)`，借用该目标切片。

用 `get(i)` 和 `iter()` 读取原号与支撑。用 `positions(i)` 对第 i 个获胜项显式求全部最近位置，可在释放批结果后继续使用。批量查询与按项求解各有 `_with_cancel` 版本。相同目标的不同出现各占一个原号。

例如沿原点半径 5 的圆走一周，点 (−5,5)、从 (3,7) 到 (7,3) 的直段和以 (−7,−7) 为心、经过 (−9,−9) 的圆周都达到 5√2−5 nm。三个目标在不同位置获胜。

## 按目标组求解净距关系

直段和弧源的多目标结果都支持 `map.feasible_by_group(&membership, &conditions)`。每个目标按原序对应一个组号，组号是 `conditions` 的从零开始的下标。每组至少包含一个目标，成员可以不相邻。空目标配两个空表，返回闭全程。可取消入口为 `feasible_by_group_with_cancel`。

同一位置上，每组比较最小裕量 min(dᵢ−sᵢ) 和零，所有组须同时满足。这里 dᵢ 是到目标 i 的距离，sᵢ 是该目标的阈值。不同阈值下，距离最近的目标未必具有最小裕量。所有阈值相同且组内片段并集为完整目标支撑时，组关系就是到该支撑的距离与公共阈值的比较。

| `ClearanceCondition` | 组内条件 |
|---|---|
| `StrictlyLess` | 至少一项严格小于阈值 |
| `AtMost` | 至少一项小于或等于阈值 |
| `Equal` | 没有严格小于的项，且至少一项恰等 |
| `NotEqual` | 至少一项严格小于，或全部严格大于 |
| `AtLeast` | 全部大于或等于阈值 |
| `StrictlyGreater` | 全部严格大于阈值 |

例如源段从 (0,0) 到 (8,0)。水平目标从 (0,2) 到 (8,2)，竖直目标从 (4,−1) 到 (4,1)，各自阈值均为 2 nm。令 `membership = [0, 0]`，条件为 `[ClearanceCondition::Equal]`。水平段全程恰等，竖段在 2<x<6 更近，故组等号只在 x∈[0,2]∪[6,8] 上成立。结果中的参数区间为 [0,1/4] 和 [3/4,1]。

结果沿用连续分量接口，借用原图，不借用成员和条件表。对每个事件点先落实同位变动，再处理右侧开区间。N 个目标、P 个组、H 个行程位置、K 次来源变化，时间和额外工作存储均为 O(N+P+H+K)。

## 限定可行行程与读取最早、最晚位置

已取得可行集后，可用 `solution.within(lower, upper)` 限定行程范围，或用 `within_with_cancel` 传入取消状态。边界使用 `core::ops::Bound`。包含指定位置用 `Included(p)`，排除用 `Excluded(p)`，沿用行程首端或尾端用 `Unbounded`。显式坐标须在原行程域内，逆序报输入错误。整周的出发、返回分别保留，窗口不会自动跨过返回时刻。

`FeasibleWindow` 借用原可行集。用 `len()`、`get(i)`、`iter()` 读取所有非空极大分量。对 R 个原分量，查找只需 O(log(R+1)) 次精确比较。单个分量可按值带走，直段上的 `steps(q)` 仍按整条原路径等分。

原可行集和窗口都支持 `infimum()`、`supremum()`。空解返回 `None`，`Some(Included(p))` 表示该界值可达，`Some(Excluded(p))` 表示能任意逼近该界值，不能把 p 当作可行位置。这里的先后顺序由原行程定义。

例如直段从 (0,1) 到 (4,1)，只考虑 x≥1 的位置，可传入 `Included(ClearanceParameter::from_ratio(1,4)?)` 和 `Unbounded`。以圆心在原点、从 (1,−1) 逆时针到 (1,1) 的短弧为目标。距离下限为 1 nm 时，最早位置的横坐标为 x=√(2+2√2)，对应原行程参数 √(2+2√2)/4。改为距离严格大于 1 nm 时，该界不再可达。在这两种情况下，第一个可行整纳米横坐标都是 3。

## 直段可行域内离给定点最近的位置

对直段的 `FeasibleParameters` 或 `FeasibleWindow` 调用 `nearest_to(reference)`。距离按原始连续路径计算，参考点为同坐标系的 `Point`。空域返回 `Ok(None)`。非空域返回 `FeasibleNearest`，用 `attained()` 判断距离下确界是否真正达到，`get(i)` 和 `iter()` 按行程顺序枚举全部最优参数分量。静止路径保留整个可行域，移动路径至多两个单点。

例如从 (0,0) 移到 (10,0)，要求与 (5,0) 的距离至少为 2 nm。参考点为 (5,1) 时，最优参数为 3/10 和 7/10。若改为严格大于 2 nm，同样的距离只能逼近，`attained()` 为假且 `len()` 为零。如果只排除左端，仍能在 7/10 取得最小值。

`infimum_pair()` 返回一个可单独保存的点对。可用 `compare_distance_nm` 比较下确界。达到时给出实际获胜位置，未达到时源点只表示闭包中的极限位置，不能作为可执行的时刻。R 个分量需 O(log(R+1)) 次精确比较。

## 直段上离给定点最近的可行步号

`steps.nearest_to(reference)` 在 `FeasibleSteps` 已核验的步号内求解。原图和窗口可以先释放。空表返回 `Ok(None)`，其余返回借用步号表的 `NearestSteps`。有限非空域一定达到最小值。相邻并列合成一个连续步号段，隔有缺步则分开。静止路径保留全部可行步号。

例如直段从 (0,0) 到 (10,0)，分为 5 份。参考点为 (5,2)，连续最优位置在 1/2，离散最优编号为 2 和 3。可用 `iter()` 读出唯一的闭区间 `2..=3`，`step_count()` 为 2，`first_step()` 和 `last_step()` 分别为 2 和 3。仅对获胜编号，`pair(k)` 返回可独立保存的点对。查询 K 个可行段需 O(log(K+1)) 时间，不展开所有步号。

## 圆行程可行域内离给定点最近的时刻

普通弧、整圆一周的可行集及其窗口均支持 `nearest_to(reference)` 和带取消版本。空域为 `Ok(None)`。非空时返回 `ArcFeasibleNearest` 或 `CircleFeasibleNearest`。用 `iter()` 按原行程次序读取全部最优分量。参考点异于圆心时，最多两个几何位置获胜。整周的出发和返回是两个独立时刻，因此可能同时有三个最优时刻。

`attained()` 表示是否存在达到距离下确界的可行时刻。`infimum_pair()` 便于精确比较距离，`pair_attained()` 另行指出这个点对选取的时刻是否可行。参考点为圆心时，整个可行集都达到相同距离。若首分量两端皆开，点对会用它的下端表示同值的极限位置，此时两个判断分别为真、假。

例如从 (3,4) 绕原点逆时针走一周，要求到 (3,0) 的距离至少为 4 nm。可行位置满足 x≤3。离 (5,0) 最近的两个位置是 (3,4) 与 (3,−4)，对应出发、经过 (3,−4) 和返回三个时刻。若要求距离严格大于 4 nm，同一个下确界只能逼近。

## 判断时刻是否属于可行域或最优解

可行集、限定窗口和连续最优结果都有 `locate(t)` 及 `locate_with_cancel(t, cancel)`。查询按原路径的精确坐标解释。原行程以外的参数会报错。域内不属于当前结果的时刻返回 `Ok(None)`。命中时可从 `ClearanceLocation` 读取 `point()`、`counts()` 和 `states()`，每个目标保留原始编号。

例如以圆心为参考点，在两端均开的圆行程窗口内，所有窗口内的时刻都最优。可以用 `result.locate(t)` 核对一个内点，再读取它的真实位置。开端本身不会命中。整周出发和返回即使几何坐标相同，也分别按各自的时刻判断。

## 从一个精确分量取有理样点

`interval.simplest_ratio(max_denominator)` 选择该分量中分母最小的有理参数，并列时取行程最早的一个。上限须为正。直段用 `u32`，参数为原段比例。圆行程用 `u64`，参数为所在图内的半角正切。返回 `Ok(None)` 只说明上限内没有这样的分数。例如开区间 (1/3,1/2) 内最简的分数是 2/5，上限为 4 时没有合格分数。孤立无理解在任何上限下都取不到有理样点。

### 直段上的连续解与可执行步号

从 (0,0) 沿直段走到 (10,0)，与 (5,0) 的距离须严格大于 2 nm，且只考虑原行程的中间一半，排除窗口两端。可行分量为 (1/4,3/10) 和 (7/10,3/4)。连续距离只能逼近 2 nm。十等分没有可行步号，七等分时 2 和 5 都可行且并列最优。

~~~rust
use core::{cmp::Ordering::{Equal, Greater}, ops::Bound::Excluded};
use cosmos_api::{
    ClearanceObstacle, ClearanceParameter, ClearanceRule, ClearanceSupport,
    Point, RawPoint32, Result, segment_obstacle_map,
};

fn main() -> Result<()> {
    let p = |x| Point::try_from_i32(RawPoint32::new(x, 0));
    let center = p(5)?;
    let keep_out = ClearanceObstacle {
        support: ClearanceSupport::Point(center), threshold_nm: 2,
    };
    let map = segment_obstacle_map([p(0)?, p(10)?], &[keep_out])?;
    let feasible = map.feasible(&[ClearanceRule::StrictlyGreater])?;
    let view = feasible.within(
        Excluded(ClearanceParameter::from_ratio(1, 4)?),
        Excluded(ClearanceParameter::from_ratio(3, 4)?),
    )?;
    let best = view.nearest_to(center)?.expect("窗口存在可行位置");
    assert!(!best.attained());
    assert_eq!(best.infimum_pair().compare_distance_nm(2)?, Equal);

    let t = view.get(0).unwrap().simplest_ratio(7)?.unwrap();
    assert_eq!(t.compare_ratio(2, 7)?, Equal);
    let position = view.locate(t)?.unwrap();
    assert_eq!(position.states()?.get(0), Some(Greater));

    assert!(view.step_ranges(10)?.is_empty());
    let steps = view.step_ranges(7)?;
    let chosen = steps.nearest_to(center)?.unwrap();
    assert_eq!(chosen.iter().collect::<Vec<_>>(), [2..=2, 5..=5]);
    Ok(())
}
~~~

### 圆心参考点与开窗口

以原点为圆心，从 (5,0) 逆时针出发。只取第一象限的开弧，参考点在圆心。所有可行时刻都达到最小距离 5 nm。取样可找到一个实际时刻，再用最优结果回查原图。图内参数 1/2 给出 (3,4)。

~~~rust
use core::{cmp::Ordering::Equal, ops::Bound::Excluded};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection, CircleTraversal, Point, RawPoint32,
    Result, circle_obstacle_map,
};

fn main() -> Result<()> {
    let center = Point::try_from_i32(RawPoint32::new(0, 0))?;
    let path = CircleTraversal {
        center, start: Point::try_from_i32(RawPoint32::new(5, 0))?,
        direction: ArcDirection::Counterclockwise,
    };
    let map = circle_obstacle_map(path, &[])?;
    let set = map.feasible(&[])?;
    let view = set.within(
        Excluded(ArcClearanceParameter::from_chart_ratio(0, 0, 1)?),
        Excluded(ArcClearanceParameter::from_chart_ratio(0, 1, 1)?),
    )?;
    let best = view.nearest_to(center)?.unwrap();
    assert!(best.attained() && !best.pair_attained());
    let t = best.get(0).unwrap().simplest_ratio(2)?.unwrap();
    let point = best.locate(t)?.unwrap().point();
    assert_eq!(point.compare_nm([3, 4])?, [Equal, Equal]);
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

### 用代数区域裁剪线网

异宽并集、内缩或布尔运算产生的 `AlgebraicRegion` 可直接作为裁剪材料。对 `WireSet` 调用以下方法，均有 `_with_cancel` 版本。

| 方法 | 返回集合 |
|---|---|
| `intersect_algebraic_region` | 材料覆盖的非零闭曲段，含外缘和孔壁上的共段 |
| `difference_algebraic_region` | 材料外的非零曲段及其闭端点 |
| `intersect_algebraic_region_ordinary` | 交曲段和所有未被这些曲段覆盖的公共孤点 |

```rust
use cosmos_api::{ClearanceSupport, ContourClosure, DirectedContour, DirectedFragment,
    Point, RawPoint32, RoundSupport, WireSet, union_round_supports};

let disk = union_round_supports(&[RoundSupport {
    support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(0,0))?),
    diameter_nm: 10,
}])?;
let edges = [DirectedFragment::Segment { start: [-8,5], end: [8,5] }];
let wire = WireSet::from_directed_contours(&[DirectedContour {
    fragments: &edges, closure: ContourClosure::Open,
}])?;
let result = wire.intersect_algebraic_region_ordinary(&disk)?;
assert!(result.curves().is_empty());
assert_eq!(result.isolated_points().len(), 1);
# Ok::<(), cosmos_api::Error>(())
```

`AlgebraicWireIntersection::into_parts` 交出独立持有的解析曲段和点表。可通过 `piece(i)` 读取线段或逆时针圆弧，通过 `point(i)` 读取孤点。切口保留精确值，曲段可能在排列顶点进一步细分。曲段数量不能用来推断连通分量数或原始路径经过次数。

### 只取两条边界或线集与边界的公共部分

`intersect_region_boundaries` 接受普通或代数区域的任意组合。`wire.intersect_region_boundary(&r)` 则将规范线集与区域的全部边界求交。区域内部不参加这两个运算。结果是自持的 `AlgebraicWireIntersection`，能直接作为代数净距操作数。

```rust
use cosmos_api::{Region, WireIntersectionDimension, intersect_region_boundaries};

let a = Region::rectangle([0, 0], [8, 6])?;
let b = Region::rectangle([3, -2], [10, 4])?;
let hits = intersect_region_boundaries(&a, &b)?;
assert_eq!(hits.dimension(), WireIntersectionDimension::PointsOnly);
assert!(hits.curves().is_empty());
assert_eq!(hits.isolated_points().len(), 2);
# Ok::<(), cosmos_api::Error>(())
```

上例的两个矩形有重叠面积，边界只在 (3, 0) 和 (8, 4) 相交。共线段和共圆弧在 `curves()` 中按解析切口分段，已由这些闭曲段覆盖的端点不会在 `isolated_points()` 中重复。相切和穿越均可产生孤点。两个入口都有同名加 `_with_cancel` 的可取消版本。

### 按线边顺序读取材料内外和共边

`wire.partition_by_region(&region)` 同时接受 `Region` 和 `AlgebraicRegion`。可取消版为 `partition_by_region_with_cancel`。对每条已发布线边，`edge_range(edge)` 给出行范围。用 `get(i)` 按规范走向读取精确子段。直段按端点字典序，弧按逆时针。行可能在解析极值处细分。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment, Region,
    RegionPointLocation::{Boundary, Interior}, WireSet};

let r = Region::rectangle([0, 0], [10, 8])?;
let edges = [DirectedFragment::Segment { start: [-2, 4], end: [12, 4] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
let parts = wire.partition_by_region(&r)?;
assert_eq!(parts.edge_range(0), Some(0..3));
let middle = parts.get(1).unwrap();
assert_eq!(middle.location, Interior);
assert_eq!(middle.endpoints, [Boundary, Boundary]);
assert!(middle.boundary.is_none());
# Ok::<(), cosmos_api::Error>(())
```

`location` 描述去掉两端后的开部，`endpoints` 分别描述起点和终点。两条外部曲段可以共享一个在材料边界上的切点。只有整段共边时 `boundary` 才给出材料边号和方向，`same_direction` 为真表示材料在当前行左侧。原线边号指向 `parts.wire()`，材料边号指向 `parts.region()` 的普通边或代数边界片。回查原轮廓时还须核对来源子区间覆盖的范围。

### 沿线分辨材料分量、孔和无界外部

已有 `region_connectivity` 查询时，使用 `partition_wire` 或 `partition_wire_with_cancel`。同为材料外部的两段，可能一段位于孔中，另一段连通无界外部。孔号从 1 开始，无界外部取 0。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment, Region,
    RegionComponentLocation::{Boundary, Complement}, WireSet, difference, region_connectivity};

let outer = Region::rectangle([0, 0], [20, 20])?;
let hole = Region::rectangle([4, 4], [16, 16])?;
let frame = difference(&outer, &hole)?;
let index = region_connectivity(&frame)?;
let edges = [DirectedFragment::Segment { start: [-2, 8], end: [22, 8] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
let rows = index.partition_wire(&wire)?;
assert_eq!(rows.edge_range(0), Some(0..5));
assert_eq!(rows.get(0).unwrap().location, Complement { complement: 0 });
let across = rows.get(2).unwrap();
assert_eq!(across.location, Complement { complement: 1 });
assert!(matches!(across.endpoints, [Boundary { .. }, Boundary { .. }]));
# Ok::<(), cosmos_api::Error>(())
```

`row.span` 给出三态分段和共边方向。`row.location` 与 `row.endpoints` 各自给出分量归属。内部同时给出开分量号和闭分量号。边界上给出闭分量号和全部命中材料边号，点接触时可能有多条。编号属于 `rows.connectivity()`，线边属于 `rows.wire()`。

### 追溯每一段的原始经过

`index.trace_wire(&wire)` 在材料切口和来源变化处同时分段。可取消版是 `trace_wire_with_cancel`。`get(i)` 返回的 `part` 与 `partition_wire` 使用相同的分量和边界归属，`subinterval` 是规范线边内的来源子区间号。`interval.sources()` 只列出覆盖这行开部的经过。同一条规范边可能只有中段有反向重走。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, SourceDirection::Reverse, WireSet, region_connectivity};

let first = [Segment { start: [0, 0], end: [12, 0] }];
let back = [Segment { start: [9, 0], end: [3, 0] }];
let wire = WireSet::from_directed_contours(&[
    DirectedContour { fragments: &first, closure: Open },
    DirectedContour { fragments: &back, closure: Open },
])?;
let material = Region::rectangle([1, -1], [6, 1])?;
let index = region_connectivity(&material)?;
let trace = index.trace_wire(&wire)?;
assert_eq!(trace.edge_range(0), Some(0..5));
assert_eq!(trace.subinterval_range(0, 1), Some(2..4));
let row = trace.get(2).unwrap();
assert!(row.interval.sources().any(|entry| entry == (1, Reverse)));
assert_eq!(trace.wire().source(1).unwrap().contour, 1);
# Ok::<(), cosmos_api::Error>(())
```

本例中第二次经过覆盖 x 从 3 到 9 的区间，材料在 x 等于 6 处将其分为两行。`row.interval` 描述完整来源子区间，行的确切几何由 `row.part.span.curve` 给出。经过方向相对于规范线边，`row.part.span.boundary` 中的方向则属于材料边。多个经过在切口相接时，左右两行分别解释各自的开部。派生线集的编号遵循该线集自己的来源表。

### 按原始行进方向读取每次经过

`WireSourcePartition::source_order()` 把已经分段的线网按展平来源号逐一展开。可取消版本为 `source_order_with_cancel`。用 `source_range(id)` 取得原片段的经过范围，以 `get(i)` 读取 `WireSourceVisit`。同一次重走可与其他经过共享规范行，`row` 用于回查 `partition().get(row)`。发生反向重走时，访问次序、曲段方向和两端归属随行进方向改变，`boundary.material_on_left` 表示沿此次经过前进时材料在左侧。

若要释放原始线集和材料后再读经过，使用 `trace_wire_visits(&wire, &region)`。可取消版为 `trace_wire_visits_with_cancel`。返回的 `WireVisitReport` 用 `source_range(id)`、`get(i)` 读取实际经过，`len()` 含重走次数，`row_count()` 只计规范分段。用 `piece(p)` 查同一报告内的材料片归属，边界端点的命中列随报告借用。空线仍可查询材料片和分量。用 `report.runs(contour, scope)` 提取一条轮廓上符合条件的所有连续行程。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, SourceDirection::Reverse, WireSet, region_connectivity};

let forward = [Segment { start: [0,0], end: [12,0] }];
let back = [Segment { start: [9,0], end: [3,0] }];
let wire = WireSet::from_directed_contours(&[
    DirectedContour { fragments: &forward, closure: Open },
    DirectedContour { fragments: &back, closure: Open },
])?;
let board = Region::rectangle([1,-1], [6,1])?;
let c = region_connectivity(&board)?;
let trace = c.trace_wire(&wire)?;
let order = trace.source_order()?;
assert_eq!(order.source_range(1), Some(5..7));
let first = order.get(5).unwrap();
assert_eq!((first.source, first.direction, first.row), (1, Reverse, 3));
assert_eq!(order.get(6).unwrap().row, 2);
# Ok::<(), cosmos_api::Error>(())
```

本例的第二次经过从 x 等于 9 走到 6，再走到 3。它沿规范表的第 3 行和第 2 行反向前进。开闭接续由 `wire.source(id)` 给出，坐标相同的起点和终点也按原轮廓的开闭声明解释。布尔派生线集使用本次结果自己的来源编号。

### 沿轮廓判断穿入、穿出和接触

用 `wire.contour_source_range(c)` 查原轮廓的片段范围，用 `order.contour_range(c)` 查它在有向经过目录中的行号范围。`junction_before(i)` 与 `junction_after(i)` 分别读取第 i 行的起点与终点。通过 `incoming` 和 `outgoing` 回查相邻经过，通过 `before`、`at`、`after` 读取入行开部、接点、出行开部各自的归属。接点落在边界时可读取全部命中的原边。

使用自持的 `WireVisitReport` 时，按 `contour_count()` 遍历，`contour(c)` 同时给出原来源范围与开闭声明。`source(id)` 可回查所属轮廓、片号、前驱和后继。`contour_range(c)`、`junction_before(i)`、`junction_after(i)` 沿用上述行号和接点规则，释放原线集和材料后仍可读。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, WireSet, WireSourceTransition::{Enter, Exit}, region_connectivity};

let edges = [Segment { start: [-2,0], end: [0,0] },
             Segment { start: [0,0], end: [7,0] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
let board = Region::rectangle([0,-1], [5,1])?;
let c = region_connectivity(&board)?;
let trace = c.trace_wire(&wire)?;
let order = trace.source_order()?;
assert_eq!(order.contour_range(0), Some(0..3));
let enter = order.junction_after(0).unwrap();
assert_eq!(enter.kind, Enter);
assert_eq!(order.junction_before(1), Some(enter));
assert_eq!(order.junction_after(1).unwrap().kind, Exit);
# Ok::<(), cosmos_api::Error>(())
```

遍历时每行取一次起点，开放轮廓再取最后一行的终点。闭合轮廓首尾共享一个接点，开放首尾即使坐标相同也分别为 `Start` 和 `End`。接触处若两侧都在内部，`InteriorContact` 表示仍在同一开分量，`InteriorChange` 表示穿过接点进入另一个开分量。补集同理，编号 0 表示外部，正号表示孔。进入共边、沿边接续和离开共边分别为 `BeginBoundary`、`FollowBoundary`、`EndBoundary`，可在两次经过中分别读取原边号及相对行进方向的材料侧。

### 按实际行程计算分段长度

`WireSourceOrder::measure_length(rows, scope, width_bits)` 累加指定经过行范围内的长度。每次行进都计入总长，掉头重走同一段会再次计长。跨轮廓求和只计实际经过。若要计算去重后的支撑总长，使用 `WireSet::measure_length`。

自持 `WireVisitReport` 也可用 `measure_length`、`measure_length_with_cancel` 和 `measure_length_with_cost`。传入 `0..report.len()` 选择所有经过，或用 `source_range(id)` 选某个来源。分量号取自该报告，筛选按开段归属。原始线集和区域可在量测前释放，量测结果也不借用报告。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, WireLengthScope::Interior, WireSet, region_connectivity};

let edges = [Segment { start: [0,0], end: [12,0] },
             Segment { start: [12,0], end: [0,0] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
let board = Region::rectangle([3,-1], [9,1])?;
let c = region_connectivity(&board)?;
let trace = c.trace_wire(&wire)?;
let order = trace.source_order()?;
let result = order.measure_length(order.contour_range(0).unwrap(), Interior, 0)?;
let length = result.length()?;
let read = |words: &[u32]| words.iter().rev().fold(0u128, |n, &b| (n << 32) | u128::from(b));
let expected = 12u128 << length.fraction_bits;
assert!(read(length.lower_numerator) <= expected && expected <= read(length.upper_numerator));
# Ok::<(), cosmos_api::Error>(())
```

本例两次经过材料内部，各计 6 nm。`WireLengthScope` 可选全部、开内部、真边界、补集、闭材料，或指定开内部号、闭材料号、补集号。闭材料包含边界。补集 0 表示无界外部，正号表示孔。按每行开部筛选，单点接触不计长度。返回值自持二进区间，整份总长的宽度至多为 2^-width_bits nm。另有 `measure_length_with_cancel` 和 `measure_length_with_cost`。成本中的 `edge_count` 是范围的行数，包含未选中的行。完整轮扫描整个范围，分母未分离时可提前结束该轮。

### 提取一条轮廓上的连续材料区间

`WireSourceOrder::runs` 和 `WireVisitReport::runs` 均按原轮廓的行进顺序返回所有极大连续部分。`WireLocationScope` 和计长用的 `WireLengthScope` 是同一个枚举。此处接点与开部分别判断，判定孤立接触时也会用到接点的归属。

自持报告的 `runs(contour, scope)` 返回 `WireVisitRuns`。`report()` 借回原报告，`rows()` 给出本轮廓在报告中的全局经过范围。目录只借用报告，原始线集和区域在建目录之前即可释放。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, WireLocationScope::{Complement, Material}, WireSet, WireSourceRun, region_connectivity};

let edges = [Segment { start: [-2,2], end: [2,-2] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
let board = Region::rectangle([0,0], [5,5])?;
let c = region_connectivity(&board)?;
let trace = c.trace_wire(&wire)?;
let order = trace.source_order()?;
let copper = order.runs(0, Material)?;
assert!(matches!(copper.get(0), Some(WireSourceRun::Point { .. })));
let outside = order.runs(0, Complement)?;
assert_eq!(outside.len(), 2);
# Ok::<(), cosmos_api::Error>(())
```

直线只经过矩形的左下角，因此闭材料上有一个孤立接点，补集被它分成两段。`Point` 保留该次经过的接点。`Span` 的两个包含位分别表示起点与终点是否入选，先读 `first`，跨缝后若有更多经过再读 `second`。两段范围都是有向经过目录的全局行号。`Cycle` 表示整条闭合轮廓均被选中。只缺一个点的圆周会读成两端都不含的 `Span`。含原起点的部分优先，其余按首次遇到的顺序读取。支持 `runs_with_cancel`。

### 从一次经过反查连续部分并量取长度

`WireSourceRuns` 和 `WireVisitRuns` 的 `membership(row)` 均返回一次经过的起点、开部和终点各自所属的连续部分号，字段为 `start`、`span`、`end`。未入选的位置没有编号。传入其他轮廓的行号时，整个查询返回 `None`。用 `measure_length(index, width_bits)` 按结果号计长，跨缝的两个行范围共用一次宽度验收。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Region, WireLocationScope::Material, WireSet, trace_wire_visits};

let report = {
    let edges = [Segment { start: [-2,2], end: [2,-2] }];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &edges, closure: Open }])?;
    let board = Region::rectangle([0,0], [5,5])?;
    trace_wire_visits(&wire, &board)?
};
let copper = report.runs(0, Material)?;
assert_eq!(copper.rows(), 0..2);
let incoming = copper.membership(0).unwrap();
assert_eq!(incoming.span, None);
let point = incoming.end.unwrap();
assert_eq!(copper.membership(1).unwrap().start, Some(point));
let length = copper.measure_length(point, 32)?;
assert!(length.length()?.upper_numerator.is_empty());
# Ok::<(), cosmos_api::Error>(())
```

孤立接点有自己的结果号，长度精确为零。闭环缺一个点时，正长行仍各计一次，缺失点不属于该结果。可取消版和带成本版分别为 `measure_length_with_cancel` 和 `measure_length_with_cost`，`edge_count` 为该结果的正长经过行数。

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

### 闭材料的实际直线截面

`section_on_line` 返回使 O+t d 落在闭材料上的全部参数 t。下面的铜区中间有一个矩形孔。沿横轴投影只看到一段连续占用，沿同一条直线取截面则能读到左右两段材料和孔内的净空。

```rust
use core::cmp::Ordering::Equal;
use cosmos_api::{LineProjectionFrame, Region, difference};

let outer = Region::rectangle([-8,-5],[8,5])?;
let hole = Region::rectangle([-3,-2],[3,2])?;
let copper = difference(&outer,&hole)?;
let axis = LineProjectionFrame::from_integers([0,0],[1,0]);
assert_eq!(copper.project_onto_line(axis)?.interval_count(),1);
let cut = copper.section_on_line(axis)?;
drop(copper);
assert_eq!(cut.interval_count(),2);
let opening = cut.gap(0).unwrap();
assert_eq!(opening.start.compare_integer(-3)?,Equal);
assert_eq!(opening.end.compare_integer(3)?,Equal);
let wall = Region::rectangle([-3,-2],[3,2])?.section_on_line(axis)?;
assert_eq!(cut.intersect(&wall)?.interval_count(),2);
# Ok::<(), cosmos_api::Error>(())
```

截面沿整条直线计算，保留共线边及孤立相切点。仅与孔壁相切时，接触点仍属于材料。普通区域和代数区域都返回独立的 `AlgebraicProjection`，可换帧、交并、求最短连接段和量取实际截面总长。若要限制测量窗口，先取窗口在同帧的截面再做闭交。示例中孔的两端属于孔壁，闭交因此得到两个单点。

`section_on_line_with_cancel` 和 `section_on_line_with_cost` 支持取消。费用中的 `projected_edge_count` 是实际核验的全部真边片数，包含孔边。请求没有命中材料时，返回同帧空集。方向向量必须非零。C 调用见[圆孔截面](../../include/cosmos/README.md#量取穿过圆孔的实际截面)。

### 定位最窄铜段和内部间隙

先取测量线与闭材料的实际截面。下面的铜区中间有一个槽，截面左右两段各为 5 nm，间隙为 6 nm。方向向量长度为 2 nm，判限时直接传入物理纳米数。

```rust
use cosmos_api::{difference, LineProjectionFrame, ProjectionWidthKind, Region};
use core::cmp::Ordering;

let outer = Region::rectangle([-8,-5],[8,5]).unwrap();
let slot = Region::rectangle([-3,-2],[3,2]).unwrap();
let copper = difference(&outer,&slot).unwrap();
let axis = LineProjectionFrame::from_integers([0,0],[2,0]);
let cut = copper.section_on_line(axis).unwrap();
let bar = cut.compare_minimum_width_nm(ProjectionWidthKind::Occupied,5).unwrap().unwrap();
assert_eq!((bar.first_index,bar.tie_count,bar.order),(0,2,Ordering::Equal));
let space = cut.compare_minimum_width_nm(ProjectionWidthKind::InternalGap,7).unwrap().unwrap();
assert_eq!((space.first_index,space.tie_count,space.order),(0,1,Ordering::Less));
let gap = cut.gap(space.first_index).unwrap();
assert_eq!(gap.start.compare_integer(-2).unwrap(),Ordering::Greater);
```

普通投影和代数投影都可调用 `compare_minimum_width_nm`。占用查 `interval(first_index)`，间隙查 `gap(first_index)`。并列时返回当前参数方向上最早的原始下标和全部同宽项的数量。反转方向可能改变最早位置。没有适用项时返回 `None`。占用含共线边，孤立切点不形成正占用，但分隔两侧的间隙。无界空白不参加判定。

`compare_minimum_width_nm_with_cancel` 支持取消，`compare_minimum_width_nm_with_cost` 同时给出本次受控峰值和借用量。直接读取有理、二次及高次端点，内联返回，无新结果分配。用正交投影作输入时测得的是足点集合的宽度。单条截面的结果仅适用于所选测量线。

### 代数区域的精确直线投影

`AlgebraicRegion::project_onto_line` 返回自持的 `AlgebraicProjection`。圆盘外扩后再裁切，投影端点就可能超过二次。下面的圆盘半径为 4+√8 nm，经 y≥1 的窗口裁切后，横向投影的正端是 √(23+16√2)，严格介于 6 和 7 之间。

```rust
use core::cmp::Ordering::{Greater, Less};
use cosmos_api::{AlgebraicRegion, ClearanceSupport, LineProjectionFrame, Point, RawPoint32,
                 Region, RoundSupport, union_round_supports};

let image = {
    let disk = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle {
            center: Point::try_from_i32(RawPoint32::new(0, 0))?,
            through: Point::try_from_i32(RawPoint32::new(2, 2))?,
        },
        diameter_nm: 8,
    }])?;
    let window = Region::rectangle([-10, 1], [10, 10])?;
    let cap = AlgebraicRegion::intersect((&disk, &window))?;
    cap.project_onto_line(LineProjectionFrame::from_integers([0, 0], [1, 0]))?
};
assert_eq!(image.interval_count(), 1);
let row = image.extent().unwrap();
assert_eq!(row.start.compare(row.end)?, Less);
assert_eq!(row.end.compare_integer(6)?, Greater);
assert_eq!(row.end.compare_integer(7)?, Less);
# Ok::<(), cosmos_api::Error>(())
```

`interval(i)` 读取已归并的第 i 个闭区间，`gap(i)` 读取相邻区间间的开间。端点按参数 t 比较，跨结果判断物理先后前须确保帧一致，可用 `image.frame()?.as_frame()` 借原帧投影另一份材料。用 `expression_roots()` 取得分子与正分母的节点编号，按 `0..expression_count()` 读取 `expression(id)`。每个端点各用一套局部编号，根号均取非负实支。

C 端用 `cosmos_v1_project_algebraic` 取得 `COSMOS_KIND_ALGEBRAIC_PROJECTION`，按[代数投影示例](../../include/cosmos/README.md#读取代数投影的高次端点)读取端点和比较参数。

### 代数普通交和内缩结果的完整投影

把两个材料的普通交投到直线上时，共边和孤点也可能独立占用一段或一个位置。下面两个区域在 y=4 nm 上共享一条边，公共面积为空。横向投影仍覆盖 [3,7]，竖向投影只含参数 4。

```rust
use cosmos_api::{AlgebraicRegion, LineProjectionFrame, Region};
use core::cmp::Ordering::Equal;

let left = AlgebraicRegion::offset_region(&Region::rectangle([0, 0], [10, 4])?, 0)?;
let right = Region::rectangle([3, 4], [7, 8])?;
let report = AlgebraicRegion::intersect_ordinary((&left, &right))?;
assert!(report.area().is_empty());
let x = report.project_onto_line(LineProjectionFrame::from_integers([0, 0], [1, 0]))?;
let (_, edge, _) = report.into_parts();
let y = edge.project_onto_line(LineProjectionFrame::from_integers([0, 0], [0, 1]))?;
drop(edge);
let row = x.interval(0).unwrap();
assert_eq!(row.start.compare_integer(3)?, Equal);
assert_eq!(row.end.compare_integer(7)?, Equal);
let point = y.interval(0).unwrap();
assert!(point.is_point);
assert_eq!(point.start.compare_integer(4)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

`AlgebraicOrdinaryIntersection`、`AlgebraicWireIntersection`、`AlgebraicInset`、`ErosionCurves` 和 `ErosionPoints` 均支持相同的三个投影入口。真边界交与线面代数普通交都返回 `AlgebraicWireIntersection`。例如直线穿过圆盘，真边界交只保留两个交点，线面普通交保留整条弦。投影到原直线时，前者保留中间净空。成本中的 `projected_edge_count` 只计实际读取的真边界片和一维曲段，孤点不计为边。

### 凸内缩可行中心的投影

对宽 6 nm、高 2 nm 的矩形，半径为 1 nm 的圆盘仍能放入。全部可行中心组成闭线段，从 (1,1) 到 (5,1)。沿 x 轴占用 [1,5]，沿 y 轴只占用一个位置。

```rust
use cosmos_api::{AlgebraicRegion, LineProjectionFrame, Point, RawPoint32};
use core::cmp::Ordering::Equal;

let p = |x,y| Point::try_from_i32(RawPoint32::new(x,y));
let polygon = [p(0,0)?,p(6,0)?,p(6,2)?,p(0,2)?];
let centers = AlgebraicRegion::inset_convex_polygon_ordinary(&polygon,1)?;
let x = centers.project_onto_line(LineProjectionFrame::from_integers([0,0],[1,0]))?;
let y = centers.project_onto_line(LineProjectionFrame::from_integers([0,0],[0,1]))?;
drop(centers);
let row = x.interval(0).unwrap();
assert_eq!(row.start.compare_integer(1)?, Equal);
assert_eq!(row.end.compare_integer(5)?, Equal);
let row = y.interval(0).unwrap();
assert!(row.is_point);
assert_eq!(row.start.compare_integer(1)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

`ConvexInset`、`AlgebraicPoint` 和 `AlgebraicClosedSegment` 都支持 `project_onto_line`、`project_onto_line_with_cancel` 和 `project_onto_line_with_cost`。实际输入为闭线段时，`projected_edge_count` 始终为 1。空集和独立点均为 0。需要保留唯一中心或线段时，选择普通内缩。正则化内缩只保留二维部分。

### 普通投影转为代数投影

同一条测量轴上，普通区域的投影可以和代数材料一起计算净距。矩形在轴上占用 [8,12]，圆焊盘占用 [−5,5]，两者相距 3 nm。

```rust
use cosmos_api::{ClearanceSupport, LineProjectionFrame, Point, RawPoint32, Region,
                 RoundSupport, union_round_supports};

let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
let strip = Region::rectangle([8, 1], [12, 3])?.project_onto_line(frame)?;
let pad = union_round_supports(&[RoundSupport {
    support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(0, 0))?),
    diameter_nm: 10,
}])?.project_onto_line(frame)?;
let converted = strip.to_algebraic()?;
drop(strip);
assert_eq!(converted.compare_gap_nm(&pad, 3)?, Some(core::cmp::Ordering::Equal));
# Ok::<(), cosmos_api::Error>(())
```

`LineProjection::to_algebraic` 复制原有理帧和全部闭区间的精确参数值。新投影独立持有数据，保留二次根号的正负支、孤点和净空。需要取消或费用信息时使用 `to_algebraic_with_cancel` 或 `to_algebraic_with_cost`。转换不重新读取图元，`projected_edge_count` 为零。两份投影在同一直线上但参数帧不同时，先用 `reframe` 统一帧。

### 代数投影的同线换帧

`AlgebraicProjection::reframe` 在同一条直线上改变锚点、方向和参数单位。两条直线平行但不重合时，换帧会返回 `ContractMismatch`。空集也校验两条直线。选择反向时，各行次序和每一行的左右端点同步反转。

```rust
use cosmos_api::{ClearanceSupport, LineProjectionFrame, Point, RawPoint32,
                 RoundSupport, union_round_supports};
use core::cmp::Ordering::Equal;

let center = Point::try_from_i32(RawPoint32::new(3, 0))?;
let pad = union_round_supports(&[RoundSupport {
    support: ClearanceSupport::Point(center), diameter_nm: 4,
}])?;
let old = pad.project_onto_line(LineProjectionFrame::from_integers([0, 0], [1, 0]))?;
let new = old.reframe(LineProjectionFrame::from_integers([7, 0], [-2, 0]))?;
drop((pad, old));
let span = new.extent().unwrap();
assert_eq!(span.start.compare_integer(1)?, Equal);
assert_eq!(span.end.compare_integer(3)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

例中原横坐标区间为 [1,5]，换帧后的参数区间为 [1,3]，实际占用仍为 4 nm。可借用另一份投影的 `frame()?.as_frame()` 对齐参数，再做交并或间距判定。连续换帧可能增加精确表达式的节点数和有理幅值。可用 `reframe_with_cost` 查看受控峰值与冻结费用，或用 `reframe_with_cancel` 中止。

### 代数投影的同帧并集与交集

两份 `AlgebraicProjection` 可直接取并集 `unite` 和普通交集 `intersect`。锚和方向的四个有理分量须各自相等，即使投影为空。下例中两个半径为 1 nm 的圆盘相距很远，沿 x 轴投影后恰好在一个参数处相接。

```rust
use cosmos_api::{ClearanceSupport, LineProjectionFrame, Point, RawPoint32,
                 RoundSupport, union_round_supports};
use core::cmp::Ordering::Equal;

let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
let project = |x, y| {
    let center = Point::try_from_i32(RawPoint32::new(x, y))?;
    union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(center), diameter_nm: 2,
    }])?.project_onto_line(frame)
};
let left = project(0, 0)?;
let right = project(2, 10)?;
let both = left.intersect(&right)?;
let either = left.unite(&right)?;
drop((left, right));
let contact = both.interval(0).unwrap();
assert!(contact.is_point);
assert_eq!(contact.start.compare_integer(1)?, Equal);
assert_eq!(either.interval_count(), 1);
assert_eq!(either.extent().unwrap().end.compare_integer(3)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

单点交集的占用长度为零，检查是否存在共同参数请用 `is_empty()`。结果可继续取交并或量取总长。两种操作均有 `_with_cancel` 和 `_with_cost` 入口，直接消费已发布投影，成本中的 `projected_edge_count` 为零。

### 代数投影的净距与最短连接段

同帧两份 `AlgebraicProjection` 可用 `compare_gap_nm` 与整纳米限值精确比较，也可用 `closest_span` 取得一条自持的最短闭连接段。若投影相交，连接段为最小公共参数处的单点。若两者分离，连接段的两个端点分别属于两份投影。等长时取参数靠前的一段。

```rust
use cosmos_api::{ClearanceSupport, LineProjectionFrame, Point, RawPoint32,
                 RoundSupport, union_round_supports};
use core::cmp::Ordering::Equal;

let frame = LineProjectionFrame::from_integers([0, 0], [3, 4]);
let project = |x, y| {
    let center = Point::try_from_i32(RawPoint32::new(x, y))?;
    union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(center), diameter_nm: 10,
    }])?.project_onto_line(frame)
};
let left = project(0, 0)?;
let right = project(9, 12)?;
assert_eq!(left.compare_gap_nm(&right, 5)?, Some(Equal));
let span = left.closest_span(&right)?;
drop((left, right));
let pair = span.interval(0).unwrap();
assert_eq!(pair.start.compare_integer(1)?, Equal);
assert_eq!(pair.end.compare_integer(2)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

例中参数差为 1，方向模长为 5 nm，实际净距为 5 nm。只需判定是否满足限值时直接读取比较结果。任一输入为空时，判限返回 `None`，连接段投影为空。先检查 `is_empty()` 再用 `measure_length` 量取净距。两种操作均支持 `_with_cancel` 与 `_with_cost`。

### 代数投影的实际占用总长

`AlgebraicProjection::measure_length(width_bits)` 量取所有占用区间在平面内的总长，返回自持的 `WireLength`。重叠只计一次，不计内部净空。每段参数宽度须乘方向向量的模。以下两个直径为 10 nm 的圆盘在指定方向上的投影相接，方向模长为 5，合并后参数宽度为 4，实际占用为 20 nm。

```rust
use cosmos_api::{ClearanceSupport, LineProjectionFrame, MeasureUnit, Point,
                 RawPoint32, RoundSupport, union_round_supports};

let pads = [(0, 0), (14, 2)].map(|(x, y)| RoundSupport {
    support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x, y)).unwrap()),
    diameter_nm: 10,
});
let length = {
    let region = union_round_supports(&pads)?;
    let image = region.project_onto_line(LineProjectionFrame::from_integers([0, 0], [3, 4]))?;
    assert_eq!(image.interval_count(), 1);
    image.measure_length(24)?
};
let row = length.length()?;
assert!(matches!(row.unit, MeasureUnit::Nanometre));
let unpack = |words: &[u32]| words.iter().rev()
    .fold(0u128, |a, &b| a.checked_mul(1 << 32).unwrap() + u128::from(b));
let expected = 20u128.checked_mul(1u128 << row.fraction_bits).unwrap();
assert!(unpack(row.lower_numerator) <= expected && expected <= unpack(row.upper_numerator));
# Ok::<(), cosmos_api::Error>(())
```

例中的幅值可放进 `u128`。一般结果按 `fraction_bits` 解释两端的全部幅值字。实际总宽度不超过 2^−width_bits nm。可用 `measure_length_with_cancel` 中止，或用 `measure_length_with_cost` 读取受控峰值、闭区间数与细化轮数。

### 普通交的整份投影与点集投影

`OrdinaryIntersection::project_onto_line` 取面积、接触曲段和孤立点的投影并集。`contact_curves()` 和 `isolated_points()` 可以分别调用同名方法。直线参数满足 `Q = O + t d`，输出按 t 递增。不同位置可投到同一个点，相接的区间合并，未被其他区间覆盖的单点以 `is_point` 标出。

```rust
use cosmos_api::{LineProjectionFrame, RawPoint32, Region, create_point_set_i32, intersect_ordinary};

let a = Region::rectangle([0,0], [5,5])?;
let b = Region::rectangle([5,1], [8,4])?;
let contact = intersect_ordinary(&a, &b)?;
let axis = LineProjectionFrame::from_integers([0,0], [1,0]);
let projection = contact.project_onto_line(axis)?;
assert!(projection.interval(0).unwrap().is_point);
let set = create_point_set_i32(&[RawPoint32::new(5,1), RawPoint32::new(5,4)])?;
assert_eq!(axis.project_points(&set)?.interval_count(), 1);
# Ok::<(), cosmos_api::Error>(())
```

`LineProjectionFrame::project_points` 直接投影整纳米点集。上述接口均有 `_with_cancel` 和 `_with_cost` 版本。成本中的 `projected_edge_count` 只计实际参与的闭边。普通交投影另外处理全部孤点，点集投影的边数为零。

### 线线和线面普通交的投影

`WireIntersection::project_onto_line` 同时处理闭曲段和孤点。若只看曲段，可在 `curves()` 上投影。若只看离散交点，用 `LineProjectionFrame::project_wire_points`。三种调用都提供 `_with_cancel` 和 `_with_cost` 版本。

```rust
use cosmos_api::{ContourClosure::Open, DirectedContour, DirectedFragment::Segment, LineProjectionFrame, WireSet};

let a = [Segment { start: [0,2], end: [10,2] }];
let b = [Segment { start: [5,0], end: [5,6] }];
let row = WireSet::from_directed_contours(&[DirectedContour { closure: Open, fragments: &a }])?;
let col = WireSet::from_directed_contours(&[DirectedContour { closure: Open, fragments: &b }])?;
let hit = row.intersect_ordinary(&col)?;
let axis = LineProjectionFrame::from_integers([0,0], [1,0]);
assert!(hit.curves().project_onto_line(axis)?.is_empty());
let whole = hit.project_onto_line(axis)?;
assert!(whole.interval(0).unwrap().is_point);
let points = axis.project_wire_points(hit.isolated_points())?;
assert_eq!(points.interval(0).unwrap().start.center().numerator_limbs(), &[5]);
# Ok::<(), cosmos_api::Error>(())
```

### 单点投影和 C 句柄

`LineProjectionFrame::project_point` 按值接收一个整纳米点并生成一个单点闭区间。可用 `project_point_with_cancel` 和 `project_point_with_cost` 传入取消状态或查询费用。

```rust
use cosmos_api::{LineProjectionFrame, Point, RawPoint32};

let point = Point::try_from_i32(RawPoint32::new(5, 3))?;
let frame = LineProjectionFrame::from_integers([1, 1], [1, 1]);
let projection = frame.project_point(point)?;
let item = projection.interval(0).unwrap();
assert!(item.is_point);
assert_eq!(item.start.center().numerator_limbs(), &[3]);
# Ok::<(), cosmos_api::Error>(())
```

C 接口 [cosmos_v1_project](../../include/cosmos/cosmos_query.h) 接受单点、点集、普通区域、线集、普通区域交和支撑普通交报告，也接受它们拆出的分项。对整份报告投影只借用报告，之后仍可 `cosmos_v1_take_parts`。投影句柄独立拥有参数帧和区间，使用 `cosmos_v1_projection_info`、`cosmos_v1_projection_interval` 按序读取。对代数区域、代数分维报告与对应分项使用 [cosmos_v1_project_algebraic](../../include/cosmos/README.md#读取代数投影的高次端点)，以端点局部表达式读取参数。

### 合并和相交同一方向的占用区间

当两份投影使用相同的锚和方向时，`LineProjection::unite` 返回任一对象占用的参数，`intersect` 返回两者都占用的参数。两段仅在端点相接时，交集保留一个单点。投影有交集仍可能来自平面上互不接触的对象。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let f = LineProjectionFrame::from_integers([0,0], [1,0]);
let lower = Region::rectangle([1,1], [4,3])?.project_onto_line(f)?;
let upper = Region::rectangle([4,8], [7,9])?.project_onto_line(f)?;
assert_eq!(lower.unite(&upper)?.interval_count(), 1);
let common = lower.intersect(&upper)?;
let point = common.interval(0).unwrap();
assert!(point.is_point);
assert_eq!(point.start.center().numerator_limbs(), &[4]);
# Ok::<(), cosmos_api::Error>(())
```

四个规范有理分量必须分别等值，独立持有的帧也可比较。改变锚或方向会改变坐标解释，帧不一致时返回 `ContractMismatch`。两种操作均有 `_with_cancel` 和 `_with_cost` 版本。按区间数线性扫描，不再读取原始几何，成本中的 `projected_edge_count` 为零。

### 在同一直线上改变投影参数

`LineProjection::reframe` 在同一直线上移动锚点、换单位或翻转方向，保持实际点集不变。若两份投影的锚和方向不同，可先显式换到共同的帧，再取参数并集或交集。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let axis = LineProjectionFrame::from_integers([0,0], [1,0]);
let reverse = LineProjectionFrame::from_integers([10,0], [-2,0]);
let image = Region::rectangle([2,1], [6,4])?.project_onto_line(axis)?;
let converted = image.reframe(reverse)?;
let span = converted.interval(0).unwrap();
assert_eq!(span.start.center().numerator_limbs(), &[2]);
assert_eq!(span.end.center().numerator_limbs(), &[4]);
# Ok::<(), cosmos_api::Error>(())
```

上例中原参数 `[2,6]` 改为 `[2,4]`，对应的横坐标仍是 `[2,6]`。若两条直线不同，包括平行但位置不同，返回 `ContractMismatch`。空集也校验直线。可取消或带费用的版本为 `reframe_with_cancel` 和 `reframe_with_cost`。

### 投影实际占用的总长

`LineProjection::measure_length(width_bits)` 量取所有闭区间在平面中的占用总长，返回自持的 `WireLength`。重叠处只计一次，间隙和单点都贡献零。即使方向向量长度不同，换帧前后的结果也包围同一真值。区间宽度至多为 2^−width_bits 纳米。可用 `measure_length_with_cancel` 中止，或用 `measure_length_with_cost` 同时取得成本，`edge_count` 按投影区间数计，包含单点。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let f = LineProjectionFrame::from_integers([5, 1], [-2, 0]);
let a = Region::rectangle([0, 0], [4, 2]).unwrap().project_onto_line(f).unwrap();
let b = Region::rectangle([7, 3], [10, 5]).unwrap().project_onto_line(f).unwrap();
let length = a.unite(&b).unwrap().measure_length(32).unwrap();
let interval = length.length().unwrap();
let read = |w: &[u32]| w.iter().rev().fold(0u128, |a, &b| (a << 32) + u128::from(b));
let seven = 7u128 << interval.fraction_bits;
assert_eq!(read(interval.lower_numerator), seven);
assert_eq!(read(interval.upper_numerator), seven);
```

这里两段占用分别为 4 和 3 纳米。C 可把投影句柄直接传给 `cosmos_v1_measure`，再用 `COSMOS_NANOMETRE` 读取。原几何、投影和量测结果分别持有，取得量测后可以释放投影。

### 精确比较投影最小间距与整纳米限值

`compare_gap_nm(&other, limit_nm)` 在同一参数帧下比较两份占用之间的最小欧氏距离与 `u64` 纳米限值。可用 `compare_gap_nm_with_cancel` 或 `compare_gap_nm_with_cost`。结果只涉及一维占用。投影相接时最小间距为零，原平面几何仍可能彼此分离。任一为空时无最近对，返回 `None`。帧不同须先在同一直线上显式换帧。

```rust
use core::cmp::Ordering;
use cosmos_api::{LineProjectionFrame, Region};

let axis = LineProjectionFrame::from_integers([1, 6], [-2, 0]);
let left = Region::rectangle([0, 1], [4, 2]).unwrap().project_onto_line(axis).unwrap();
let right = Region::rectangle([7, 8], [10, 9]).unwrap().project_onto_line(axis).unwrap();
assert_eq!(left.compare_gap_nm(&right, 3).unwrap(), Some(Ordering::Equal));
assert_eq!(left.compare_gap_nm(&right, 4).unwrap(), Some(Ordering::Less));
```

### 定位并量取投影之间的最短连接段

`a.closest_span(&b)` 返回同一帧中连接两份投影的最短闭段。两份输入有交时得到最早公共参数处的单点，分离时两个端点分别属于一侧，连接段内部是空隙。有多个同长选择时取参数最靠前的一段，反转方向可改变并列选择。交换输入不改变结果。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let axis = LineProjectionFrame::from_integers([0, 0], [2, 0]);
let a = Region::rectangle([0, 0], [4, 2]).unwrap().project_onto_line(axis).unwrap();
let b = Region::rectangle([10, 5], [12, 8]).unwrap().project_onto_line(axis).unwrap();
let span = a.closest_span(&b).unwrap();
drop((a, b));
assert!(!span.is_empty());
let row = span.interval(0).unwrap();
assert_eq!(row.start.center().numerator_limbs(), [2]);
assert_eq!(row.end.center().numerator_limbs(), [5]);
let gap = span.measure_length(24).unwrap();
let q = gap.length().unwrap();
let read = |w: &[u32]| w.iter().rev().fold(0u128, |a, &v| (a << 32) + u128::from(v));
assert_eq!(read(q.lower_numerator), 6u128 << q.fraction_bits);
assert_eq!(read(q.upper_numerator), 6u128 << q.fraction_bits);
```

任一输入为空时，连接段投影也为空，没有最近对。先检查 `is_empty()` 再量测距离。可用 `closest_span_with_cancel` 或 `closest_span_with_cost`。帧不一致时先在同一直线上显式换帧。

### 读取外包范围和内部净空

`extent()` 给出整份投影的最小闭包围区间。用 `gap_count()` 和 `gap(i)` 从小到大读取范围内未占用的极大开区间，编号从 0 开始。两端不属于净空。端点从投影借出，单次读取只访问至多两条记录。空集没有外包，越界的净空编号返回 `None`。

```rust
use cosmos_api::{LineProjectionFrame, Region};

let axis = LineProjectionFrame::from_integers([0, 0], [1, 0]);
let a = Region::rectangle([1, 0], [4, 2]).unwrap().project_onto_line(axis).unwrap();
let b = Region::rectangle([7, 3], [9, 5]).unwrap().project_onto_line(axis).unwrap();
let occupied = a.unite(&b).unwrap();
let extent = occupied.extent().unwrap();
assert_eq!(extent.start.center().numerator_limbs(), [1]);
assert_eq!(extent.end.center().numerator_limbs(), [9]);
assert_eq!(occupied.gap_count(), 1);
let gap = occupied.gap(0).unwrap();
assert_eq!(gap.start.center().numerator_limbs(), [4]);
assert_eq!(gap.end.center().numerator_limbs(), [7]);
```

本例的外包范围为 [1, 9]，内部净空为 (4, 7)，两段实际占用共 5 nm。任一独立点也会把它所在的净空分成两段。一般帧下端点数值是参数，换算实际长度须乘以方向向量的模。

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

### 代数区域和接触曲段

`AlgebraicRegion::measure` 直接计算代数材料的面积和全部边界长。混合覆盖、布尔、外扩和内缩的结果都可以作为输入。`AlgebraicContactCurves::measure_length` 计算交集或内缩余曲的总长。接触曲段和面边界是不同的测量对象，端点或孤点不增加长度。

```rust
use cosmos_api::{AlgebraicRegion, MeasureUnit, Region, intersect_region_boundaries};

let pad = Region::rectangle([0, 0], [100, 60])?;
let coat = AlgebraicRegion::offset_region(&pad, 3)?;
let material = coat.measure(32)?;
assert_eq!(material.area()?.unit, MeasureUnit::SquareNanometre);
assert_eq!(material.boundary_length()?.unit, MeasureUnit::Nanometre);

let contacts = intersect_region_boundaries(&pad, &coat)?;
let shared = contacts.curves().measure_length(32)?;
assert!(shared.length()?.upper_numerator.is_empty());
# Ok::<(), cosmos_api::Error>(())
```

`measure_with_cancel`、`measure_length_with_cancel` 接受取消令牌。`measure_with_cost`、`measure_length_with_cost` 同时返回工作集和精度轮数。代数输入按实际片逐一积分，`full_circle_walk_count` 记录采用整圆合算的次数，在这两个入口为零。

### 普通交的接触长度

`ContactCurves::measure_length(k)` 累计两个普通区域交集中独立于二维交的曲段长度。两块材料仅共用一条边时，返回这条边的长度。仅有孤点或整个交集已包含在二维部分时，返回精确零。面积部分的周长可从 `area().measure(k)` 单独读取。

```rust
use cosmos_api::{MeasureUnit, Region, intersect_ordinary};

let left = Region::rectangle([0, 0], [5, 6])?;
let right = Region::rectangle([5, 0], [12, 6])?;
let contact = intersect_ordinary(&left, &right)?;
let measure = contact.contact_curves().measure_length(32)?;
drop(contact);
let value = measure.length()?;
assert_eq!(value.unit, MeasureUnit::Nanometre);
assert_eq!(value.lower_numerator, value.upper_numerator);
let n = value.lower_numerator.iter().rev().fold(0u128, |n, &w| (n << 32) | u128::from(w));
assert_eq!(n, 6u128 << value.fraction_bits);
# Ok::<(), cosmos_api::Error>(())
```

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

#### 直接量测普通交与分维结果

`OrdinaryIntersection` 同时考虑两区域交出的面积、接触曲段和孤点。`WireIntersection` 同时考虑线面交出的曲段和孤点。若只关心其中一部分，可单独传入 `Curves` 或 `IsolatedPoints`，也可传入内缩的同类结果。闭曲段集不填充内部。空分项单独量测时结果为 `None`。

```rust
use cosmos_api::{AlgebraicDistanceGeometry as G, AlgebraicRegion, DistanceGeometry, Point,
    RawPoint32, Region, nearest_algebraic_points};
use core::cmp::Ordering::Equal;

let a = AlgebraicRegion::offset_region(&Region::rectangle([0, 0], [8, 4])?, 0)?;
let b = Region::rectangle([2, 4], [6, 7])?;
let common = AlgebraicRegion::intersect_ordinary((&a, &b))?;
assert!(common.area().is_empty());
let p = DistanceGeometry::Point(Point::try_from_i32(RawPoint32::new(4, 6))?);
let pair = nearest_algebraic_points(G::OrdinaryIntersection(&common), p.into())?.unwrap();
drop(common);
assert_eq!(pair.distance_nm().compare_integer_nm(2)?, Equal);
assert_eq!(pair.left()[1].compare_integer(4)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

#### 点集与普通交之间的净距

可将 `&PointSet`、`&OrdinaryIntersection`、`&WireIntersection` 和它们的几何分项用 `.into()` 传入任意一侧。代数普通交、代数线面交和各自的分项也有同样的转换。借用整份交集时，面积、闭曲段或孤点都可能决定最近点。借用点集时，每个去重后的点都参与，包括不接触边界但落在材料内部的点。

```rust
use cosmos_api::{RawPoint32, Region, create_point_set_i32, intersect_ordinary, nearest_algebraic_points};
use core::cmp::Ordering::Equal;

let left = Region::rectangle([0, 0], [8, 4])?;
let right = Region::rectangle([2, 4], [6, 7])?;
let shared = intersect_ordinary(&left, &right)?;
let sites = create_point_set_i32(&[RawPoint32::new(-10, 4), RawPoint32::new(4, 6)])?;
let pair = nearest_algebraic_points((&sites).into(), (&shared).into())?.unwrap();
assert_eq!(pair.distance_nm().compare_integer_nm(2)?, Equal);
assert_eq!(pair.right()[0].compare_integer(4)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

#### 量到外壳、孔壁和岛的最近距离

使用 `AlgebraicDistanceGeometry::Boundary` 选择 `Region` 或 `AlgebraicRegion` 的全部真实边界。两侧可以分别选择边界或整个闭材料。下面的线段完全在矩形内，到材料的距离为零，到右边界的距离为 2 纳米。

```rust
use cosmos_api::{AlgebraicDistanceGeometry as G, ContourClosure::Open, DirectedContour,
    DirectedFragment::Segment, DistanceGeometry as D, Region, WireSet, nearest_algebraic_points};
use core::cmp::Ordering::Equal;

let r = Region::rectangle([0, 0], [12, 10])?;
let path = [Segment { start: [5, 5], end: [10, 5] }];
let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &path, closure: Open }])?;
let line = D::Wire(&wire).into();
let area = nearest_algebraic_points(line, D::Region(&r).into())?.unwrap();
let wall = nearest_algebraic_points(line, G::Boundary((&r).into()))?.unwrap();
assert_eq!(area.distance_nm().compare_integer_nm(0)?, Equal);
assert_eq!(wall.distance_nm().compare_integer_nm(2)?, Equal);
assert_eq!(wall.right()[0].compare_integer(12)?, Equal);
# Ok::<(), cosmos_api::Error>(())
```

闭合的边界只包含真实边和端点。两层互不相交的嵌套边界之间可以有正距。任一侧为空时返回 `None`，非空时返回一组有序最近点。普通整纳米点查询若需要全部并列最近点或最近弧，可用 `Region::nearest_boundary`。

## 区域结果读取

已在同一工作区通过库内入口取得 `PublishedRegion` 的调用者可用 `Region::from(published)` 接管它。原发布载荷直接移交，线段、解析圆弧、孔与精确坐标均可参加四种具名运算。

使用 `point`、`edge`、`walk` 和 `component` 借出当前结果的精确数据。分量 0 为无界外部，孔分量可查询以它为右邻的边号。编号仅在同一结果内有意义。

### 已发布材料有几块、几个孔

`region_connectivity` 接受 `&Region` 或 `&AlgebraicRegion`。两个只在一点相切的圆盘有两个内部分量，但合起来是一块闭材料。孔是平面补集的有界连通分量。把孤岛放进孔中可以增加材料块数，孔的数量仍可保持不变。

```rust
use cosmos_api::{ClearanceSupport, Point, RawPoint32, RoundSupport, region_connectivity,
    union_round_supports};

let pad = |x| -> cosmos_api::Result<RoundSupport> {
    let center = Point::try_from_i32(RawPoint32::new(x, 0))?;
    Ok(RoundSupport { support: ClearanceSupport::Point(center), diameter_nm: 600_000 })
};
let copper = union_round_supports(&[pad(0)?, pad(600_000)?])?;
let groups = region_connectivity(&copper)?;
assert_eq!(groups.interior_count(), 2);
assert_eq!(groups.closed_count(), 1);
assert_eq!(groups.hole_count(), 0);
for i in 0..copper.boundary_piece_count() {
    let side = groups.piece(i).unwrap();
    assert_eq!(side.closed, 0);
    assert_eq!(side.complement, 0);
}
# Ok::<(), cosmos_api::Error>(())
```

查询结果借用原输入。`piece(i)` 对应普通区域的第 i 条边或代数区域的第 i 个边界片，越界返回 `None`。沿有向边，`interior` 是左侧内部分量，`complement` 是右侧补集分量，`closed` 是边所在的闭材料分量。同一条游走的右邻可随边改变。

三列编号按本次输入边序首次出现分别分配。内部和闭材料从 0 开始，补集的 0 固定为无界外部，孔从 1 开始。只在同一查询、同一列内比较编号。需要取消时使用 `region_connectivity_with_cancel`。几何接触是否满足电气连接要求仍由工艺规则决定。

### 提取材料或填孔

对 `region_connectivity` 返回的查询调用 `select`，一次可选择多个分量。结果是独立的 `AlgebraicRegion`，可直接用于后续布尔或普通交。

| RegionSelection 请求 | 结果 |
|---|---|
| `Interiors(&[...])` | 所选内部分量闭包的并，可分开仅在点上接触的材料 |
| `Closed(&[...])` | 所选闭材料分量的并，保留分量内的点接触 |
| `Holes(&[...])` | 所选孔的闭包之并，孔中的材料岛不属于孔的内部 |
| `FillHoles(&[...])` | 保留原材料并填入所选孔 |
| `FillAllHoles` | 填入全部有界补集分量 |

```rust
use cosmos_api::{Region, RegionSelection, difference, region_connectivity, relate_regions, unite};

let outer = Region::rectangle([0, 0], [40, 40])?;
let cut = Region::rectangle([5, 5], [35, 35])?;
let island = Region::rectangle([12, 12], [28, 28])?;
let material = unite(&difference(&outer, &cut)?, &island)?;
let index = region_connectivity(&material)?;
let hole = index.select(RegionSelection::Holes(&[1]))?;
assert_eq!(hole.boundary_walk_count(), 2);
let filled = index.select(RegionSelection::FillHoles(&[1]))?;
assert!(relate_regions(&filled, &outer)?.same_set());
# Ok::<(), cosmos_api::Error>(())
```

列表中的编号属于当前查询的相应列。重复选择与顺序不影响集合。空列表提取得到空集，空列表填孔保持原集合。孔号 0 是无界外部，传入时返回 `ContractMismatch`。其他越界编号返回 `ResultIndexOutOfRange`，`input_index` 指向列表中第一个非法位置。取消版为 `select_with_cancel`。

### 一批点分别落在哪块材料或哪个孔

`RegionConnectivity::locate_batch` 按输入顺序报告每个 P0 点的归属。可用 `locate_batch_with_cancel` 取消。释放点切片后仍可读取结果，分量编号与创建它的查询保持绑定。

要在原区域释放后继续读取结果，用 `locate_region_components(region, points)` 或 `locate_region_components_with_cancel`。`RegionLocationReport::get` 按原序返回点位，边界点可沿命中片号调用 `piece` 查每片归属。`is_empty` 仅指点批为空，分量数和逐片目录仍可读取。报告独立持有本次分量和点位，不保留原几何或坐标。局部编号仅供本报告内查询。需要选区时在同一 `RegionConnectivity` 上完成定位与选择。

从点直接选区时使用 `select_region_at_points` 或可取消版 `select_region_at_points_with_cancel`。`RegionSeedSelection::Interiors` 取严格内点所在开分量的闭包，`Closed` 还允许边界点。`Holes` 取有界孔的闭包，`FillHoles` 保留材料并填入所选孔，二者都要求点在有界孔内部。空提取给出空集，空指定填孔保持原集合，`FillAllHoles` 全填且无点。定位后首个不适用位置返回 `ContractMismatch` 和原序号。返回的代数区域独立于原输入。[用例](tests/seed_selection.rs)对照相切孔、孔中岛和点接触。

```rust
use cosmos_api::{Point, RawPoint32, Region, RegionComponentLocation, difference,
    region_connectivity};

let frame = difference(&Region::rectangle([0,0], [20,20])?,
                       &Region::rectangle([5,5], [15,15])?)?;
let query = region_connectivity(&frame)?;
let point = |x| Point::try_from_i32(RawPoint32::new(x,10));
let hits = query.locate_batch(&[point(1)?, point(10)?, point(20)?, point(22)?])?;
assert_eq!(hits.get(0), Some(RegionComponentLocation::Interior { interior: 0, closed: 0 }));
assert_eq!(hits.get(1), Some(RegionComponentLocation::Complement { complement: 1 }));
let Some(RegionComponentLocation::Boundary { closed, pieces }) = hits.get(2) else {
    panic!("外框右侧应在边界上");
};
assert_eq!(closed, 0);
assert_eq!(query.piece(pieces[0] as usize).unwrap().complement, 0);
assert_eq!(hits.get(3), Some(RegionComponentLocation::Complement { complement: 0 }));
# Ok::<(), cosmos_api::Error>(())
```

命中边界时，`pieces` 列出全部相接的原有向边号。一个顶点可以连接多条边，还可能同时邻接几个内部分量或孔。可按边号回查各边两侧。辅助细分不会让同一条边重复出现。

### 检查整批圆孔是否被材料包覆

`RegionConnectivity::classify_disks` 直接比较闭圆盘与普通或代数材料的真边界，包含孔壁。结果按原位置保留重复项。用 `get(i)` 查整盘，用 `center(i)` 查圆心的分量、孔或命中边。两项越界均返回 `None`。结果借用本次连通查询，可先释放输入数组。可取消的入口是 `classify_disks_with_cancel`。

| `DiskPlacement` | 判定 |
|---|---|
| `StrictlyInside` | 整个闭盘都在开材料内 |
| `CoveredWithContact` | 整盘被包覆，圆周触及材料边界，含与外轮廓完全重合 |
| `Straddles` | 盘内既有开材料又有开外部，含盘内完整吞入小孔或小岛 |
| `Touches` | 有公共点，无共同内部，含与孔壁完全重合 |
| `Disjoint` | 正直径闭盘与材料分离 |
| `Empty` | 零直径，圆心仍可查 |

在钻孔前的材料上检查孔周余量时，将正直径增加两倍目标余量，并检查算术是否溢出。若要求余量至少达到给定值，前两类都满足。若要求严格超过该值，只有第一类满足。奇数直径按半纳米半径精确比较。

```rust
use cosmos_api::{Disk, DiskPlacement::*, Point, RawPoint32, Region, region_connectivity};

let copper = Region::rectangle([0,0], [600_000,600_000])?;
let query = region_connectivity(&copper)?;
let hole = Disk {
    center: Point::try_from_i32(RawPoint32::new(300_000,300_000))?,
    diameter_nm: 300_000,
};
let margin_nm = 150_000u32;
let added = margin_nm.checked_mul(2).expect("余量超出范围");
let diameter_nm = hole.diameter_nm.checked_add(added).expect("直径超出范围");
let rows = query.classify_disks(&[hole, Disk { diameter_nm, ..hole }])?;
assert_eq!(rows.get(0), Some(StrictlyInside));
assert_eq!(rows.get(1), Some(CoveredWithContact));
assert_eq!(rows.center(0), rows.center(1));
# Ok::<(), cosmos_api::Error>(())
```

### 查圆盘触及哪些边

在同一连通查询上调用 `trace_disks`，用 `placements()` 读取整盘判定和圆心位置。对第 `q` 个盘，`hit_count(q)` 给出命中原边数，`hit(q, k)` 按原边号递增返回第 `k` 项。未命中、零直径和空材料的行长为零。越界返回 `None`。可取消版是 `trace_disks_with_cancel`。

`piece` 对应普通区域的 `edge` 或代数区域的 `boundary_piece`。`components` 给出边两侧的分量归属。`enters_interior` 为真表示这条闭边至少有一点进入开盘，为假表示只接触圆周，包含同圆重合。共同端点处的不同原边分别列出。同一条原边即使多处命中也只出现一次。

```rust
use cosmos_api::{Disk, DiskPlacement, Point, RawPoint32, Region, region_connectivity};

let material = Region::rectangle([0,0], [10,10])?;
let query = region_connectivity(&material)?;
let probe = Disk { center: Point::try_from_i32(RawPoint32::new(3,5))?, diameter_nm: 10 };
let trace = query.trace_disks(&[probe])?;
assert_eq!(trace.placements().get(0), Some(DiskPlacement::Straddles));
assert_eq!(trace.hit_count(0), Some(3));
let entered = (0..3).filter(|&k| trace.hit(0,k).unwrap().enters_interior).count();
assert_eq!(entered, 1); // 左边进入盘内，上下两边各接触一次。
# Ok::<(), cosmos_api::Error>(())
```

### 批量量测圆盘到真边界的间距

`RegionConnectivity::disk_boundary_gaps(&disks, limit_nm)` 给出闭圆盘到材料真边界的最小距离，包含孔壁。严格包覆时，它等于仍能保持整盘包覆的最大径向外扩量。盘在材料外且与材料分离时，它是外侧间隙。相触或跨界的距离都是零，需结合 `placements().get(i)` 判断盘的位置。这个距离不能表示跨界有多深。

`get(i)` 按输入原序返回四种 `DiskBoundaryGap` 之一，越界返回 `None`。限值只用于搜索和报告，不改变几何。可取消入口为 `disk_boundary_gaps_with_cancel`。

| 结果 | 间距 δ（纳米） |
|---|---|
| `NoPair` | 空材料或零直径，无可量测点对 |
| `ExactNm(m)` | δ = m，含恰等于上限 |
| `BetweenNm { lower_nm: m }` | m < δ < m + 1 |
| `BeyondLimit` | δ 严格大于本次 `limit_nm()` |

```rust
use cosmos_api::{Disk, DiskBoundaryGap::*, Point, RawPoint32, Region, region_connectivity};

let pad = Region::rectangle([0,0], [600_000,600_000])?;
let query = region_connectivity(&pad)?;
let center = Point::try_from_i32(RawPoint32::new(300_000,300_000))?;
let holes = [300_000, 300_001, 299_999].map(|diameter_nm| Disk { center, diameter_nm });
let gaps = query.disk_boundary_gaps(&holes, 150_000)?;
assert_eq!(gaps.get(0), Some(ExactNm(150_000)));
assert_eq!(gaps.get(1), Some(BetweenNm { lower_nm: 149_999 }));
assert_eq!(gaps.get(2), Some(BeyondLimit));
# Ok::<(), cosmos_api::Error>(())
```

### 检查圆端直槽与直走线

`RegionConnectivity::classify_round_segments` 按原序判定整条圆端材料。每个 `RoundSegment` 由两个中心端点和整纳米直径定义。正直径的零长段是闭圆盘，零直径为空。结果的 `start(i)`、`end(i)` 分别报告中心段原始两端的位置。反转后整段的分类不变，两端归属交换。

`RoundSegmentPlacement` 的六种取值与前述整盘判定一致。两端都在铜内时，中部仍可能越过孔或缝。`trace_round_segments` 一并提供 `placements()` 和命中表。用 `hit_count(i)`、`hit(i,k)` 查询相遇的全部目标原边及两侧分量。`enters_interior` 表示这条边至少有一点进入圆端材料的开内部。交点处的不同原边分别列出，同一原号只列一次。两个入口都有 `_with_cancel` 版本。

```rust
use cosmos_api::{Point, RawPoint32, Region, RoundSegment, RoundSegmentPlacement, difference,
    region_connectivity};

let board = Region::rectangle([-20,-20], [20,20])?;
let hole = Region::rectangle([-3,-4], [3,4])?;
let frame = difference(&board, &hole)?;
let query = region_connectivity(&frame)?;
let at = |x| Point::try_from_i32(RawPoint32::new(x,5));
let slot = RoundSegment { center: [at(-10)?, at(10)?], diameter_nm: 4 };
let trace = query.trace_round_segments(&[slot])?;
assert_eq!(trace.placements().get(0), Some(RoundSegmentPlacement::Straddles));
assert_eq!(trace.hit_count(0), Some(3));
for k in 0..3 {
    let hit = trace.hit(0,k).unwrap();
    assert!(hit.enters_interior);
    assert_eq!(hit.components.complement, 1);
}
# Ok::<(), cosmos_api::Error>(())
```

### 量测直槽或走线到真边界的间距

`RegionConnectivity::round_segment_boundary_gaps` 按每条圆端材料的完整闭形状量测，含两端和中部。严格包覆时，间距给出还能增加的半径。若要换成可增加的直径，需乘以二。分离时读到的是外侧间隙。相触或跨界均报告零距离，用 `placements()` 区分。原始首尾中心点的归属保持不变。

`BoundaryGap` 和 `DiskBoundaryGap` 是同一类型。四种输出沿用圆盘的整数纳米合同，零长正宽段与圆盘一致。可取消版是 `round_segment_boundary_gaps_with_cancel`。

```rust
use cosmos_api::{BoundaryGap, Point, RawPoint32, Region, RoundSegment, region_connectivity};

let board = Region::rectangle([0,0], [1_000_000,1_000_000])?;
let query = region_connectivity(&board)?;
let p = |x| Point::try_from_i32(RawPoint32::new(x,200_000));
let slot = RoundSegment { center: [p(300_000)?, p(700_000)?], diameter_nm: 100_000 };
let report = query.round_segment_boundary_gaps(&[slot], 150_000)?;
assert_eq!(report.get(0), Some(BoundaryGap::ExactNm(150_000)));
# Ok::<(), cosmos_api::Error>(())
```

### 查询异宽点、直段、圆弧和整圆

对同一份 `RegionConnectivity`，可以直接按原序查询不同直径的 `RoundSupport`。每一项单独判断，保留重复项。正直径表示闭支撑沿途扫过的闭圆盘。弧保留方向和完整扫角，整圆沿圆周加宽，内孔在加宽半径达到原半径时消失。零直径表示空材料，支撑仍须有效。

| 查询 | 返回内容 |
|---|---|
| `classify_round_supports` | `RegionRoundSupportPlacements` 逐项给出分类和参考点的真实归属 |
| `trace_round_supports` | `RegionRoundSupportTrace` 在分类之外列出相遇的原边、两侧分量和进入标记 |
| `round_support_boundary_gaps` | `RegionRoundSupportGaps` 在分类之外给出到全部真边界的有界径向间距 |

结果类型沿用圆端直段的读取方法。点的 `start` 和 `end` 都取该点，整圆都取 `through`。其余支撑取实际有向端点。分类用 `RoundSupportPlacement`，真边命中用 `RoundSupportBoundaryHit`，间距用 `BoundaryGap`。三项均有 `_with_cancel` 版本。无效支撑按输入次序报告首错。索引只对本次连通查询有效。

```rust
use cosmos_api::{BoundaryGap, ClearanceSupport, Disk, Point, RawPoint32, RoundSupport,
    RoundSupportPlacement, region_connectivity, union_disks};

let center = Point::try_from_i32(RawPoint32::new(0,0))?;
let through = Point::try_from_i32(RawPoint32::new(10,0))?;
let pad = union_disks(&[Disk { center, diameter_nm: 6 }])?;
let c = region_connectivity(&pad)?;
let ring = RoundSupport { support: ClearanceSupport::Circle { center, through }, diameter_nm: 2 };
let report = c.round_support_boundary_gaps(&[ring], 6)?;
// 焊盘半径为 3，圆环内半径为 9。
assert_eq!(report.placements().get(0), Some(RoundSupportPlacement::Disjoint));
assert_eq!(report.get(0), Some(BoundaryGap::ExactNm(6)));
# Ok::<(), cosmos_api::Error>(())
```

### 找出限距内的每条板边、孔壁或铜边

`RegionConnectivity::round_support_boundary_clearances` 接受 `RoundSupport` 数组和含等号的纳米限值。它逐项返回闭材料到各条目标真边的最小间距。可取消版本为 `round_support_boundary_clearances_with_cancel`。

`RegionRoundSupportClearances::placements()` 保留原始宽度的分类和参考点归属。`hit_count(i)` 是第 i 项命中的原边数。`hit(i,k)` 按原边号递增返回 `RoundSupportBoundaryClearance`，包含原边号、两侧分量、`gap` 及 `enters_interior`。一个公共顶点可能属于多条边，同一原边只出现一次。零直径、空目标或每条边都严格超限时，这一行为空。限值零时，原号和进入标记与 `trace_round_supports` 一致。

间距为零时，用进入标记区分接触和侵入。正间距给出整数确值或相邻整数之间的严格开区间。同一区间内的两条边可能有不同的真实间距。只需每项整体最小间距时，可用 `round_support_boundary_gaps`。

`trace_round_boundary(region, items, limit_nm)` 或 `trace_round_boundary_with_cancel` 一次建立连通目录并返回独立的 `RoundBoundaryReport`。`placement`、`start`、`end` 按支撑原序读取，`hit_count`、`hit` 给出该项附近的原片，`piece` 可查该片所属开材料、闭材料与右侧补集。原区域和输入切片可释放。若需坐标，须自行保留原区域。空批仍可读取目标分量与片目录。[示例与对照](tests/round_boundary_report.rs)包括孔内岛、相切圆周与零径角点。

```rust
use cosmos_api::{BoundaryGap, ClearanceSupport, Point, RawPoint32, Region, RoundSupport, region_connectivity};

let board = Region::rectangle([0,0], [20,20])?;
let c = region_connectivity(&board)?;
let center = Point::try_from_i32(RawPoint32::new(4,10))?;
let pad = RoundSupport { support: ClearanceSupport::Point(center), diameter_nm: 2 };
let near = c.round_support_boundary_clearances(&[pad], 9)?;
// 左边距 3，上下各距 9，右边距 15。
assert_eq!(near.hit_count(0), Some(3));
let equal = (0..3).filter(|&k| near.hit(0,k).unwrap().gap == BoundaryGap::ExactNm(9)).count();
assert_eq!(equal, 2);
# Ok::<(), cosmos_api::Error>(())
```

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

## 代数区域的普通交

两份铜形即使没有重叠面积，也可能共边或只在一点相切。用 `AlgebraicRegion::intersect_ordinary` 取得普通交，操作数与代数区域的二维正则布尔相同。两侧都是普通 `Region` 时使用自由函数 `intersect_ordinary`。

| 读取方法 | 返回内容 |
|---|---|
| `area()` | 共同开面的闭包，与 `AlgebraicRegion::intersect` 的面积结果相同 |
| `contact_curves()` | 面积以外的公共开曲段及其闭端点。直段按端点字典序递增，圆弧按逆时针读取。排列事件和象限分割可使同一条接触曲线分成多片 |
| `isolated_points()` | 面积与所有曲段之外的公共点，按横、纵坐标的精确字典序排列 |

`dimension()` 只给最高维，低维部分仍可同时存在。下面两条圆端走线共用一条直边，其纵坐标为 1.5 nm。

```rust
use cosmos_api::{
    AlgebraicRegion, ClearanceSupport, DirectedFragment, RegionIntersectionDimension,
    RoundSupport, union_round_supports,
};

let trace = |y, diameter_nm| union_round_supports(&[RoundSupport {
    support: ClearanceSupport::Fragment(DirectedFragment::Segment {
        start: [0, y], end: [10, y],
    }),
    diameter_nm,
}]);
let a = trace(0, 3)?;
let b = trace(4, 5)?;
let common = AlgebraicRegion::intersect_ordinary((&a, &b))?;
drop((a, b));
assert_eq!(common.dimension(), RegionIntersectionDimension::Curve);
let (area, curves, points) = common.into_parts();
assert!(area.is_empty() && points.is_empty());
assert_eq!(curves.len(), 1);
assert!(curves.piece(0).is_some());
# Ok::<(), cosmos_api::Error>(())
```

三部分可单独持有。曲段和点的精确数值视图借用各自的所有者。`intersect_ordinary_with_cancel` 在最终交付前观察取消，失败时不返回部分结果。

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

## 异宽线弧材料的整批并集

`union_round_supports` 把一批圆焊盘、圆端直段、圆弧和整圆周按各自的直径加宽，返回一份可继续参与布尔的 `AlgebraicRegion`。共用端点的走线各自保留端盘。整圆周加宽后，若线宽小于圆的直径，圆心附近仍有孔。奇数直径使用精确的半纳米半径。零直径不贡献材料，支撑仍按输入次序校验。空输入及全零输入得到空区域。`union_round_supports_with_cancel` 支持取消。

```rust
use cosmos_api::{
    AlgebraicPointLocation, ClearanceSupport, DirectedFragment, Point, RawPoint32, RoundSupport,
    union_round_supports,
};

let pad = Point::try_from_i32(RawPoint32::new(0, 0))?;
let copper = union_round_supports(&[
    RoundSupport { support: ClearanceSupport::Point(pad), diameter_nm: 600_000 },
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: [0, 0], end: [1_000_000, 0],
        }),
        diameter_nm: 150_001,
    },
])?;
let probe = Point::try_from_i32(RawPoint32::new(0, 200_000))?;
assert_eq!(copper.locate(probe)?, AlgebraicPointLocation::Interior);
# Ok::<(), cosmos_api::Error>(())
```

原始输入释放后仍可读取解析边界和定位。若只需要按原号查询接触或分组，可直接使用 [普通交](#哪些材料相交普通交的最高维是多少)或[内部连通分量](#材料并集的内部连通分量)，省去整批造面。纯圆盘批次需要普通 `Region` 时可使用 [异径圆盘并集](#异径圆盘并集)。

### 追溯并集边界的原始图元

`trace_round_union` 返回 `RoundUnionTrace`。先用 `boundary_piece_view(i)` 或 `boundary_piece_topology(i)` 读取规范边，再用 `span_count(i)` 和 `span(i, j)` 按材料在左的方向读取该边上的解析子片。子片的 `sources` 是覆盖整段开部的原始输入下标，按升序排列。重复输入各有自己的原号。只在一个端点相切或完全被遮盖的图元不会因此成为该段来源。

```rust
use cosmos_api::{AlgebraicBoundaryPieceView, ClearanceSupport, DirectedFragment, RoundSupport,
    trace_round_union};

let line = |x, u| RoundSupport {
    support: ClearanceSupport::Fragment(DirectedFragment::Segment {
        start: [x, 0], end: [u, 0],
    }),
    diameter_nm: 4,
};
let result = trace_round_union(&[line(0, 10), line(4, 14)])?;
let mut shared = 0;
for i in 0..result.boundary_piece_count() {
    if let Some(AlgebraicBoundaryPieceView::Segment(_)) = result.boundary_piece_view(i) {
        let middle = result.span(i, 1).unwrap();
        assert_eq!(middle.sources, &[0, 1]);
        shared += 1;
    }
}
assert_eq!(shared, 2);
let region = result.into_region();
assert!(!region.is_empty());
# Ok::<(), cosmos_api::Error>(())
```

切点可来自局部构造，连续子片允许有相同来源。片号和片内子片号均从零开始，越界返回 `None`。原始输入可在返回后释放。`into_region()` 保留完整并集并释放目录。可取消版本为 `trace_round_union_with_cancel`。

## 两批异宽材料的布尔运算与普通交

左、右各给出一批 `RoundSupport`，同批的重叠材料先按集合并解释。用 `boolean_round_supports` 取二维正则并、交、左减右或对称差。用 `intersect_round_supports_ordinary` 取得两批普通交的面积、余线和孤点。每次调用只构造一次共同排列。检查共边时，局部块可以把一条接触线分成多段，段数不能当作接触位置数。

```rust
use cosmos_api::{ClearanceSupport, DirectedFragment, RegionBooleanOperation, RoundSupport,
    boolean_round_supports, intersect_round_supports_ordinary};

let track = |y, diameter_nm| RoundSupport {
    support: ClearanceSupport::Fragment(DirectedFragment::Segment {
        start: [0, y], end: [1_000_000, y],
    }),
    diameter_nm,
};
let a = [track(0, 150_001)];
let b = [track(200_001, 250_001)];
let area = boolean_round_supports(&a, &b, RegionBooleanOperation::Intersection)?;
let common = intersect_round_supports_ordinary(&a, &b)?;
assert!(area.is_empty() && common.area().is_empty());
assert!(!common.contact_curves().is_empty());
assert!(common.isolated_points().is_empty());
# Ok::<(), cosmos_api::Error>(())
```

每侧最多 `u32::MAX` 项，两侧可以借用同一切片。输入索引从零开始，右侧索引接在左侧最后一项之后。零直径项保留原号并校验支撑。可取消版本为 `boolean_round_supports_with_cancel` 和 `intersect_round_supports_ordinary_with_cancel`。

### 追溯共边和孤立接触点

`trace_round_intersection(&left, &right)` 返回完整的两批普通交及低维来源。用 `curve(i)` 或 `point(i)` 读余线几何或孤点坐标，以及两侧分别从零开始的原始下标 `left`、`right`。两列内各自递增，每个出现只列一次。原始输入可在返回后释放。

```rust
use cosmos_api::{ClearanceSupport, Point, RawPoint32, RoundSupport, trace_round_intersection};

let pad = |x| RoundSupport {
    support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x, 0)).unwrap()),
    diameter_nm: 500_000,
};
let result = trace_round_intersection(&[pad(0), pad(0)], &[pad(500_000)])?;
assert_eq!(result.point_count(), 1);
let contact = result.point(0).unwrap();
assert_eq!(contact.left, &[0, 1]);
assert_eq!(contact.right, &[0]);
let ordinary = result.into_intersection();
assert!(ordinary.area().is_empty());
# Ok::<(), cosmos_api::Error>(())
```

曲段的两列给出完整覆盖开部的原料。仅在端点接触的原料不进入本行。孤点的两列给出包含该点的所有原料。两列的笛卡尔积就是该处的来源对。同一对可能在多个子片上出现，逐段求和会重复计数。被共同面积吸收的接触不单列。用 `dimension()` 区分面积、余线、孤点和空交。用 `into_intersection()` 移出原普通交并释放目录。可取消版为 `trace_round_intersection_with_cancel`。

### 追溯布尔成品的有向边界

`trace_round_boolean` 和 `boolean_round_supports` 使用相同的两批原料和运算。每条成品规范边可按方向分段读取。子片的 `left` 和 `right` 对应两批输入。某批在该段形成真实边界时，返回本批原始下标 `sources` 及方向 `reversed`。材料在成品有向边的右方时标为反向。该方向与中心支撑的绘制顺序无关。

```rust
use cosmos_api::{ClearanceSupport, Point, RawPoint32, RegionBooleanOperation, RoundSupport,
    trace_round_boolean};

let center = Point::try_from_i32(RawPoint32::new(0, 0))?;
let disk = |diameter_nm| RoundSupport { support: ClearanceSupport::Point(center), diameter_nm };
let result = trace_round_boolean(&[disk(800_000)], &[disk(300_000)], RegionBooleanOperation::Difference)?;
let mut hole = false;
for i in 0..result.boundary_piece_count() {
    for j in 0..result.span_count(i).unwrap() {
        let part = result.span(i, j).unwrap();
        if let Some(tool) = part.right {
            assert_eq!(tool.sources, &[0]);
            assert!(tool.reversed && part.left.is_none());
            hole = true;
        }
    }
}
assert!(hole);
let ring = result.into_region();
assert_eq!(ring.boundary_walk_count(), 2);
# Ok::<(), cosmos_api::Error>(())
```

重合边可同时来自两批，批内接缝不单列。两边的下标均从零开始。来源表示几何重合，不能直接推断删除一条原料后成品一定改变。用 `into_region()` 取回成品并释放来源。可取消版为 `trace_round_boolean_with_cancel`。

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
