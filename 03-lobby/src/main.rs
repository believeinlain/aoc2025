use std::str::FromStr;

use lobby::BatteryBanks;

fn main() {
    const INPUT: &str = include_str!("../input");

    let banks = BatteryBanks::from_str(INPUT).unwrap();
    let output = banks.max_joltage(12);

    println!("Max Joltage: {output}");
}
