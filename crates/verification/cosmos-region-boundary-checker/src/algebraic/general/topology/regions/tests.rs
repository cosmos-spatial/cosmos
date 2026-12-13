use super::*;
use cosmos_foundation::ErrorCode;

pub(in crate::algebraic::general) fn tamper(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, a:&Arrangement<'_>, c:&Coverage<'_,2>, ledger:&ResourceLedger,
) -> Result<()> {
    let mut s = skeleton::collect(g,f,a,c,ledger)?;
    let (rows,counts) = assemble::build(g,f,a,c,&s,ledger)?;
    assert_eq!(counts,[3,2,3]);
    let mut words: std::vec::Vec<_> = rows.as_slice().iter().flatten().map(|&x| x as u32).collect();
    let mut check = |data:&[u32], groups:&Groups<'_>, counts| verify::check(g,f,a,c,groups,counts,data,ledger);
    check(&words,&s,counts)?;
    let mut refuse = |data:&[u32], groups:&Groups<'_>, counts| {
        assert_eq!(check(data,groups,counts).unwrap_err().code,ErrorCode::CandidateRejected);
    };
    refuse(&words,&s,[3,2,2]);
    refuse(&words[1..],&s,counts);
    for (i,value) in [(0,1),(1,3),(2,1)] {
        let old = words[i];
        words[i] = value;
        refuse(&words,&s,counts);
        words[i] = old;
    }
    let old = s.ids.as_slice()[0];
    s.ids.as_mut_slice()[0] = s.ids.as_slice()[1];
    refuse(&words,&s,counts);
    s.ids.as_mut_slice()[0] = old;
    let old = s.owners.as_slice()[0];
    s.owners.as_mut_slice()[0] = (old+1)%s.boxes.len();
    refuse(&words,&s,counts);
    s.owners.as_mut_slice()[0] = old;

    // 五个同心骨架中，只有中心盘的内部只邻一个孔，且不邻外部。
    // 改写整圈右侧后重新按首见顺序编号，故行数、紧排及局部周期一致性均保持。
    let mut adjacent = [[false;3];3];
    for &[i,h,_] in rows.as_slice() { adjacent[i][h] = true; }
    let center = adjacent.iter().position(|r| !r[0] && r[1]!=r[2]).unwrap();
    let mut names = [0u32;3];
    let mut next = 1;
    for row in words.chunks_exact_mut(3) {
        let h = if row[0] as usize==center { 3-row[1] } else { row[1] };
        if h!=0 && names[h as usize]==0 {
            names[h as usize] = next;
            next += 1;
        }
        row[1] = names[h as usize];
    }
    assert_eq!(next,3);
    refuse(&words,&s,counts);
    Ok(())
}
