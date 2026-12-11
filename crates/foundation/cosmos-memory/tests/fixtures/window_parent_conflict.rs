use cosmos_memory::write_window;
fn main() {
    let mut values = [1u64,2];
    let child = write_window(&mut values,0,1).unwrap();
    values[1] = 9;
    child[0] = 3;
}
