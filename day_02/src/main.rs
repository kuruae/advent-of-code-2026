use std::fs;

const INPUT_PATH: &str = "input.txt";
const NUM_COLORS: u8 = 6;

fn parse_colors(input: &str) -> Result<Vec<u8>, char> {
    input
        .trim()
        .bytes()
        .map(|b| match b {
            b'r' => Ok(0),
            b'o' => Ok(1),
            b'y' => Ok(2),
            b'g' => Ok(3),
            b'b' => Ok(4),
            b'v' => Ok(5),
            invalid => Err(invalid as char),
        })
        .collect()
}

#[inline]
fn step_distance(from: u8, to: u8) -> usize {
    (((to + NUM_COLORS - 1 - from) % NUM_COLORS) + 1) as usize
}

fn compute_distance(sequence: &[u8]) -> usize {
    let (total_dist, _) = sequence.iter().fold((0, 0), |(dist, current), &next| {
        (dist + step_distance(current, next), next)
    });
    total_dist
}

// greedy algo O(n^2) c'est nul
fn get_longest_sequence(mut remaining: Vec<u8>) -> Vec<u8> {
    let mut longest_seq = Vec::with_capacity(remaining.len());
    let mut current = 0;

    while !remaining.is_empty() {
        let mut best_idx = 0;
        let mut max_dist = 0;

        for (idx, &color) in remaining.iter().enumerate() {
            let dist = step_distance(current, color);
            if dist > max_dist {
                max_dist = dist;
                best_idx = idx;
            }
        }
        current = remaining.remove(best_idx);
        longest_seq.push(current);
    }
    longest_seq
}

fn main() {
    let input = fs::read_to_string(INPUT_PATH).expect("Failed to read input file");
    let sequence = parse_colors(&input).expect("Invalid color as character");
    let longest_seq = get_longest_sequence(sequence);

    println!("{}", compute_distance(&longest_seq));
}

// R
// o y g r r v
// r r v g y o
