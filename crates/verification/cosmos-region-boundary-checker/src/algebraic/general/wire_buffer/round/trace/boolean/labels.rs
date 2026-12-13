//! 建立原子行与两侧原料的对应。选定半边方向前，按偶半边比较两侧成员位。
use super::*;
use cosmos_intersection::try_sort;

impl Sides<'_, '_> {
    /// 只有跨过该批边界的经过才可入列。内部缝两侧的正绕数可以不同。
    /// 相对有向子片，偶半边左边的该批成员位与成品位不同时恰为反向。
    pub(in crate::algebraic::general::wire_buffer::round::trace) fn append(
        self, a: &Arrangement<'_>, f: &Fragments<'_>, rows: &[u32], spans: u32,
        words: &mut Buffer<'_,u32>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        a.atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        let mut keys = Buffer::new(ledger,0)?;
        for pass in a.occurrences.as_slice() {
            observe(cancel)?;
            let row = rows[pass.atom];
            if row == u32::MAX { continue; }
            let source = f.pieces.as_slice()[pass.fragment].source;
            let (side,local) = if source < self.lengths[0] {
                (0usize,source)
            } else {
                (1usize,source-self.lengths[0])
            };
            require(local < self.lengths[side])?;
            let half = 2*pass.atom;
            let inside = self.coverage.scores(half)[side] > 0;
            if inside == (self.coverage.scores(half+1)[side] > 0) { continue; }
            let reverse = inside != self.coverage.selects(half);
            let tag = 2*side as u32 + u32::from(reverse);
            let id = u32::try_from(local).map_err(|_| capacity_error())?;
            keys.push([row,tag,id],cancel)?;
        }
        try_sort(keys.as_mut_slice(),|x,y| { observe(cancel)?; Ok(x.cmp(y)) })?;
        write_rows(words,spans,keys.as_slice(),cancel)
    }
}

fn write_rows(
    words: &mut Buffer<'_,u32>, spans: u32, keys: &[[u32;3]], cancel: CancellationToken<'_>,
) -> Result<()> {
    let offsets = words.len();
    for _ in 0..=spans {
        observe(cancel)?;
        words.push(0,cancel)?;
    }
    let base = words.len();
    let mut i = 0;
    for row in 0..spans {
        observe(cancel)?;
        let head = words.len();
        words.extend(&[0,0],cancel)?;
        let mut last = None;
        let (mut left,mut bits) = (0u32,0u32);
        while let Some(&[r,tag,id]) = keys.get(i) {
            observe(cancel)?;
            if r != row { break; }
            if last != Some((tag,id)) {
                let side = tag/2;
                if side == 0 { left = left.checked_add(1).ok_or_else(capacity_error)?; }
                if tag%2 != 0 { bits |= 1 << side; }
                words.push(id,cancel)?;
                last = Some((tag,id));
            }
            i += 1;
        }
        require(last.is_some())?;
        words.as_mut_slice()[head..head+2].copy_from_slice(&[left,bits]);
        let end = u32::try_from(words.len()-base).map_err(|_| capacity_error())?;
        words.as_mut_slice()[offsets+row as usize+1] = end;
    }
    require(i == keys.len())
}
