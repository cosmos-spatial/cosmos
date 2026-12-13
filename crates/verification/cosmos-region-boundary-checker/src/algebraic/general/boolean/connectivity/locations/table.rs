use super::Location;

#[derive(Clone,Copy)]
pub(super) struct Table<'a> {
    pub(super) rows:&'a [u32],
    pub(super) pieces:&'a [u32],
}

impl<'a> Table<'a> {
    pub(super) fn read(count:usize,words:&'a [u32]) -> Option<Self> {
        let (rows,pieces) = words.split_at_checked(count.checked_mul(3)?.checked_add(1)?)?;
        Some(Self { rows,pieces })
    }

    pub(super) fn get(self,q:usize) -> Option<Location<'a>> {
        let &[start,first,second,end,..] = self.rows.get(q.checked_mul(3)?..)? else { return None; };
        let pieces = self.pieces.get(start as usize..end as usize)?;
        if !pieces.is_empty() {
            return (first==0).then_some(Location::Boundary { closed:second as usize,pieces });
        }
        if first==0 {
            Some(Location::Complement { complement:second as usize })
        } else {
            Some(Location::Interior { interior:(first-1) as usize,closed:second as usize })
        }
    }
}
