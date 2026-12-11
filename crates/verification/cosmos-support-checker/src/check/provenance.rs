use crate::{
    error::{observe, rejected, require},
    payload::Payload,
};
use cosmos_foundation::Result;
use cosmos_intersection::{CanonicalCarrier, SourceDirection, try_sort};
use core::cmp::Ordering::{Equal, Greater, Less};
use super::{Numbers, input::{Input, pack, source_interval, unpack}};

/// @brief 先证每条候选边由正向闭子区间平铺，再从原始出现侧独立证每个出现恰好铺满。
/// @pre 点、载体和规范边端点编号由冻结载荷读取，输入映射从权威轮廓生成。
/// @post 每个声明存在于该原始载体且方向真实。每个候选开间至少有一个来源，每个
/// 原始非零开间恰好由该出现的记录覆盖一次。同载体候选开间互斥还须另核。
/// @complexity J 条来源声明、P 条子区间，O((P+J log(J+1)) L³) 时间及 O(J) 索引。
/// @note 圆上每次在当前闭区间的首端重新起算一圈，严格单调且不超末端，排除多绕一圈。
pub(super) fn verify(
    data: Payload<'_>,
    input: &Input<'_, '_, '_, '_>,
    claims: &mut [u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let mut next_piece = 0;
    let mut written = 0;
    for index in 0..data.shape.edges {
        observe(numbers.cancel)?;
        let edge = data.edge(index)?;
        require(edge.first_piece == next_piece && edge.piece_count != 0)?;
        let limit = next_piece.checked_add(edge.piece_count).ok_or_else(rejected)?;
        require(limit <= data.shape.pieces)?;
        let carrier = numbers.carrier(edge.carrier)?;
        let circle = carrier.circle();
        let start = data.point(edge.endpoints[0])?;
        let end = data.point(edge.endpoints[1])?;
        numbers.on_carrier(start, carrier.view())?;
        numbers.on_carrier(end, carrier.view())?;
        require(numbers.after(start, start, end, circle)? == Less)?;
        let mut cursor = start;
        while next_piece < limit {
            observe(numbers.cancel)?;
            let piece = data.piece(next_piece)?;
            let [lo, hi] = piece.endpoints;
            numbers.on_carrier(lo, carrier.view())?;
            numbers.on_carrier(hi, carrier.view())?;
            require(numbers.points(cursor, lo, None)? == Equal)?;
            require(numbers.after(start, lo, hi, circle)? == Less)?;
            require(numbers.after(start, hi, end, circle)? != Greater)?;
            require(!piece.claims.is_empty())?;
            for row in piece.claims.chunks_exact(2) {
                observe(numbers.cancel)?;
                require(row[1] <= 1)?;
                let source = row[0] as usize;
                let original = input.get(source)?;
                let (_, direction) = source_interval(original, numbers)?;
                require(row[1] == u32::from(direction == SourceDirection::Reverse))?;
                require(numbers.predicates.carriers(original.into(), carrier.view())? == Equal)?;
                *claims.get_mut(written).ok_or_else(rejected)? = pack(source, next_piece)?;
                written += 1;
            }
            cursor = hi;
            next_piece += 1;
        }
        require(numbers.points(cursor, end, None)? == Equal)?;
    }
    require(next_piece == data.shape.pieces && written == claims.len())?;
    sort_claims(data, input, claims, numbers)?;
    verify_sources(data, input, claims, numbers)
}

fn sort_claims(
    data: Payload<'_>,
    input: &Input<'_, '_, '_, '_>,
    claims: &mut [u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    try_sort(claims, |&left, &right| {
        observe(numbers.cancel)?;
        let (l, lp) = unpack(left);
        let (r, rp) = unpack(right);
        if l != r {
            return Ok(l.cmp(&r));
        }
        let original = input.get(l)?;
        let ([start, _], _) = source_interval(original, numbers)?;
        let circle = as_circle(original.into());
        numbers.after(start, data.piece(lp)?.endpoints[0], data.piece(rp)?.endpoints[0], circle)
    })
}

fn verify_sources(
    data: Payload<'_>,
    input: &Input<'_, '_, '_, '_>,
    claims: &[u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let mut remaining = claims.iter().copied().map(unpack).peekable();
    for source in 0..input.len() {
        observe(numbers.cancel)?;
        let original = input.get(source)?;
        let ([start, end], _) = source_interval(original, numbers)?;
        let circle = as_circle(original.into());
        let mut cursor = start;
        while let Some((_, piece)) = remaining.next_if(|(owner, _)| *owner == source) {
            observe(numbers.cancel)?;
            let [lo, hi] = data.piece(piece)?.endpoints;
            require(numbers.points(cursor, lo, None)? == Equal)?;
            require(numbers.after(start, lo, hi, circle)? == Less)?;
            require(numbers.after(start, hi, end, circle)? != Greater)?;
            cursor = hi;
        }
        require(numbers.points(cursor, end, None)? == Equal)?;
    }
    require(remaining.next().is_none())
}

fn as_circle<'a, 'n, 'd>(carrier: CanonicalCarrier<'a, 'n, 'd>) -> Option<cosmos_intersection::RationalCircleInput<'a, 'n, 'd>> {
    match carrier {
        CanonicalCarrier::Circle(circle) => Some(circle),
        CanonicalCarrier::Line(_) => None,
    }
}
