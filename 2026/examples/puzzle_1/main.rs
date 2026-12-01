use std::time::Instant;
use std::collections::HashMap;
use itertools::Itertools;

fn part_1(contents: &str) -> u32 {
    let mut lines = contents.lines();
    let mut counts: HashMap<u32, u32> = HashMap::new();
    while let Some(line) = lines.next() {
        let value = line.parse::<u32>().unwrap();
        *counts.entry(value).or_insert(0) += 1;
    }
    return counts.into_iter()
      .sorted_unstable_by(|a, b| Ord::cmp(&b.1, &a.1))
      .map(|(k, _)| k)
      .take(3)
      .reduce(|acc, v| acc * v)
      .unwrap_or(1);
}

fn part_2(contents: &str) -> u32 { 
  let mut lines = contents.lines();
    let mut counts: HashMap<u32, u32> = HashMap::new();
    while let Some(line) = lines.next() {
        let value = line.parse::<u32>().unwrap();
        *counts.entry(value).or_insert(0) += 1;
    }
    return counts.into_iter()
      .sorted_unstable_by(|a, b| Ord::cmp(&a.1, &b.1))
      .map(|(k, _)| k)
      .take(3)
      .reduce(|acc, v| acc * v)
      .unwrap_or(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1(include_str!("./example.txt")), 186276);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2(include_str!("./example.txt")), 193050);
    }
}

fn main() {
    let start = Instant::now();
    let contents = include_str!("./input.txt");
    let part_1_answer = part_1(contents);
    println!("Answer for part 1 is: {}", part_1_answer);
    let part_2_answer = part_2(contents);
    println!("Answer for part 2 is: {}", part_2_answer);
    let duration = start.elapsed();
    println!("Took {:?} to solve this puzzle", duration);
}
