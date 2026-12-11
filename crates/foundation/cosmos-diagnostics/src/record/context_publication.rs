//! 发布状态只形成提供者已有分类，不签发发布资格。

use crate::{FormationFailure as F, facts::Publication};
use super::{storage::{Cursor, Line}, append::optional_enum, mapping_location::map_publication, text::LABEL_PUBLICATION};

/// 固定单行，时间和额外空间O(1)，无共享状态或保留借用。
pub(crate) fn form_publication(publication: Publication, cursor: &mut Cursor<'_>, line: &mut Line) -> Result<bool, F> {
    let text = map_publication(publication);
    let step = optional_enum(cursor, line, LABEL_PUBLICATION, text);
    step
}
