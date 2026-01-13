use std::str::FromStr;

use cafeteria::Cafeteria;

fn main() {
    const INPUT: &str = include_str!("../input");

    let cafe = Cafeteria::from_str(INPUT).unwrap();
    let count = cafe.count_fresh_range();

    println!("Fresh ranges: {count}");
}
