use std::str::FromStr;

use trash_compactor::Homework;

fn main() {
    const INPUT: &str = include_str!("../input");

    let hw = Homework::from_str(INPUT).unwrap();

    let total = hw.total_sum().unwrap();

    println!("Total sum: {total}");
}
