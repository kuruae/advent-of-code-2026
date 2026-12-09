use std::error::Error;

const INPUT: &str = include_str!("input.txt");

fn main() -> Result<(), Box<dyn Error>> {
    let values = day_01::parse(INPUT);

    let part1 = day_01::part1(&values)?;
    let part2 = day_01::part2(&values)?;

    println!("part 1: {part1}");
    println!("part 2: {part2}");
    Ok(())
}
