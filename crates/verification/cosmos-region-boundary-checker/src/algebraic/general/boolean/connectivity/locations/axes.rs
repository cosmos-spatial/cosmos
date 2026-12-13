//! 原边片在前，查询的点盒或圆盘盒在后。先核验原片的载体关联，再建立两轴秩。
mod check;
use super::*;
use core::ops::ControlFlow;
use cosmos_intersection::visit_ranked_cross_closed_boxes;

pub(super) struct Axis<'l> {
    // 事件 2i 为闭盒下端，2i+1 为上端。闭盒索引要求唯一端秩，扫描需要合并相等坐标。
    order:BudgetedScratch<'l,usize>,
    ranks:BudgetedScratch<'l,usize>,
    levels:BudgetedScratch<'l,usize>,
}

pub(super) struct Grid<'l> {
    boxes:Buffer<'l,[ExactPoint;2]>,
    split:usize,
    pub(super) x:Axis<'l>,
    pub(super) y:Axis<'l>,
}

/// 首尾与方向已按原发布值检查。此路径没有建立完整排列，必须另查辅助接点确实在载体上。
pub(super) fn check_support(g:&mut Geometry<'_, '_>, f:&Fragments<'_>) -> Result<()> {
    for edge in f.pieces.as_slice() {
        observe(g.eval.cancel)?;
        let carrier = f.carriers.as_slice()[edge.carrier];
        for point in edge.endpoints {
            require(ray::edge(g,carrier,edge.endpoints,point)?.0)?;
        }
    }
    Ok(())
}

impl<'l> Axis<'l> {
    fn build(
        g:&mut Geometry<'_, '_>, boxes:&[[ExactPoint;2]], axis:usize, ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        let cancel = g.eval.cancel;
        let n = boxes.len().checked_mul(2).ok_or_else(capacity_error)?;
        let mut order = BudgetedScratch::try_allocate(ledger,n)?;
        for i in 0..n {
            observe(cancel)?;
            order.push(i)?;
        }
        let value = |id:usize| boxes[id/2][id%2][axis];
        try_sort(order.as_mut_slice(),|&a,&b| {
            observe(cancel)?;
            Ok(g.cmp(value(a),value(b))?.then((a%2).cmp(&(b%2))).then(a.cmp(&b)))
        })?;
        let mut ranks = filled(ledger,n,0usize,cancel)?;
        let mut levels = filled(ledger,n,0usize,cancel)?;
        let mut level = 0usize;
        for (rank,&id) in order.as_slice().iter().enumerate() {
            observe(cancel)?;
            if rank==0 || g.cmp(value(order.as_slice()[rank-1]),value(id))?!=Ordering::Equal {
                level += 1;
            }
            ranks.as_mut_slice()[id] = rank+1;
            levels.as_mut_slice()[id] = level;
        }
        Ok(Self { order,ranks,levels })
    }

    pub(super) fn events(&self) -> &[usize] { self.order.as_slice() }
    pub(super) fn level(&self,id:usize) -> usize { self.levels.as_slice()[id] }
}

impl<'l> Grid<'l> {
    pub(super) fn build(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, points:&[Point], ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::from_queries(g,f,points,ledger,|g,p| {
            let xy = [g.integer(i64::from(p.x()))?,g.integer(i64::from(p.y()))?];
            Ok([xy;2])
        })
    }

    /// 各轴向外取整只用于闭盒筛选。i32 圆心加减不超过 2^31 的量，在 i64 内精确。
    pub(super) fn disks(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, disks:&[crate::Disk], ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::expanded(g,f,disks,0,ledger)
    }

    /// 仅为有界间距扩展候选，半径与上限之和小于 2^33，盒端可超出 P0。
    pub(super) fn expanded(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, disks:&[crate::Disk], limit:u32,
        ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::from_queries(g,f,disks,ledger,|g,d| {
            let r = i64::from(d.diameter_nm.div_ceil(2))+i64::from(limit);
            let [x,y] = [d.center.x(),d.center.y()].map(i64::from);
            Ok([[g.integer(x-r)?,g.integer(y-r)?],[g.integer(x+r)?,g.integer(y+r)?]])
        })
    }

