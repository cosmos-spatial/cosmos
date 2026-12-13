//! 横向半开射线。非边界的正值携带内部号和闭号，负值给出孔号，零表示无界。
use super::*;

const BASE:i128 = 1i128<<32;

fn weight(index:&PublishedRegionConnectivity<'_>,source:usize) -> Result<i128> {
    let row = index.piece(source).ok_or_else(rejected)?;
    // 每项来自已核 u32 目录，单边权严格小于 2^65。
    Ok((row.interior as i128+1)*BASE + row.closed as i128 + row.complement as i128)
}

/// @pre 两轴秩、精确真盒和闭支撑已核。点低端在同值原片低端之后。
/// @post 严格在盒左的整片用差分累计，片盒中的点才逐一判定。命中优先于开面值。
/// @complexity N 个来源、K 对闭盒相遇，O((N+K)log(N+1))，只存真实命中。
pub(super) fn draft<'l>(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, index:&PublishedRegionConnectivity<'_>,
    grid:&Grid<'_>, ledger:&'l ResourceLedger,
) -> Result<Buffer<'l,u32>> {
    let cancel = g.eval.cancel;
    let mut values = filled(ledger,grid.count(),0i128,cancel)?;
    let mut tree = Tree::new(ledger,grid.y.events().len(),cancel)?;
    // 逆序只读低端事件，故相同 x 时先读全部点，再接纳同 x 的原片。
    for &event in grid.x.events().iter().rev() {
        observe(cancel)?;
        if event%2!=0 { continue; }
        let id = event/2;
        let lo = grid.y.level(event);
        if id>=f.pieces.len() {
            values.as_mut_slice()[id-f.pieces.len()] = tree.prefix(lo)?;
            continue;
        }
        let hi = grid.y.level(event+1);
        if lo==hi { continue; }
        let piece = f.pieces.as_slice()[id];
        let d = weight(index,piece.source)?;
        let [a,b] = piece.endpoints;
        let jump = if g.cmp(a[1],b[1])?==Ordering::Less { d } else { -d };
        tree.add(lo,jump)?;
        tree.add(hi,-jump)?;
    }
    drop(tree);
    let mut hits = Buffer::new(ledger,0)?;
    grid.visit(false,ledger,cancel,|edge,q,p| {
        let part = f.pieces.as_slice()[edge];
        let carrier = f.carriers.as_slice()[part.carrier];
        let (on,cross) = ray::edge(g,carrier,part.endpoints,p)?;
        if on {
            hits.push([q,part.source],cancel)?;
        } else if cross!=0 {
            let jump = i128::from(cross).checked_mul(weight(index,part.source)?).ok_or_else(capacity_error)?;
            let value = &mut values.as_mut_slice()[q];
            *value = value.checked_add(jump).ok_or_else(capacity_error)?;
        }
        Ok(())
    })?;
    try_sort(hits.as_mut_slice(),|a,b| { observe(cancel)?; Ok(a.cmp(b)) })?;
    write(index,values.as_slice(),hits.as_slice(),ledger,cancel)
}

fn small(n:usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }

/// 每个点三个字，末尾再写一项终偏移。其后按行存原边号。
fn write<'l>(
    index:&PublishedRegionConnectivity<'_>, values:&[i128], hits:&[[usize;2]],
    ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<Buffer<'l,u32>> {
    let base = values.len().checked_mul(3).and_then(|x| x.checked_add(1)).ok_or_else(capacity_error)?;
    let mut words = Buffer::new(ledger,base.checked_add(hits.len()).ok_or_else(capacity_error)?)?;
    for _ in values {
        observe(cancel)?;
        words.extend(&[0,0,0],cancel)?;
    }
    words.push(0,cancel)?;
    let mut i = 0;
    for (q,&value) in values.iter().enumerate() {
        observe(cancel)?;
        let offset = small(words.len()-base)?;
        let mut last = None;
        while let Some(&[which,source]) = hits.get(i) {
            observe(cancel)?;
            if which!=q { break; }
            if last!=Some(source) {
                words.push(small(source)?,cancel)?;
                last = Some(source);
            }
            i += 1;
        }
        let pair = if let Some(id) = last {
            [0,small(index.piece(id).ok_or_else(rejected)?.closed)?]
        } else if value<=0 {
            let hole = value.checked_neg().ok_or_else(capacity_error)?;
            [0,u32::try_from(hole).map_err(|_| capacity_error())?]
        } else {
            require(value>=BASE)?;
            [u32::try_from(value/BASE).map_err(|_| capacity_error())?,(value%BASE) as u32]
        };
        words.as_mut_slice()[3*q..3*q+3].copy_from_slice(&[offset,pair[0],pair[1]]);
    }
    require(i==hits.len())?;
    words.as_mut_slice()[base-1] = small(words.len()-base)?;
    Ok(words)
}
