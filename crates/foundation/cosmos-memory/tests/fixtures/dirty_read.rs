use cosmos_memory::{Bitmap, Dirty};
fn reject_read(bitmap: Bitmap<'_, Dirty>) {
    let _ = bitmap.test(0);
}
fn main() {}
