use std::io::{self, BufReader};
use std::io::prelude::*;
use std::fs::File;
use std::collections::HashMap;

fn q1() -> io::Result<()> {
    let f = File::open("src/input_1.txt")?;
    let reader = BufReader::new(f);
    
    let lines: Vec<String> = 
            reader.lines()
            .map(|l| l.expect("Could not parse line"))
            .collect();

    let mut counts: Vec<(&String, i32)> = lines.iter()
            .fold(
                HashMap::new(), |mut acc, l| {
                    *acc.entry(l).or_insert(0) += 1;
                    acc
                }
            )
            .into_iter()
            .collect();

    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let res: i32 = counts.iter().map(|kv| kv.0.parse::<i32>().unwrap()).take(3).product();

    println!("{}", res);

    Ok(())
}

fn q2() -> io::Result<()> {
    let f = File::open("src/input_1.txt")?;
    let reader = BufReader::new(f);
    
    let lines: Vec<String> = 
            reader.lines()
            .map(|l| l.expect("Could not parse line"))
            .collect();

    let mut counts: Vec<(&String, i32)> = lines.iter()
            .fold(
                HashMap::new(), |mut acc, l| {
                    *acc.entry(l).or_insert(0) += 1;
                    acc
                }
            )
            .into_iter()
            .collect();

    counts.sort_by(|a, b| a.1.cmp(&b.1));

    let res: i32 = counts.iter().map(|kv| kv.0.parse::<i32>().unwrap()).take(3).product();

    println!("{}", res);

    Ok(())
}

fn main() -> io::Result<()> {
    q1()?;
    q2()
}