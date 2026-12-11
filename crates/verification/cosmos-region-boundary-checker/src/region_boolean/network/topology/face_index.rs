use super::{BudgetedScratch, CancellationToken, Execution, Result, as_word, capacity_error, observe, rejected, require, size_of};

fn belongs(left: usize, right: usize) -> bool { left != 0 && left != right }

pub(super) fn count(left: &[usize], cancel: CancellationToken<'_>) -> Result<usize> {
    require(left.len() % 2 == 0)?;
    let mut total = 0usize;
    for pair in left.chunks_exact(2) {
        observe(cancel)?;
        let [a, b] = [pair[0], pair[1]];
        total += usize::from(belongs(a, b)) + usize::from(belongs(b, a));
    }
    Ok(total)
}

/// 每个有界左面保存真实分界的连续片，行内按规范半边号升序，桥没有分界项。
pub(super) fn write(
    execution: &Execution<'_, '_>, words: &mut [u32], table: usize, halves: usize, faces: usize,
) -> Result<()> {
    let cancel = execution.cancel;
    let (header, directory) = words.split_at_mut(table);
    let (offsets, entries) = directory.split_at_mut(faces + 1);
    let counts = execution.slots::<usize>(faces)?;
    let mut offset_slots = counts;
    let offsets_work = offset_slots.as_mut_slice();
    for half in 0..halves {
        observe(cancel)?;
        let left = header[2 * half + 1] as usize;
        let right = header[2 * (half ^ 1) + 1] as usize;
        if belongs(left, right) {
            *offsets_work.get_mut(left).ok_or_else(rejected)? += 1;
        }
    }
    let first = table.checked_add(faces + 1).ok_or_else(capacity_error)?;
    let mut end = first;
    for (face, count) in offsets_work.iter_mut().enumerate() {
        observe(cancel)?;
        offsets[face] = as_word(end)?;
        let start = end;
        end = end.checked_add(*count).ok_or_else(capacity_error)?;
        *count = start - first;
    }
    require(end - first == entries.len())?;
    offsets[faces] = as_word(end)?;
    for half in 0..halves {
        observe(cancel)?;
        let left = header[2 * half + 1] as usize;
        let right = header[2 * (half ^ 1) + 1] as usize;
        if belongs(left, right) {
            let cursor = offsets_work.get_mut(left).ok_or_else(rejected)?;
            *entries.get_mut(*cursor).ok_or_else(rejected)? = as_word(half)?;
            *cursor += 1;
        }
    }
    Ok(())
}

/// 从冻结字直接读取单个面的实际分界切片，O(1) 取两个偏移。
pub(in crate::region_boolean::network) fn face_boundary(words: &[u32], table: usize, face: usize) -> Result<&[u32]> {
    let at = table.checked_add(face).ok_or_else(capacity_error)?;
    let [from, to] = [*words.get(at).ok_or_else(rejected)?, *words.get(at + 1).ok_or_else(rejected)?];
    words.get(from as usize..to as usize).ok_or_else(rejected)
}

pub(super) fn verify(
    execution: &Execution<'_, '_>, words: &[u32], table: usize, halves: usize, faces: usize,
) -> Result<()> {
    let cancel = execution.cancel;
    let first = table + faces + 1;
    require(words[table] as usize == first && words[table + faces] as usize == words.len())?;
    let mut actual = 0usize;
    for face in 0..faces {
        observe(cancel)?;
        let row = face_boundary(words, table, face)?;
        require((face == 0) == row.is_empty())?;
        let mut previous = None;
        for &half in row {
            observe(cancel)?;
            let half = half as usize;
            require(half < halves && previous.is_none_or(|before| before < half))?;
            let left = words[2 * half + 1] as usize;
            let right = words[2 * (half ^ 1) + 1] as usize;
            require(left == face && left != right)?;
            previous = Some(half);
            actual += 1;
        }
    }
    // 同一半边只有一个真实左面。每行严格递增，再与逐对半边的独立数量相等，即完整覆盖。
    let mut expected = 0;
    for pair in words[..2 * halves].chunks_exact(4) {
        observe(cancel)?;
        let [a, b] = [pair[1] as usize, pair[3] as usize];
        expected += usize::from(belongs(a, b)) + usize::from(belongs(b, a));
    }
    require(actual == expected && actual == words.len() - first)
}

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [BudgetedScratch<'_, usize>; 3], [&[u32]; 4], [&mut [u32]; 4],
        [&mut [usize]; 2], [Result<&[u32]>; 2], [usize; 24], [CancellationToken<'_>; 5], [Result<()>; 4],
    )>() as u64
}
