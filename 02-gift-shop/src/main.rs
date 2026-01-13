use gift_shop::ProductIDList;

fn main() {
    const LINE: &str = include_str!("../input");

    let list = ProductIDList::from_input(LINE).unwrap();

    let sum = list.sum_invalid_ids();

    println!("Sum of invalid IDs: {sum}");
}
