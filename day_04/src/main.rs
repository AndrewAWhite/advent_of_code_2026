use std::fs;


fn seq_to_candidate(candidate_seq: &Vec<char>, length: usize) -> String {
    let mut candidate: Vec<char> = Vec::new();
    let mut i = 0;
    loop {
        if candidate.len() == length {
            break;
        }
        candidate.push(candidate_seq[i]);
        i += 1;
        if i == candidate_seq.len() {
            i = 0;
        }
    }
    candidate.into_iter().collect()
}

fn matches(candidate: &str, input: &str) -> bool {
    candidate.len() == input.len()
        && candidate.chars()
            .zip(input.chars())
            .all(|(a, b)| a == b || b == '?' || a == '?')
}

fn find_sequence(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();

    for i in 1..=chars.len() {
        let mut sample = vec!['?'; i];
        let mut pass = true;

        for (j, &c) in chars.iter().enumerate() {
            let pos = j % i;

            if c == '?' {
                continue;
            }

            if sample[pos] == '?' {
                sample[pos] = c;
            } else if sample[pos] != c {
                pass = false;
                break;
            }
        }

        if pass {
            return sample.into_iter().collect();
        }
    }

    input.to_string()
}

fn main() {
    let input = fs::read_to_string("./src/input_1.txt").expect("couldn't read input");
    let seq = find_sequence(&input.replace('\n', ""));
    println!("{}", seq.len());
}
