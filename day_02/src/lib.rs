pub const NUM_COLORS: u8 = 6;

pub fn parse(input: &str) -> Result<Vec<u8>, char> {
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

pub fn compute_distance(sequence: &[u8]) -> usize {
    let (total_dist, _) = sequence.iter().fold((0, 0), |(dist, current), &next| {
        (dist + step_distance(current, next), next)
    });
    total_dist
}

// greedy algo O(n^2) c'est nul
fn longest_sequence(mut remaining: Vec<u8>) -> Vec<u8> {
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

pub fn part1(sequence: &[u8]) -> usize {
    compute_distance(sequence)
}

pub fn part2(sequence: &[u8]) -> usize {
    let reordered = longest_sequence(sequence.to_vec());
    compute_distance(&reordered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_part1() {
        let seq = parse(include_str!("test.txt")).unwrap();
        assert_eq!(part1(&seq), 17);
    }

    #[test]
    fn sample_part2() {
        let seq = parse(include_str!("test.txt")).unwrap();
        assert_eq!(part2(&seq), 31);
    }
}
