//! 用另一主轴和无投影的判定核对真实闭盘分类。
use super::*;
use crate::{Disk,algebraic::general::metric::disk::DiskTest};
use core::cmp::Ordering::{Less,Equal,Greater};

pub(super) fn bind(points:&[Point],disks:&[Disk],cancel:CancellationToken<'_>) -> Result<()> {
    require(points.len()==disks.len())?;
    for (p,d) in points.iter().zip(disks) {
        observe(cancel)?;
        require(*p==d.center)?;
    }
    Ok(())
}

/// 反向以纵轴为主。按原盘号取真实圆心，盒低端不能参与距离判定。
/// 正盘内部不遇边界时整个开盘位于圆心一侧。真边界点的任意邻域同时含两开侧。
pub(super) fn check(
    g:&Geometry<'_, '_>, f:&Fragments<'_>, grid:&Grid<'_>, disks:&[Disk],
    centers:Table<'_>, output:&[u32], ledger:&ResourceLedger, mut audit:Option<disk_audit::Audit<'_, '_>>,
) -> Result<()> {
    require(grid.count()==disks.len() && output.len()==disks.len())?;
    let cancel = g.eval.cancel;
    let mut flags = filled(ledger,disks.len(),[false;2],cancel)?;
    let mut test = DiskTest::new(ledger,cancel)?;
    grid.visit(true,ledger,cancel,|edge,q,_| {
        if disks[q].diameter_nm!=0 {
            let [inner,touch] = &mut flags.as_mut_slice()[q];
            let cmp = test.check(g,f,edge,disks[q])?;
            if cmp!=Greater && let Some(rows) = &mut audit {
                rows.record(q,f.pieces.as_slice()[edge].source,cmp==Less)?;
            }
            match cmp {
                Less => *inner = true,
                Equal => *touch = true,
                Greater => {}
            }
        }
        Ok(())
    })?;
    if let Some(rows) = audit { rows.finish(cancel)?; }
    for (i,&kind) in output.iter().enumerate() {
        observe(cancel)?;
        let side = centers.get(i).ok_or_else(rejected)?;
        if disks[i].diameter_nm==0 { require(kind==0)?; continue; }
        let [inner,touch] = flags.as_slice()[i];
        let inside = matches!(side,Location::Interior { .. });
        let outside = matches!(side,Location::Complement { .. });
        require(match kind {
            1 => inside && !inner && !touch,
            2 => inside && !inner && touch,
            3 => inner,
            4 => outside && !inner && touch,
            5 => outside && !inner && !touch,
            _ => false,
        })?;
    }
    Ok(())
}
