//! 从实际游程半边确定方向，从原始片切口判定批号。无需重排经过。
use super::*;
use directory::Table;

impl Sides<'_, '_> {
    pub(in crate::algebraic::general::wire_buffer::round::trace) fn check_orientation(
        self, half: usize, words: &[u32],
    ) -> Result<()> {
        let left = self.coverage.scores(half);
        let right = self.coverage.scores(half^1);
        for (side,column) in columns(words).ok_or_else(rejected)?.into_iter().enumerate() {
            let expected = match (left[side] > 0,right[side] > 0) {
                (true,false) => Some(false),
                (false,true) => Some(true),
                _ => None,
            };
            require(column.map(|c| c.reversed) == expected)?;
        }
        Ok(())
    }

    /// @pre 每个外露原子恰好落在一行，列的有无及方向已按该行真实成员位核对。
    /// @post 每一列严格递增，且与按原号顺序经过的所有对应块逐一相符。
    /// @complexity 按经过和子片数线性处理，暂存每行两个游标。
    pub(in crate::algebraic::general::wire_buffer::round::trace) fn check_labels(
        self, a: &Arrangement<'_>, f: &Fragments<'_>, by_atom: &[usize], t: &Table<'_>,
        ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let mut consumed = filled(ledger,t.ends.len(),[0usize;2],cancel)?;
        for pass in a.occurrences.as_slice() {
            observe(cancel)?;
            let row = by_atom[pass.atom];
            if row == usize::MAX { continue; }
            let side = usize::from(pass.fragment >= self.split);
            let source = f.pieces.as_slice()[pass.fragment].source;
            let local = source.checked_sub([0,self.lengths[0]][side]).ok_or_else(rejected)?;
            require(local < self.lengths[side])?;
            let pair = columns(t.sources(row).ok_or_else(rejected)?).ok_or_else(rejected)?;
            let Some(column) = pair[side] else { continue; };
            let pos = &mut consumed.as_mut_slice()[row][side];
            if *pos != 0 {
                let previous = column.sources[*pos-1] as usize;
                if previous == local { continue; }
                require(previous < local)?;
            }
            require(column.sources.get(*pos).is_some_and(|&id| id as usize == local))?;
            *pos += 1;
        }
        for (row,&counts) in consumed.as_slice().iter().enumerate() {
            observe(cancel)?;
            let pair = columns(t.sources(row).ok_or_else(rejected)?).ok_or_else(rejected)?;
            require(counts == pair.map(|col| col.map_or(0,|c| c.sources.len())))?;
        }
        Ok(())
    }
}
