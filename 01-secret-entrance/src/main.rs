use secret_entrance::DialPosition;

const INPUT: &str = include_str!("../input");

fn main() {
    // The dial starts by pointing at 50.
    let mut dial = DialPosition::new(50);

    dial.process(INPUT).expect("unable to read input");

    println!("Password is {}!", dial.zero_rest);
    println!("0x434C49434B Password is {}!", dial.zero_click);
}
