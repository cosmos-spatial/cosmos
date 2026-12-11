use super::result::{ContourPassage, OriginalFragmentPosition};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Relation {
    Crossing([ContourPassage; 2]),
    Contact([ContourPassage; 2]),
    Overlap([OriginalFragmentPosition; 2]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Passage {
    Interior(OriginalFragmentPosition),
    Join([OriginalFragmentPosition; 2]),
    OpenStart(OriginalFragmentPosition),
    OpenEnd(OriginalFragmentPosition),
}
