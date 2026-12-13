//! 每条原边独立核销是否命中和是否曾进入开盘。只读实际冻结字。
use super::*;

pub(super) struct Audit<'l,'a> {
    offsets:&'a [u32],
    rows:&'a [u32],
    found:BudgetedScratch<'l,u8>,
}

impl<'l,'a> Audit<'l,'a> {
    /// @brief 先核行结构、原边及严格次序，查询期间不再排序或扩容。
    /// @pre n 为盘数。index 为同批材料的连通查询。
    /// @post 冻结记录与核销槽一一对应，非法形状、原号或位值直接拒绝。
    /// @complexity 时间 O(n+U)，暂存 O(U)，U 为实际原号记录数。
    pub(super) fn new(
        index:&PublishedRegionConnectivity<'_>, n:usize, words:&'a [u32],
        ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
    ) -> Result<Self> {
        let base = n.checked_add(1).ok_or_else(capacity_error)?;
        let (offsets,rows) = words.split_at_checked(base).ok_or_else(rejected)?;
        let count = rows.len()/2;
        require(rows.len()%2==0 && offsets[0]==0 && offsets[n] as usize==count)?;
        for w in offsets.windows(2) {
            observe(cancel)?;
            let [a,b] = [w[0] as usize,w[1] as usize];
            require(a<=b && b<=count)?;
            let mut last = None;
            for pair in rows[2*a..2*b].chunks_exact(2) {
                observe(cancel)?;
                let source = pair[0] as usize;
                require(index.piece(source).is_some() && pair[1]<=1)?;
                require(last.is_none_or(|id| id<source))?;
                last = Some(source);
            }
        }
        Ok(Self { offsets,rows,found:filled(ledger,count,0u8,cancel)? })
    }

    /// @pre 由另一主轴枚举的真实命中。原边可有多个命中单调片。
    /// @post 有一片进入就必须保留进入位。缺失的原号在二分回查当场拒绝。
    pub(super) fn record(&mut self,q:usize,source:usize,enters:bool) -> Result<()> {
        let &[start,end,..] = self.offsets.get(q..).ok_or_else(rejected)? else { return Err(rejected()); };
        let (mut lo,mut hi) = (start as usize,end as usize);
        while lo<hi {
            let mid = lo+(hi-lo)/2;
            match (self.rows[2*mid] as usize).cmp(&source) {
                Ordering::Less => lo = mid+1,
                Ordering::Greater => hi = mid,
                Ordering::Equal => {
                    self.found.as_mut_slice()[mid] |= if enters { 3 } else { 1 };
                    return Ok(());
                }
            }
        }
        Err(rejected())
    }

    pub(super) fn finish(self,cancel:CancellationToken<'_>) -> Result<()> {
        for (i,&value) in self.found.as_slice().iter().enumerate() {
            observe(cancel)?;
            require(value&1!=0 && u32::from(value>>1)==self.rows[2*i+1])?;
        }
        Ok(())
    }
}
