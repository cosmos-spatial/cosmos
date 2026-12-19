//! 以同一份冻结字核对身份映射、矩阵、冲突、关联及两种有序点对。
use super::{Object, SceneRule, evaluate::Table, image::{self, Image, split}, word};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_region_boundary::scene;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};

pub(super) fn bind(
    image: Image<'_>, objects: &[Object<'_>], rules: &[SceneRule], radius: u64, candidates: u64,
    table: &Table<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(image.objects == objects.len() && image.rules == rules.len()
        && image.pairs == table.rows.len() && image.candidates == candidates && image.radius == radius)?;
    for (i, &(id, _)) in objects.iter().enumerate() {
        observe(cancel)?;
        require(image.id(i) == Some(id))?;
        let mut previous = None;
        for &index in image.incident(i).ok_or_else(rejected)? {
            observe(cancel)?;
            let row = table.rows.as_slice().get(index as usize).ok_or_else(rejected)?;
            require(previous.is_none_or(|old| old < index) && row.pair.contains(&word(i)?))?;
            previous = Some(index);
        }
    }
    // 目录正好 2K 个槽，每项属于该行的两端之一，且同一端不会重复，故两端各一次。
    for (i, &rule) in rules.iter().enumerate() {
        observe(cancel)?;
        require(image.rule(i) == Some(rule))?;
    }
    let (mut start, mut proof) = (0, 0);
    for (i, original) in table.rows.as_slice().iter().enumerate() {
        observe(cancel)?;
        let row = image.row(i).ok_or_else(rejected)?;
        require(row.pair == original.pair && row.matrix == original.matrix && row.order == original.order
            && row.hits == original.hits && row.proof == original.proof)?;
        require(row.hits[0] == start && start <= row.hits[1] && row.proof[0] == proof
            && proof <= row.proof[1] && row.proof[1] <= row.proof[2])?;
        require((proof != row.proof[1]) == row.order.is_some())?;
        start = row.hits[1];
        proof = row.proof[2];
    }
    require(start as usize == image.hits.len() && proof as usize == image.data.len())?;
    for (actual, source) in [(image.hits, table.conflicts.as_slice()), (image.data, table.witnesses.as_slice())] {
        require(actual.len() == source.len())?;
        for (a, b) in actual.chunks(256).zip(source.chunks(256)) {
            observe(cancel)?;
            require(a == b)?;
        }
    }
    Ok(())
}

/// @brief 按本次行序制作单个自持冻结目录，准备提交前独立解码绑定。
/// @complexity O(N+Q+K+C+W) 时间和存储，分别为对象、规则、结果行、冲突及见证字数。
/// @post 暂存与新载荷同时受账限制。任何失败不会使输入、临时点对或部分行移交。
pub(super) fn freeze<'l>(
    objects: &[Object<'_>], rules: &[SceneRule], radius: u64, candidates: u64, table: &Table<'_>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let rows = table.rows.as_slice();
    let incidence = scene::incidence(objects.len(), rows.len(), |i| rows[i].pair, ledger, cancel)?;
    let parts = [
        (objects.len(), 2), (rules.len(), image::RULE), (incidence.as_slice().len(), 1),
        (rows.len(), image::PAIR), (table.conflicts.len(), 1), (table.witnesses.len(), 1),
    ];
    let count = parts.into_iter().try_fold(image::HEADER, |n, (words, size)| {
        n.checked_add(words.checked_mul(size)?)
    }).ok_or_else(capacity_error)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(count as u64)?)?;
    let mut loan = buffer.loan();
    let mut write = |src: &[u32]| -> Result<()> {
        for block in src.chunks(256) {
            observe(cancel)?;
            for &v in block { loan.append(v)?; }
        }
        Ok(())
    };
    write(&[word(objects.len())?, word(rules.len())?, word(rows.len())?, word(table.conflicts.len())?])?;
    write(&split(candidates))?;
    write(&split(radius))?;
    for &(id, _) in objects { write(&split(id))?; }
    for &rule in rules { write(&image::rule_words(rule))?; }
    write(incidence.as_slice())?;
    for &row in rows { write(&image::pair_words(row))?; }
    write(table.conflicts.as_slice())?;
    write(table.witnesses.as_slice())?;
    let frozen = buffer.freeze(count).map_err(|(e, _)| e)?;
    bind(Image::read(frozen.as_slice())?, objects, rules, radius, candidates, table, cancel)?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}
