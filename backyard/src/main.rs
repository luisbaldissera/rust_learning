pub mod garden;

use crate::garden::vegetables::Aspargus;

fn main() {
    let t = Aspargus {};
    println!("Plant: {t:?}");
}
