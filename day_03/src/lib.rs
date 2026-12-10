fn is_tree(slot: u8, tree_symbol: u8) -> bool {
    slot == tree_symbol
}

pub fn get_squares(forest: &[&[u8]], tree_symbol: u8) -> usize {
    let height = forest.len();
    let width = forest[0].len();
    let mut count: usize = 0;

    for r in 0..height {
        for c in 0..width {
            if !is_tree(forest[r][c], tree_symbol) {
                continue;
            }

            let max_size = (height - r).min(width - c);
            for size in 1..max_size {
                let top_r = forest[r][c + size];
                let bottom_l = forest[r + size][c];
                let bottom_r = forest[r + size][c + size];

                if is_tree(top_r, tree_symbol)
                    && is_tree(bottom_l, tree_symbol)
                    && is_tree(bottom_r, tree_symbol)
                {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn parse(input: &str) -> Vec<&[u8]> {
    input.lines().map(|line| line.as_bytes()).collect()
}
