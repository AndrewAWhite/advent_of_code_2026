use std::fs;
use std::io;

type Forest = Vec<Vec<bool>>;
type Point = (usize, usize);

fn parse_forest(input: &str) -> Forest {
    input.lines()
        .map(|line| line.bytes().map(|b| b == b'#').collect())
        .collect()
}

fn tree_positions(forest: &Forest) -> Vec<Point> {
    let mut trees = Vec::new();

    for (y, row) in forest.iter().enumerate() {
        for (x, &tree) in row.iter().enumerate() {
            if tree {
                trees.push((x, y));
            }
        }
    }

    trees
}

fn has_tree(forest: &Forest, x: usize, y: usize) -> bool {
    forest.get(y)
        .and_then(|row| row.get(x))
        .copied()
        .unwrap_or(false)
}

fn count_squares(forest: &Forest) -> (usize, usize) {
    let trees = tree_positions(forest);
    let mut aligned = 0;
    let mut total = 0;

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in &trees[i + 1..] {
            if y2 <= y1 || x2 < x1 {
                continue;
            }

            let dx = x2 - x1;
            let dy = y2 - y1;

            if dy > x1 {
                continue;
            }

            if has_tree(forest, x1 - dy, y1 + dx)
                && has_tree(forest, x2 - dy, y2 + dx)
            {
                total += 1;

                if dx == 0 {
                    aligned += 1;
                }
            }
        }
    }

    (aligned, total)
}

fn main() -> io::Result<()> {
    let input = fs::read_to_string("./src/input_1.txt")?;
    let forest = parse_forest(&input);

    let (q1, q2) = count_squares(&forest);

    println!("q1 {q1}");
    println!("q2 {q2}");

    Ok(())
}