    /// 闭中心段两轴的端点范围扩大到圆端的保守整数外界。
    pub(super) fn strokes(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, segments:&[RoundSegment], ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::strokes_expanded(g,f,segments,0,ledger)
    }

    /// 限值是整数径向余量，零限值即原始包覆查询。
    pub(super) fn strokes_expanded(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, segments:&[RoundSegment], limit:u32, ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::from_queries(g,f,segments,ledger,|g,s| {
            let [a,b] = s.center;
            let r = i64::from(s.diameter_nm.div_ceil(2))+i64::from(limit);
            let low = [
                g.integer(i64::from(a.x().min(b.x()))-r)?,
                g.integer(i64::from(a.y().min(b.y()))-r)?,
            ];
            let high = [
                g.integer(i64::from(a.x().max(b.x()))+r)?,
                g.integer(i64::from(a.y().max(b.y()))+r)?,
            ];
            Ok([low,high])
        })
    }

    /// 有向弧保守取整个支撑圆。闭盒加宽只筛除严格不可能达到阈值的片。
    pub(super) fn supports(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, items:&[crate::segment_profile::RoundSupport],
        limit:u32, ledger:&'l ResourceLedger,
    ) -> Result<Self> {
        Self::from_queries(g,f,items,ledger,|g,s| {
            let b = cosmos_region_boundary::clearance_bounds::Bounds::support(s.support);
            let r = i64::from(s.diameter_nm.div_ceil(2))+i64::from(limit);
            Ok([
                [g.integer(b.low[0]-r)?,g.integer(b.low[1]-r)?],
                [g.integer(b.high[0]+r)?,g.integer(b.high[1]+r)?],
            ])
        })
    }

    fn from_queries<T>(
        g:&mut Geometry<'_, '_>, f:&Fragments<'_>, queries:&[T], ledger:&'l ResourceLedger,
        mut bounds_of:impl FnMut(&mut Geometry<'_, '_>,&T)->Result<[ExactPoint;2]>,
    ) -> Result<Self> {
        let cancel = g.eval.cancel;
        let split = f.pieces.len();
        let mut boxes = Buffer::new(ledger,split.checked_add(queries.len()).ok_or_else(capacity_error)?)?;
        for edge in f.pieces.as_slice() {
            observe(cancel)?;
            boxes.push(bounds(g,edge.endpoints)?,cancel)?;
        }
        for item in queries {
            observe(cancel)?;
            boxes.push(bounds_of(g,item)?,cancel)?;
        }
        let x = Axis::build(g,boxes.as_slice(),0,ledger)?;
        let y = Axis::build(g,boxes.as_slice(),1,ledger)?;
        Ok(Self { boxes,split,x,y })
    }

    pub(super) fn count(&self) -> usize { self.boxes.len()-self.split }

    /// 只访问查询与片。回调坐标是盒低端，只有点盒才等于查询点。两轴均使用低端先于高端的全序，不丢端点相接。
    pub(super) fn visit(
        &self, transpose:bool, ledger:&ResourceLedger, cancel:CancellationToken<'_>,
        mut emit:impl FnMut(usize,usize,ExactPoint)->Result<()>,
    ) -> Result<()> {
        let (x,y) = if transpose { (&self.y,&self.x) } else { (&self.x,&self.y) };
        let size = x.events().len().checked_next_power_of_two()
            .and_then(|n| n.checked_mul(2)).ok_or_else(capacity_error)?;
        let mut a = filled(ledger,size,0usize,cancel)?;
        let mut b = filled(ledger,size,0usize,cancel)?;
        let ranks = y.ranks.as_slice();
        let result = visit_ranked_cross_closed_boxes(self.split,[y.events(),x.events()],
            |id| [ranks[2*id],ranks[2*id+1]],[a.as_mut_slice(),b.as_mut_slice()],cancel,|[edge,p]| {
                observe(cancel)?;
                require(edge<self.split && p>=self.split)?;
                emit(edge,p-self.split,self.boxes.as_slice()[p][0])?;
                Ok(ControlFlow::Continue(()))
            })?;
        require(result.is_continue())
    }
}
