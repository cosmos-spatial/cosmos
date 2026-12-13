//! 从有向来源子区间恢复每个原始片段的行进序。不同来源始终隔离。
use super::*;
use cosmos_intersection::{SourceDirection,try_sort};

#[derive(Clone,Copy)]
pub(super) struct Claim {
    source:usize,
    flat:usize,
    reverse:bool,
    head:usize,
    tail:usize,
    ordinal:usize,
}

/// 边内切口以其后一子区间的展平号命名，和跨边连接的必要点号分域。
fn collect<'l>(
    wire:&PublishedSupport,dir:Directory<'_>,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
) -> Result<Buffer<'l,Claim>> {
    let mut claims = Buffer::new(ledger,dir.len())?;
    for edge in 0..wire.edge_count() {
        observe(cancel)?;
        let ends = wire.edge(edge).ok_or_else(rejected)?.endpoints;
        let parts = dir.range(edge).ok_or_else(rejected)?;
        let mut prev = ends[0];
        let end = parts.end;
        for (sub,flat) in parts.enumerate() {
            observe(cancel)?;
            let next = if flat+1==end { ends[1] }
                else { wire.point_count().checked_add(flat+1).ok_or_else(capacity_error)? };
            let interval = wire.subinterval(edge,sub).ok_or_else(rejected)?;
            for (source,direction) in interval.sources() {
                observe(cancel)?;
                let reverse = matches!(direction,SourceDirection::Reverse);
                let (head,tail) = if reverse { (next,prev) } else { (prev,next) };
                claims.push(Claim { source,flat,reverse,head,tail,ordinal:claims.len() },cancel)?;
            }
            prev = next;
        }
    }
    Ok(claims)
}

/// 每个来源是单条非闭简单片。按有向起点建立稀疏后继，唯一无前驱项即为链头。
/// 一条优弧可以先后两次经过同一规范边的不同子区间，不对边号去重。
fn chains<'l>(
    claims:&mut [Claim],sources:usize,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
) -> Result<BudgetedScratch<'l,usize>> {
    try_sort(claims,|a,b| {
        observe(cancel)?;
        Ok((a.source,a.head).cmp(&(b.source,b.head)))
    })?;
    let n = claims.len();
    let mut next = filled(ledger,n,n,cancel)?;
    let mut incoming = filled(ledger,n,false,cancel)?;
    for (i,c) in claims.iter().enumerate() {
        observe(cancel)?;
        if i>0 {
            let p = claims[i-1];
            require((p.source,p.head)!=(c.source,c.head))?;
        }
        if let Ok(j) = claims.binary_search_by_key(&(c.source,c.tail),|c| (c.source,c.head)) {
            require(!incoming.as_slice()[j])?;
            incoming.as_mut_slice()[j] = true;
            next.as_mut_slice()[i] = j;
        }
    }
    let mut order = BudgetedScratch::try_allocate(ledger,n)?;
    let mut end = 0;
    for source in 0..sources {
        observe(cancel)?;
        let start = end;
        let mut head = None;
        while end<n && claims[end].source==source {
            observe(cancel)?;
            if !incoming.as_slice()[end] { require(head.replace(end).is_none())?; }
            end+=1;
        }
        let mut at = head.ok_or_else(rejected)?;
        for _ in start..end {
            observe(cancel)?;
            require((start..end).contains(&at))?;
            order.push(at)?;
            at = next.as_slice()[at];
        }
        require(at==n)?;
    }
    require(end==n && order.as_slice().len()==n)?;
    Ok(order)
}

/// @brief 按来源号和有向链冻结声明级目录。原声明到块号的映射只作核验依据。
/// @pre 来源表、规范区间和各区间的材料分段表已经发布。
/// @post 来源数加一个前缀终点，之后每声明四字，保存首行、来源、展平区间和方向。
/// 自持路径在声明后另存每轮廓的首来源号和原开闭声明，空线无目录。
/// @complexity J 条声明，排序和查找 O(J log(J+1))，空间 O(J)，不按展开长度分配。
pub(super) fn build<'l>(
    trace:&PublishedWireSourcePartition<'_>,cancel:CancellationToken<'_>,ledger:&'l ResourceLedger,
    keep_contours: bool,
) -> Result<(PreparedResult<'l,u64>,BudgetedScratch<'l,usize>)> {
    let (dir,table,_) = trace.read().ok_or_else(rejected)?;
    let sources = trace.wire.source_count();
    let mut claims = collect(trace.wire,dir,cancel,ledger)?;
    let order = chains(claims.as_mut_slice(),sources,cancel,ledger)?;
    let n = claims.len();
    let contours = if keep_contours { trace.wire.contour_count() } else { 0 };
    let extra = contours.checked_mul(2).ok_or_else(capacity_error)?;
    let size = n.checked_mul(4).and_then(|v| v.checked_add(sources))
        .and_then(|v| v.checked_add(extra))
        .and_then(|v| v.checked_add(1)).ok_or_else(capacity_error)?;
    let mut map = filled(ledger,n,n,cancel)?;
    let mut out = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(size as u64)?)?;
    let mut loan = out.loan();
    let mut total = 0usize;
    let mut previous = None;
    for (slot,&id) in order.as_slice().iter().enumerate() {
        observe(cancel)?;
        let c = claims.as_slice()[id];
        if previous!=Some(c.source) {
            loan.append(total as u64)?;
            previous = Some(c.source);
        }
        let len = table.range(c.flat).ok_or_else(rejected)?.len();
        total = total.checked_add(len).ok_or_else(capacity_error)?;
        map.as_mut_slice()[c.ordinal] = slot;
    }
    loan.append(total as u64)?;
    let mut start = 0usize;
    for &id in order.as_slice() {
        observe(cancel)?;
        let c = claims.as_slice()[id];
        loan.append(start as u64)?;
        loan.append(c.source as u64)?;
        loan.append(c.flat as u64)?;
        loan.append(u64::from(c.reverse))?;
        start = start.checked_add(table.range(c.flat).ok_or_else(rejected)?.len()).ok_or_else(capacity_error)?;
    }
    for contour in 0..contours {
        observe(cancel)?;
        let ids = trace.wire.contour_source_range(contour).ok_or_else(rejected)?;
        let first = trace.wire.source(ids.start).ok_or_else(rejected)?;
        loan.append(ids.start as u64)?;
        loan.append(u64::from(matches!(first.closure, cosmos_intersection::ContourClosure::Closed)))?;
    }
    let frozen = out.freeze(size).map_err(|(e,_)| e)?;
    let words = frozen.try_prepare_shared().map_err(|(e,_)| e)?;
    Ok((words,map))
}
