//! 以实际原材料的两侧成员位给原子定向，反推新覆盖选中的分量，再核销原始请求。
use super::*;

const UNKNOWN:u8 = 0;
const OFF:u8 = 1;
const ON:u8 = 2;
const CONFIRMED:u8 = 3;

/// @pre 原排列已绑定当前查询，每个原子恰有一个真实经过。两次覆盖的实际分值均为 0/1。
/// @post 所有分量的每次边界出现与原始请求匹配，外部永不入选。
/// @complexity 分量、请求与经过线性核对，额外同账暂存每个候选编号一字节。
pub(super) fn bound(
    a:&Arrangement<'_>, f:&Fragments<'_>, old:&Coverage<'_,2>, new:&Coverage<'_,2>,
    index:&PublishedRegionConnectivity<'_>, pick:Pick<'_>, ledger:&ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<()> {
    let (n,requested) = match pick {
        Pick::Interiors(v) => (index.interior_count(),v),
        Pick::Closed(v) => (index.closed_count(),v),
        Pick::Holes(v) | Pick::FillHoles(v) => (index.hole_count(),v),
        Pick::FillAllHoles => (0,&[][..]),
    };
    let mut states = filled(ledger,n,UNKNOWN,cancel)?;
    for pass in a.occurrences.as_slice() {
        observe(cancel)?;
        let even = 2*pass.atom;
        let h = match (old.scores(even),old.scores(even+1)) {
            ([1,0],[0,0]) => even,
            ([0,0],[1,0]) => even+1,
            _ => return Err(rejected()),
        };
        let left = new.scores(h)==[1,0];
        let right = new.scores(h^1)==[1,0];
        let source = f.pieces.as_slice()[pass.fragment].source;
        let row = index.piece(source).ok_or_else(rejected)?;
        let (id,selected) = match pick {
            Pick::Interiors(_) => { require(!right)?; (row.interior,left) }
            Pick::Closed(_) => { require(!right)?; (row.closed,left) }
            Pick::FillAllHoles => {
                require(left && right==(row.complement!=0))?;
                continue;
            }
            Pick::Holes(_) | Pick::FillHoles(_) => {
                require(left==matches!(pick,Pick::FillHoles(_)))?;
                if row.complement==0 { require(!right)?; continue; }
                (row.complement-1,right)
            }
        };
        let value = if selected { ON } else { OFF };
        let slot = states.as_mut_slice().get_mut(id).ok_or_else(rejected)?;
        require(*slot==UNKNOWN || *slot==value)?;
        *slot = value;
    }
    // 重复请求可再次读到 CONFIRMED。未选的编号不得被请求，已选的编号必须被请求。
    let offset = usize::from(matches!(pick,Pick::Holes(_) | Pick::FillHoles(_)));
    for &id in requested {
        observe(cancel)?;
        let slot = id.checked_sub(offset).and_then(|i| states.as_mut_slice().get_mut(i)).ok_or_else(rejected)?;
        require(matches!(*slot,ON | CONFIRMED))?;
        *slot = CONFIRMED;
    }
    for &value in states.as_slice() {
        observe(cancel)?;
        require(matches!(value,OFF | CONFIRMED))?;
    }
    Ok(())
}
