use super::*;
use cosmos_numeric::IntegerSign;

impl Grid<'_> {
    /// 由实际端点反推盒上下界。退化盒按原始 P0 的符号、整数幅值和单位分母反验。
    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, points:&[Point],
    ) -> Result<()> {
        self.check_all(g,f,points.len(),|g,i,[low,high]| {
            let p = points[i];
            for (k,raw) in [p.x(),p.y()].into_iter().enumerate() {
                require(g.cmp(low[k],high[k])?==Ordering::Equal)?;
                integer(g,low[k],i64::from(raw))?;
            }
            Ok(())
        })
    }

    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check_disks(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, disks:&[crate::Disk],
    ) -> Result<()> {
        self.check_expanded(g,f,disks,0)
    }

    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check_expanded(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, disks:&[crate::Disk], limit:u32,
    ) -> Result<()> {
        self.check_all(g,f,disks.len(),|g,i,[low,high]| {
            let disk = disks[i];
            let d = i64::from(disk.diameter_nm)+2*i64::from(limit);
            let r = d/2 + d%2;
            for (k,raw) in [disk.center.x(),disk.center.y()].into_iter().enumerate() {
                integer(g,low[k],i64::from(raw)-r)?;
                integer(g,high[k],i64::from(raw)+r)?;
            }
            Ok(())
        })
    }

    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check_strokes(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, segments:&[RoundSegment],
    ) -> Result<()> {
        self.check_strokes_expanded(g,f,segments,0)
    }

    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check_strokes_expanded(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, segments:&[RoundSegment], limit:u32,
    ) -> Result<()> {
        self.check_all(g,f,segments.len(),|g,i,[low,high]| {
            let [a,b] = segments[i].center;
            let d = i64::from(segments[i].diameter_nm)+2*i64::from(limit);
            let r = d/2+d%2;
            for (axis,(x,y)) in [(a.x(),b.x()),(a.y(),b.y())].into_iter().enumerate() {
                let (first,last) = if x>y { (y,x) } else { (x,y) };
                integer(g,low[axis],i64::from(first)-r)?;
                integer(g,high[axis],i64::from(last)+r)?;
            }
            Ok(())
        })
    }

    /// 去除外扩后，独立验证每个原端点或完整支撑圆的包含性。
    pub(in crate::algebraic::general::boolean::connectivity::locations) fn check_supports(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, items:&[crate::segment_profile::RoundSupport], limit:u32,
    ) -> Result<()> {
        use cosmos_region_boundary::clearance_bounds::Bounds;
        self.check_all(g,f,items.len(),|g,i,[low,high]| {
            let item = items[i];
            let d = i64::from(item.diameter_nm)+2*i64::from(limit);
            let pad = d/2+d%2;
            let mut b = Bounds { low:[0;2],high:[0;2] };
            for k in 0..2 {
                b.low[k] = signed(g,low[k])?.checked_add(pad).ok_or_else(rejected)?;
                b.high[k] = signed(g,high[k])?.checked_sub(pad).ok_or_else(rejected)?;
            }
            crate::clearance_bounds::verify_support_box(b,item.support)
        })
    }

    fn check_all(
        &self, g:&mut Geometry<'_, '_>, f:&Fragments<'_>, count:usize,
        mut query:impl FnMut(&mut Geometry<'_, '_>,usize,[ExactPoint;2])->Result<()>,
    ) -> Result<()> {
        require(self.split==f.pieces.len() && self.boxes.len()==self.split.checked_add(count).ok_or_else(capacity_error)?)?;
        for (i,&[low,high]) in self.boxes.as_slice().iter().enumerate() {
            observe(g.eval.cancel)?;
            if i<self.split {
                let [a,b] = f.pieces.as_slice()[i].endpoints;
                for k in 0..2 {
                    require(g.cmp(low[k],high[k])?!=Ordering::Greater)?;
                    require((g.cmp(low[k],a[k])?==Ordering::Equal && g.cmp(high[k],b[k])?==Ordering::Equal)
                        || (g.cmp(low[k],b[k])?==Ordering::Equal && g.cmp(high[k],a[k])?==Ordering::Equal))?;
                }
            } else {
                query(g,i-self.split,[low,high])?;
            }
        }
        self.x.check(g,self.boxes.as_slice(),0)?;
        self.y.check(g,self.boxes.as_slice(),1)
    }
}

impl Axis<'_> {
    /// 逆秩与事件序逐项互逆，核对同值低端优先、同类原号优先及共同秩。
    fn check(&self,g:&mut Geometry<'_, '_>,boxes:&[[ExactPoint;2]],axis:usize) -> Result<()> {
        let n = boxes.len().checked_mul(2).ok_or_else(capacity_error)?;
        require(self.events().len()==n && self.ranks.as_slice().len()==n && self.levels.as_slice().len()==n)?;
        let mut level = 1usize;
        for (pos,&id) in self.events().iter().enumerate() {
            observe(g.eval.cancel)?;
            require(id<n && self.ranks.as_slice()[id]==pos+1)?;
            if pos>0 {
                let prev = self.events()[pos-1];
                let a = boxes[prev/2][prev%2][axis];
                let b = boxes[id/2][id%2][axis];
                match g.cmp(a,b)? {
                    Ordering::Greater => return Err(rejected()),
                    Ordering::Equal => require((prev%2,prev/2)<(id%2,id/2))?,
                    Ordering::Less => level += 1,
                }
            }
            require(self.level(id)==level)?;
        }
        Ok(())
    }
}

/// 直接解读冻结的整数幅值。外扩盒的极端负端点可能需要第二个字。
fn integer(g:&Geometry<'_, '_>,id:crate::algebraic::general::numbers::Value,raw:i64) -> Result<()> {
    require(signed(g,id)?==raw)
}

fn signed(g:&Geometry<'_, '_>,id:crate::algebraic::general::numbers::Value) -> Result<i64> {
    let v = g.numbers.get(id)?;
    v.check_base()?;
    require(v.root_count()==0)?;
    let q = v.coefficient(0,0)?;
    require(q.denominator==[1])?;
    let raw = match q.numerator {
        [] if matches!(q.sign,IntegerSign::Zero) => return Ok(0),
        &[lo] if lo!=0 => i64::from(lo),
        &[lo,hi] if hi!=0 && hi<=i32::MAX as u32 => (i64::from(hi)<<32)+i64::from(lo),
        _ => return Err(rejected()),
    };
    match q.sign {
        IntegerSign::Positive => Ok(raw),
        IntegerSign::Negative => Ok(-raw),
        IntegerSign::Zero => Err(rejected()),
    }
}
