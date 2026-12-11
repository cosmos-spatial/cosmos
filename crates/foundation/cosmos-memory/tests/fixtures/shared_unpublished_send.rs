use cosmos_memory::{PreparedControl,UniqueShared};

fn need_send<T: Send>() {}
fn main() {
    need_send::<PreparedControl<u32>>();
    need_send::<UniqueShared<u32>>();
}
