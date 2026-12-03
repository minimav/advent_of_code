use std::time::Instant;
use std::collections::HashMap;

fn part_1(contents: &str) -> usize {
    let letters: Vec<char> = "roygbv".chars().collect::<Vec<char>>();
    let letter_to_index: HashMap<char, usize> = letters.iter().enumerate().map(|(i, c)| (*c, i)).collect::<HashMap<char, usize>>();

    let mut lines = contents.lines();
    let mut distance = 0;
    let mut index = 0;
    for char in lines.next().unwrap().chars() {
        let next_index = letter_to_index.get(&char).unwrap();
        if index < *next_index {
            distance += next_index - index;
        } else {
            distance += letters.len() - index + next_index;
        }
        index = *next_index;
    }
    return distance;
}

fn part_2(contents: &str) -> usize { 
    let letters: Vec<char> = "roygbv".chars().collect::<Vec<char>>();
    let letter_to_index: HashMap<char, usize> = letters.iter().enumerate().map(|(i, c)| (*c, i)).collect::<HashMap<char, usize>>();

    let mut choices: HashMap<char, usize> = HashMap::new();
    for char in contents.lines().next().unwrap().chars() {
        *choices.entry(char).or_insert(0) += 1;
    }
    let mut distance = 0;
    let mut index = 0;
    while !choices.is_empty() {
        let mut max_distance = 0;
        let mut next_index: usize = 0;
        for (char, count) in choices.iter_mut() {
            let possible_next_index = letter_to_index.get(char).unwrap();
            let mut possible_distance = 0;
            if index < *possible_next_index {
                possible_distance = possible_next_index - index;
            } else {
                possible_distance = letters.len() - index + possible_next_index;
            }
            if possible_distance > max_distance {
                max_distance = possible_distance;
                next_index = *possible_next_index;
            }
        }
            
        index = next_index;
        let char = letters[next_index];
        *choices.get_mut(&char).unwrap() -= 1;
        if choices[&char] == 0 {
            choices.remove(&char);
        }
        distance += max_distance;
    }
    return distance;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        assert_eq!(part_1("roygbv"), 11);
    }

    #[test]
    fn test_part_1_example_2() {
        assert_eq!(part_1("vbgyor"), 30);
    }

    #[test]
    fn test_part_1_example_3() {
        assert_eq!(part_1("vvvvvv"), 35);
    }

    #[test]
    fn test_part_2_example_1() {
        assert_eq!(part_2("vrvbvg"), 33);
    }

    #[test]
    fn test_part_2_example_2() {
        assert_eq!(part_2("groovyyoyo"), 55);
    }

    #[test]
    fn test_part_2_example_3() {
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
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
