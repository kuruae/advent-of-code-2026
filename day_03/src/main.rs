const INPUT: &str = include_str!("input.txt");

fn main() {
    let forest = day_03::parse(INPUT);
    println!("Number of squares: {}", day_03::get_squares(&forest, b'#'));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_30() {
        let input = "#####\n#####\n#####\n#####\n#####\n";
        let forest = day_03::parse(input);
        assert_eq!(day_03::get_squares(&forest, b'#'), 30);
    }
}
