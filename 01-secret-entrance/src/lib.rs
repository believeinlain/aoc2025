use anyhow::anyhow;

#[derive(Debug)]
pub struct DialPosition {
    /// Current value the dial is pointing to
    pos: usize,
    /// Number of times the dial has been pointing at 0 after any rotation
    pub zero_rest: usize,
    /// Number of times the dial has been pointing at 0 after any click
    pub zero_click: usize,
}
impl DialPosition {
    pub fn new(pos: usize) -> Self {
        println!("The dial starts by pointing at {pos}.");
        Self {
            pos,
            zero_rest: 0,
            zero_click: 0,
        }
    }
    pub fn right(&mut self, n: usize) -> &mut Self {
        for _ in 0..n {
            if self.pos == 99 {
                self.pos = 0;
            } else {
                self.pos += 1;
            }
            if self.pos == 0 {
                self.zero_click += 1;
            }
        }
        if self.pos == 0 {
            self.zero_rest += 1;
        }
        println!("The dial is rotated R{n} to point at {}.", self.pos);
        self
    }
    pub fn left(&mut self, n: usize) -> &mut Self {
        for _ in 0..n {
            if self.pos == 0 {
                self.pos = 99;
            } else {
                self.pos -= 1;
            }
            if self.pos == 0 {
                self.zero_click += 1;
            }
        }
        if self.pos == 0 {
            self.zero_rest += 1;
        }
        println!("The dial is rotated L{n} to point at {}.", self.pos);
        self
    }
    pub fn process(&mut self, input: &str) -> Result<&mut Self, anyhow::Error> {
        for line in input.lines() {
            let (dir, num) = line.trim().split_at(1);
            let n = num
                .trim()
                .parse()
                .map_err(|err| anyhow!("unable to parse {num}: {err}"))?;
            match dir {
                "L" => {
                    self.left(n);
                }
                "R" => {
                    self.right(n);
                }
                _ => {
                    Err(anyhow!("invalid direction: {dir}"))?;
                }
            }
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::DialPosition;

    #[test]
    fn specs() {
        // So, if the dial were pointing at 11, a rotation of R8 would cause the dial to point at 19.
        let mut dial = DialPosition::new(11);
        dial.right(8);
        assert_eq!(dial.pos, 19);
        // After that, a rotation of L19 would cause it to point at 0.
        dial.left(19);
        assert_eq!(dial.pos, 0);
        assert_eq!(dial.zero_rest, 1);

        // So, if the dial were pointing at 5, a rotation of L10 would cause it to point at 95.
        let mut dial = DialPosition::new(5);
        dial.left(10);
        assert_eq!(dial.pos, 95);
        // After that, a rotation of R5 could cause it to point at 0.
        dial.right(5);
        assert_eq!(dial.pos, 0);
        assert_eq!(dial.zero_rest, 1);
    }

    #[test]
    fn test_input() {
        const TEST_INPUT: &str = "L68
            L30
            R48
            L5
            R60
            L55
            L1
            L99
            R14
            L82";

        let mut dial = DialPosition::new(50);
        dial.process(TEST_INPUT).unwrap();

        assert_eq!(dial.pos, 32);
        assert_eq!(dial.zero_rest, 3);
        assert_eq!(dial.zero_click, 6);
    }

    #[test]
    fn extra() {
        // Test R>100
        let mut dial = DialPosition::new(50);
        dial.right(135);
        assert_eq!(dial.pos, 85);

        // Test L>100
        let mut dial = DialPosition::new(50);
        dial.left(201);
        assert_eq!(dial.pos, 49);
    }
}
