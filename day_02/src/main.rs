use std::fs;
use std::error::Error;
use std::collections::HashMap;

static SEQ: &str = "roygbv";


fn find_char_dist(cur_char: char, next_char: char) -> usize {
    let mut dist = 0;
    let mut start = false;
    let mut pos = SEQ.find(cur_char).expect("character invalid");
    let length = SEQ.chars().count();
    loop {
        let c =  SEQ.chars().nth(pos).expect("out of bounds");
        if c == next_char && start {
            break;
        }
        if c == cur_char {
            start = true;
        }
        dist += 1;
        pos += 1;
        if pos >= length {
            pos = 0usize;
        }
    }
    dist
}

fn find_total_dist(prog: &str) -> Option<usize>{
    let len = prog.chars().count();
    let mut dist = 0;
    for i in 0..len {
        let char1 = if i == 0 {'r'} else { prog.chars().nth(i-1)?};
        let char2 = prog.chars().nth(i)?;
        let char_dist = find_char_dist(char1, char2);
        dist += char_dist;
    }
    Some(dist)
}

fn char_counts(prog: &str) -> HashMap<char, usize> {
    let map: HashMap<char, usize> = prog.chars().fold(
        HashMap::new(), |mut acc, c| {
            *acc.entry(c).or_insert(0) += 1;
            acc
    });
    map
}

fn find_longest_path(prog: &str) -> usize {
    let map = char_counts(&prog);
    let mut used: Vec<char> = Vec::new();
    let mut cur_char = 'r';
    let seq_len = SEQ.chars().count();
    let mut dist = 0;
    let mut available: Vec<char> = map.iter().filter(|(k, _)| ! used.contains(k)).map(|(k, _)| *k).collect();
    let avail_len = available.len();
    while used.len() < avail_len {
        available = map.iter().filter(|(k, _)| ! used.contains(k)).map(|(k, _)| *k).collect();
        let mut max_dist = 0;
        let mut max_char = 'p';
        for char in available {
            let dist = find_char_dist(cur_char, char);
            if dist > max_dist {
                max_dist = dist;
                max_char = char;
            }
        }
        dist += (map.get(&max_char).expect("") -1) * 6 + max_dist;
        used.push(max_char);
        cur_char = max_char;
    }
    dist
}

fn main() -> Result<(), Box<dyn Error>> {
    let prog = fs::read_to_string("./src/input_1.txt")?;
    let dist = find_longest_path(&prog);
    println!("{:?}", dist);
    Ok(())
}
