use std::time::Instant;
use std::collections::HashSet;
use regex::Regex;
use std::sync::LazyLock;
use itertools::Itertools;

#[derive(Debug)]
enum Command {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

static APPEND_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(\d+)\]$").expect("valid append regex"));
static MULTIPLY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[\*(\d+)\]$").expect("valid multiply regex"));
static DIVIDE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[/(\d+)\]$").expect("valid divide regex"));
static REPLACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(\d+)->(\d+)\]$").expect("valid replace regex"));
static OCTAL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[oct\]$").expect("valid octal regex"));
static BACKSPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[bksp\]$").expect("valid backspace regex"));

impl Command {
    fn parse(raw: &str) -> Option<Self> {
        if let Some(captures) = APPEND_RE.captures(raw) {
            return Some(Self::Append(captures[1].parse().ok()?));
        }
        if let Some(captures) = MULTIPLY_RE.captures(raw) {
            return Some(Self::Multiply(captures[1].parse().ok()?));
        }
        if let Some(captures) = DIVIDE_RE.captures(raw) {
            return Some(Self::Divide(captures[1].parse().ok()?));
        }
        if let Some(captures) = REPLACE_RE.captures(raw) {
            return Some(Self::Replace(
                captures[1].parse().ok()?,
                captures[2].parse().ok()?,
            ));
        }
        if OCTAL_RE.is_match(raw) {
            return Some(Self::Octal);
        }
        if BACKSPACE_RE.is_match(raw) {
            return Some(Self::Backspace);
        }
        None
    }
}

fn parse_commands(contents: &str) -> Vec<Command> {
    let mut commands = Vec::new();
    for raw_command in contents.split_whitespace() {
        if let Some(command) = Command::parse(raw_command) {
            commands.push(command);
        }
    }
    return commands;
}

fn append_number(current: u64, value: u64) -> u64 {
    return current * 10 + value;
}

fn multiply_number(current: u64, value: u64) -> u64 {
    return current * value;
}

fn divide_number(current: u64, value: u64) -> u64 {
    return current / value;
}

fn replace_number(current: u64, from: u64, to: u64) -> u64 {
    if current == 0 && from == 0 {
        return to;
    }
    let mut result = 0;
    let mut multiplier = 1;
    let mut temp = current;
    while temp > 0 {
        let digit = temp % 10;
        if digit == from {
            result += to * multiplier;
        } else {
            result += digit * multiplier;
        }
        multiplier *= 10;
        temp /= 10;
    }
    return result;
}

fn to_octal(current: u64) -> u64 {
    let mut result = 0;
    let mut multiplier = 1;
    let mut temp = current;
    while temp > 0 {
        let digit = temp % 8;
        result += digit * multiplier;
        multiplier *= 10;
        temp /= 8;
    }
    return result;
}

fn backspace(current: u64) -> u64 {
    return current / 10;
}

fn part_1(contents: &str) -> u64 {
    let commands = parse_commands(contents);
    let mut can_reach = HashSet::<u64>::new();
    
    (1..=3).for_each(|num_commands| {
        std::iter::repeat(commands.iter())
        .take(num_commands)
        .multi_cartesian_product()
        .for_each(|combo| {
            let mut current = 0;
            for command in &combo {
                current = match command {
                    Command::Append(value) => append_number(current, *value),
                    Command::Multiply(value) => multiply_number(current, *value),
                    Command::Divide(value) => divide_number(current, *value),
                    Command::Replace(from, to) => replace_number(current, *from, *to),
                    Command::Octal => to_octal(current),
                    Command::Backspace => backspace(current),
                };
            }
            can_reach.insert(current);
        });
    });
    
    return can_reach.into_iter().sum();

}

fn part_2(contents: &str) -> u64 {
    let commands = parse_commands(contents);
    let mut can_reach = HashSet::<u64>::new();

    let mut candidates = HashSet::<u64>::new();
    candidates.insert(0);
    while candidates.len() > 0 {
        let mut next_candidates = HashSet::<u64>::new();
        for current in candidates {
            for command in &commands {
                let next = match command {
                    Command::Append(value) => append_number(current, *value),
                    Command::Multiply(value) => multiply_number(current, *value),
                    Command::Divide(value) => divide_number(current, *value),
                    Command::Replace(from, to) => replace_number(current, *from, *to),
                    Command::Octal => to_octal(current),
                    Command::Backspace => backspace(current),
                };
                if next >= 10_000 {
                    continue;
                }
                if !can_reach.contains(&next) {
                    can_reach.insert(next);
                    next_candidates.insert(next);
                }
            }
        }
        candidates = next_candidates;
    }
    return can_reach.into_iter().sum();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example() {
        assert_eq!(part_1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_replace_number() {
        assert_eq!(replace_number(103, 0, 5), 153);
        assert_eq!(replace_number(0, 0, 5), 5);
    }

    #[test]
    fn test_part_2_example() {
        assert_eq!(part_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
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
