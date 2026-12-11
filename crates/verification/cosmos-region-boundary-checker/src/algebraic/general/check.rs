//! 使用原始有向出现和真实子边检查排列证据，不调用构造排列。
mod coverage;
mod blocks;
mod embedding;
pub(super) use embedding::check as embedding;
pub(super) use embedding::check_pair as embedding_pair;
pub(super) use embedding::check_roles as embedding_roles;
pub(super) use blocks::check as blocks;
pub(super) use blocks::{check_carriers,verify_original};
pub(super) use blocks::{verify_cap,verify_closed,verify_sector,verify_strip};
pub(super) use blocks::check_open;
