use crate::error::require;
use cosmos_foundation::Result;
use cosmos_region_boundary::inset::{Cut, Exact, Line};
use core::cmp::Ordering::{Equal, Less, Greater};

/// 核单调包络的真实成员、接头顺序，以及所有原半平面在其全局最紧位置仍满足。
pub(super) fn verify_envelope(
    source: &[Line], lines: &[Line], upper: bool, r: u32, exact: &mut Exact<'_, '_>,
) -> Result<()> {
    require(!lines.is_empty())?;
    let slope = |a: Line, b: Line| {
        let cmp = a.slope_order(b);
        if upper { cmp.reverse() } else { cmp }
    };
    for &line in lines {
        exact.observe()?;
        require(source.get(line.source()) == Some(&line)
            && line.side() != 0 && (line.side() < 0) == upper)?;
    }
    let mut previous = None;
    for pair in lines.windows(2) {
        require(slope(pair[0], pair[1]) == Less)?;
        let x = Cut::Crossing(pair[0], pair[1]).x(r)?;
        if let Some(previous) = previous { require(exact.compare(previous, x)? == Less)?; }
        previous = Some(x);
    }
    for &line in source {
        exact.observe()?;
        if line.side() == 0 || (line.side() < 0) != upper { continue; }
        let at = lines.partition_point(|&other| slope(other, line) == Less);
        require(at < lines.len())?;
        if slope(lines[at], line) == Equal {
            let relation = lines[at].intercept_order(line, r, exact)?;
            require(relation != if upper { Greater } else { Less })?;
        } else {
            require(at > 0)?;
            let knot = Cut::Crossing(lines[at - 1], lines[at]);
            // 两侧包络与本源线的有向差在此斜率跨越点取得全局最小。
            require(line.at_point(knot.point(line, r)?, r, exact)? != Less)?;
        }
    }
    Ok(())
}
