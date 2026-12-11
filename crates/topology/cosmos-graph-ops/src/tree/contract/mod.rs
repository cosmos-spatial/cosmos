//! 07E私有受控完整宿主及其外部验证驱动，不增加公开生产接口。
mod host;
mod scan;
mod readback;
mod cost;
mod driver;
mod behavior;
mod resource;
mod lifecycle;
mod host_cost_contract;

use host::{Counts, Outcome};
