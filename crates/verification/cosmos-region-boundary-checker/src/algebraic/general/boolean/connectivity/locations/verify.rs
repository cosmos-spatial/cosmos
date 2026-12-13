//! 检查端按 x 从小到大维护竖向射线的严格远侧。内部号和闭号分别核对。
use super::*;

/// @pre 单调片与查询点的真实闭盒、事件全序和等值秩均已核验。
/// @post 每个非边界点归属与纵向绕数一致。每个命中原号均有真实经过，反之亦然。
/// @complexity 时间 O((N+K)log(N+1))，标记只按实际冻结的命中数计。
pub(super) fn check(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, index:&PublishedRegionConnectivity<'_>,
    grid:&Grid<'_>, words:&[u32], ledger:&ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let table = Table::read(grid.count(),words).ok_or_else(rejected)?;
    require(table.rows[0]==0 && table.rows[3*grid.count()] as usize==table.pieces.len())?;
    // 从实际边界恢复内部分量到闭材料的函数。检查端不合成生产方的双编号权。
    let mut owners = filled(ledger,index.interior_count(),usize::MAX,cancel)?;
    for i in 0..index.piece_count() {
        observe(cancel)?;
        let row = index.piece(i).ok_or_else(rejected)?;
        let slot = &mut owners.as_mut_slice()[row.interior];
        require(*slot==usize::MAX || *slot==row.closed)?;
        *slot = row.closed;
    }
    for q in 0..grid.count() {
        observe(cancel)?;
        match table.get(q).ok_or_else(rejected)? {
            Location::Interior { interior,closed } => {
                require(closed<index.closed_count() && owners.as_slice().get(interior)==Some(&closed))?;
            }
            Location::Complement { complement } => require(complement<=index.hole_count())?,
            Location::Boundary { closed,pieces } => {
                let mut previous = None;
                for &id in pieces {
                    observe(cancel)?;
                    require(previous.is_none_or(|x| x<id))?;
                    require(index.piece(id as usize).is_some_and(|row| row.closed==closed))?;
                    previous = Some(id);
                }
            }
        }
    }
    drop(owners);
    let mut values = filled(ledger,grid.count(),0i128,cancel)?;
    vertical(g,f,index,grid,values.as_mut_slice(),ledger)?;
    let mut found = filled(ledger,table.pieces.len(),false,cancel)?;
    grid.visit(true,ledger,cancel,|edge,q,p| {
        let piece = f.pieces.as_slice()[edge];
        let (on,d) = ray::positive_y(g,f.carriers.as_slice()[piece.carrier],piece.endpoints,p)?;
        if on {
            let Location::Boundary { pieces,.. } = table.get(q).ok_or_else(rejected)? else {
                return Err(rejected());
            };
            let id = u32::try_from(piece.source).map_err(|_| capacity_error())?;
            let pos = pieces.binary_search(&id).map_err(|_| rejected())?;
            found.as_mut_slice()[table.rows[3*q] as usize+pos] = true;
        } else if d!=0 {
            let term = difference(index,piece)?.checked_mul(i128::from(d)).ok_or_else(capacity_error)?;
            let value = &mut values.as_mut_slice()[q];
            *value = value.checked_add(term).ok_or_else(capacity_error)?;
        }
        Ok(())
    })?;
    for &hit in found.as_slice() { observe(cancel)?; require(hit)?; }
    for (q,&v) in values.as_slice().iter().enumerate() {
        observe(cancel)?;
        match table.get(q).ok_or_else(rejected)? {
            Location::Interior { interior,.. } => require(v==interior as i128+1)?,
            Location::Complement { complement } => require(v== -(complement as i128))?,
            Location::Boundary { .. } => {}
        }
    }
    Ok(())
}

fn difference(index:&PublishedRegionConnectivity<'_>, piece:Fragment) -> Result<i128> {
    let row = index.piece(piece.source).ok_or_else(rejected)?;
    Ok(row.interior as i128+1+row.complement as i128)
}

/// 竖向射线的半开横区间含左不含右，故同 x 的低端和高端都处理完才读查询。
/// 严格更高的片下界才进入远侧和。盒中点另由交换两轴后的闭盒访问核对。
fn vertical(
    g:&mut Geometry<'_, '_>, f:&Fragments<'_>, index:&PublishedRegionConnectivity<'_>,
    grid:&Grid<'_>, values:&mut [i128], ledger:&ResourceLedger,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let events = grid.x.events();
    let n = grid.y.events().len();
    let mut tree = Tree::new(ledger,n,cancel)?;
    let mut start = 0;
    while start<events.len() {
        observe(cancel)?;
        let level = grid.x.level(events[start]);
        let mut end = start;
        while end<events.len() && grid.x.level(events[end])==level {
            observe(cancel)?;
            let event = events[end];
            end += 1;
            let id = event/2;
            if id>=f.pieces.len() { continue; }
            let piece = f.pieces.as_slice()[id];
            let [a,b] = piece.endpoints;
            let weight = difference(index,piece)?;
            let jump = match g.cmp(a[0],b[0])? {
                Ordering::Equal => continue,
                Ordering::Less => -weight,
                Ordering::Greater => weight,
            };
            tree.add(grid.y.level(2*id),if event%2==0 { jump } else { -jump })?;
        }
        let total = tree.prefix(n)?;
        for &event in &events[start..end] {
            observe(cancel)?;
            let id = event/2;
            if event%2!=0 || id<f.pieces.len() { continue; }
            values[id-f.pieces.len()] = total.checked_sub(tree.prefix(grid.y.level(event))?).ok_or_else(capacity_error)?;
        }
        start = end;
    }
    Ok(())
}
