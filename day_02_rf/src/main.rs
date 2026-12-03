use std::fs;
use std::error::Error;

const SEQ: &str = "roygbv";

fn find_longest_path(prog: &str) -> usize {
    let len = SEQ.len();
    let mut count = 0;
    let mut max_loss = 0;

    for c in prog.chars() {
        let pos = SEQ.find(c).expect("invalid character");
        let loss = (len - pos) % len;

        max_loss = max_loss.max(loss);
        count += 1;
    }

    count * len - max_loss
}

fn main() -> Result<(), Box<dyn Error>> {
    let prog = fs::read_to_string("./src/input_1.txt")?;
    println!("{}", find_longest_path(prog.trim()));

    Ok(())
}