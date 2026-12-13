//! 从冻结表反查原声明并检查局部连接。独立检查不排序，也不生成后继。
use super::*;
use cosmos_intersection::SourceDirection;

/// 原始片段到规范载体的方向恒定。边内只可能紧邻；换边必须经共享必要点。
fn adjacent(
    wire:&PublishedSupport,(a,i):(usize,usize),(b,j):(usize,usize),reverse:bool,
) -> Result<()> {
    if a==b { return require(if reverse { j+1==i } else { i+1==j }); }
    let x = wire.edge(a).ok_or_else(rejected)?;
    let y = wire.edge(b).ok_or_else(rejected)?;
    if reverse {
        require(i==0 && j+1==y.subinterval_count() && x.endpoints[0]==y.endpoints[1])
    } else {
        require(i+1==x.subinterval_count() && j==0 && x.endpoints[1]==y.endpoints[0])
    }
}

/// @brief 逐条对照线集实际来源，核销对应槽位，再按冻结次序独立检查各条链。
/// @pre 非空分段表已发布。map 是候选声明到记录位置的映射，不信任其顺序或覆盖性。
/// @post 每个来源至少一个块，连续铺满、方向不变，所有首行、总数均与真实切分一致。
/// @complexity 线性于实际声明和区间数，每声明一个核销位，失败时随调用归还。
pub(super) fn check(
    trace:&PublishedWireSourcePartition<'_>,words:&[u64],map:&[usize],cancel:CancellationToken<'_>,
    ledger:&ResourceLedger,
) -> Result<()> {
    let wire = trace.wire;
    let count = wire.source_count();
    let header = count.checked_add(1).ok_or_else(capacity_error)?;
    let (offsets,rows) = words.split_at_checked(header).ok_or_else(rejected)?;
    require(count>0 && offsets[0]==0 && rows.len()%4==0 && rows.len()/4==map.len())?;
    let mut seen = filled(ledger,map.len(),false,cancel)?;
    let mut ordinal = 0;
    let mut flat = 0;
    for edge in 0..wire.edge_count() {
        observe(cancel)?;
        let n = wire.edge(edge).ok_or_else(rejected)?.subinterval_count();
        for sub in 0..n {
            observe(cancel)?;
            let raw = wire.subinterval(edge,sub).ok_or_else(rejected)?;
            for (source,direction) in raw.sources() {
                observe(cancel)?;
                let &slot = map.get(ordinal).ok_or_else(rejected)?;
                let found = seen.as_mut_slice().get_mut(slot).ok_or_else(rejected)?;
                require(!*found)?;
                *found = true;
                let dir = u64::from(matches!(direction,SourceDirection::Reverse));
                require(rows[4*slot+1..4*slot+4]==[source as u64,flat as u64,dir])?;
                ordinal+=1;
            }
            flat+=1;
        }
    }
    // 核销次数等于槽数且每槽至多一次，故为双射。
    require(ordinal==map.len())?;
    drop(seen);
    let (dir,_,_) = trace.read().ok_or_else(rejected)?;
    require(flat==dir.len())?;
    let mut slot = 0;
    let mut end = 0usize;
    for source in 0..count {
        observe(cancel)?;
        let mut previous = None;
        require(offsets[source]==end as u64)?;
        while slot<map.len() && rows[4*slot+1]==source as u64 {
            observe(cancel)?;
            let row = &rows[4*slot..4*slot+4];
            require(row[0]==end as u64)?;
            let pair = dir.parent(row[2] as usize).ok_or_else(rejected)?;
            if let Some((last,orientation)) = previous {
                require(orientation==row[3])?;
                adjacent(wire,last,pair,row[3]!=0)?;
            }
            let span = trace.subinterval_range(pair.0,pair.1).ok_or_else(rejected)?;
            require(!span.is_empty())?;
            end = end.checked_add(span.len()).ok_or_else(capacity_error)?;
            previous = Some((pair,row[3]));
            slot+=1;
        }
        require(previous.is_some() && offsets[source+1]==end as u64)?;
    }
    require(slot==map.len())
}

/// @brief 从原始来源逐个核对轮廓尾表，不使用自持查找器或构造时的轮廓范围。
/// @pre 输入是同次已核线集，声明块已按实际声明数切出。每条轮廓非空。
/// @post 每个来源的所属轮廓、局部片号、首尾邻接和开闭均可由尾表无损恢复。
/// @complexity S 个来源、C 个轮廓，O(S log(C+1)) 时间，常数空间，按来源观察取消。
pub(super) fn contours(wire: &PublishedSupport, words: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    use cosmos_intersection::ContourClosure;
    let count = wire.contour_count();
    require(words.len() == count.checked_mul(2).ok_or_else(capacity_error)?)?;
    let mut first = 0;
    for contour in 0..count {
        observe(cancel)?;
        let at = 2 * contour;
        let closed = words[at + 1];
        require(words[at] == first as u64 && closed <= 1)?;
        let end = words.get(at + 2).copied().unwrap_or(wire.source_count() as u64);
        let end = usize::try_from(end).map_err(|_| rejected())?;
        require(first < end && end <= wire.source_count())?;
        for id in first..end {
            observe(cancel)?;
            let original = wire.source(id).ok_or_else(rejected)?;
            require(original.contour == contour && original.fragment == id - first)?;
            require(matches!(original.closure, ContourClosure::Closed) == (closed == 1))?;
            let previous = if id == first { (closed == 1).then_some(end - 1) } else { Some(id - 1) };
            let next = if id + 1 == end { (closed == 1).then_some(first) } else { Some(id + 1) };
            require(original.previous == previous && original.next == next)?;
        }
        first = end;
    }
    require(first == wire.source_count())
}
