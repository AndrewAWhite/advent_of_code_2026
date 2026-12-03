use std::io::{self, BufRead, BufReader};
use std::fs::File;
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let reader = BufReader::new(File::open("src/input_1.txt")?);
    let mut counts = HashMap::new();

    for line in reader.lines() {
        let num = line?.parse::<i32>().expect("Invalid number");
        *counts.entry(num).or_insert(0usize) += 1;
    }

    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_unstable_by_key(|&(_, count)| count);

    let q1: i64 = counts.iter()
        .rev()
        .take(3)
        .map(|&(num, _)| i64::from(num))
        .product();

    let q2: i64 = counts.iter()
        .take(3)
        .map(|&(num, _)| i64::from(num))
        .product();

    println!("{q1}");
    println!("{q2}");

    Ok(())
}