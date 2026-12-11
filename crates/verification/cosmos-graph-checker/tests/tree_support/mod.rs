#![allow(dead_code)]
#[path = "../support/common.rs"]
mod common;
#[path = "../support/copy.rs"]
mod copy;
#[path = "../support/cost.rs"]
pub mod copy_cost;
pub mod cost;
pub mod host;
pub mod driver;

pub struct Kind;
