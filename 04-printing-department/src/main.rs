use std::str::FromStr;

use printing_department::Warehouse;

fn main() {
    const INPUT: &str = include_str!("../input");

    let mut wh = Warehouse::from_str(INPUT).unwrap();

    let count = wh.count_and_remove_accessible_rolls();

    println!("Accessible rolls: {count}");
}
