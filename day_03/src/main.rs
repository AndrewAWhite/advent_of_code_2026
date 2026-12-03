use std::fs;
use std::collections::HashSet;

fn parse_forest(input: &str) -> Vec<Vec<bool>> {
    let mut forest: Vec<Vec<bool>> = Vec::new();
    for line in input.lines() {
        forest.push(line.chars().map(|c| c=='#').collect());
    }
    forest
}

fn find_squares(forest: Vec<Vec<bool>>) -> usize {
    let mut corners: HashSet<(usize, usize, usize)> = HashSet::new();
    let mut square_count = 0;
    for i in 0..forest.len() {
        let row = &forest[i];
        let trees: Vec<usize> = row.iter().enumerate().filter(|(_, t)| **t).map(|(i, _)| i).collect();
        if trees.len() < 2 {continue;}
        for j in 0..(trees.len()-1) {
            for k in (j+1)..trees.len(){
                let tree1 = trees[k];
                let tree2 = trees[j];
                let height = tree1 - tree2;
                corners.insert((i+height, tree1, tree2));
                if corners.contains(&(i, tree1, tree2)) {
                    square_count += 1;
                }
            }
         }
    }
    square_count
}

fn find_rotated_squares(forest: Vec<Vec<bool>>) -> usize {
    let mut potential_corners: HashSet<(usize, usize, usize, usize)> = HashSet::new();
    let mut actual_corners: HashSet<(usize, usize, usize, usize)> = HashSet::new();
    let trees: Vec<Vec<usize>> = forest.iter().map(|r| r.iter().enumerate().filter(|(_, t)| **t).map(|(i, _)| i).collect()).collect();
    let treelen = trees.len();
    for i in 0..treelen {
        let row = &trees[i];
        for t1 in row {
            for j in i+1..trees.len() {
                let other_corners: Vec<&usize> = trees[j].iter().filter(|t2| t2>=&t1).collect();
                for t2 in other_corners {
                    actual_corners.insert((i, *t1, j, *t2));
                    let down = j-i;
                    let right = t2 - t1;
                    if down > *t2 || down > *t1 ||  j+right >= treelen || i+right >= treelen {
                        continue
                    }
                    potential_corners.insert((i+right, *t1-down, j+right, t2-down));
                }
            }
        }
    }
    let intersect: HashSet<_> = actual_corners.intersection(&potential_corners).collect();
    intersect.len()
}

fn main() {
    let input = fs::read_to_string("./src/input_1.txt").expect("Couldn't read");
    let forest = parse_forest(&input);
    let square_count = find_squares(forest.clone());
    let rotated_square_count = find_rotated_squares(forest.clone());
    println!("q1 {}", square_count);
    println!("q2 {}", rotated_square_count)
}
