//! RBF09G具名资源宿主及独立验证；不是公开业务入口或机器栈证据。
pub mod inputs;
pub mod planning;
pub mod host;
pub mod finish;
pub mod cost;
pub mod fixtures;
#[cfg(test)]
mod behavior;
#[cfg(test)]
mod resource;
#[cfg(test)]
mod reference;
#[cfg(test)]
mod stage;
#[cfg(test)]
mod stage_cost;
#[cfg(test)]
mod mutations;
#[cfg(test)]
mod reference_arithmetic;
#[cfg(test)]
mod reference_schema;
#[cfg(test)]
mod reference_check;
#[cfg(test)]
mod reference_read;
#[cfg(test)]
mod reference_publish;

#[cfg(test)]
mod reference_host;
#[cfg(test)]
mod reference_stage;

#[cfg(test)]
mod terminal_entry;
#[cfg(test)]
mod read_rich;
