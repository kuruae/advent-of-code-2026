use std::error::Error;

const INPUT: &str = include_str!("input.txt");

fn main() -> Result<(), Box<dyn Error>> {
    let sequence = day_02::parse(INPUT).map_err(|c| format!("invalid color: {c}"))?;

    println!("part 1: {}", day_02::part1(&sequence));
    println!("part 2: {}", day_02::part2(&sequence));
    Ok(())
}
