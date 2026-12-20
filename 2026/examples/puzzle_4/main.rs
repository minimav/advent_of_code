use std::time::Instant;
use std::collections::HashMap;

fn min_num_instructions(barcode: &str) -> usize {
    let counts = barcode.chars().fold(HashMap::new(), |mut acc, c| {
        *acc.entry(c).or_insert(0) += 1;
        acc
    });
    // Cover some trivial cases:
    // * all one known character or all ?, e.g. "rrrrrr" or "???????"
    // * two characters, one of which is ?, e.g. "??b?????" or "??b?????b"
    if counts.len() == 1 {
        return 1;
    } else if counts.len() == 2 && counts.contains_key(&'?') {
        return 1;
    }
    
    let mut min_instructions = 2;
    while min_instructions <= barcode.len() {
        let mut valid = true;
        for i in 0..min_instructions {
            let c = barcode.chars().nth(i).unwrap();
            let mut steps = (i..barcode.len()).step_by(min_instructions).map(|j| barcode.chars().nth(j).unwrap());
            
            if c == '?' {
                // Count non-? characters on the steps
                let step_counts = steps.filter(|&j| j != '?').fold(HashMap::new(), |mut acc, j| {
                    *acc.entry(j).or_insert(0) += 1;
                    acc
                });
                // If there are more than one non-? characters, then this is not
                // valid
                if step_counts.len() >= 2 {
                    valid = false;
                    break;
                }
            } else {
                // If this were to be valid, all steps must be the same
                // character or ?
                if steps.any(|step| step != c && step != '?') {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            return min_instructions;
        }
        min_instructions += 1;
    }
    return min_instructions;
}

fn part_1(contents: &str) -> usize {
    let mut answer = 0;
    for line in contents.lines() {
        answer += min_num_instructions(line);
    }
    return answer;
}

fn part_2(contents: &str) -> usize {
    return part_1(&contents.replace("\n", ""));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        assert_eq!(part_1("rgbrgbrgbr"), 3);
    }

    #[test]
    fn test_part_1_example_2() {
        assert_eq!(part_1("?rv"), 2);
    }

    #[test]
    fn test_part_1_example_3() {
        assert_eq!(part_1("o??v???y"), 5);
    }

    #[test]
    fn test_part_1_example_4() {
        assert_eq!(part_1("??bg?v??"), 4);
    }

    #[test]
    fn test_part_1_example_5() {
        assert_eq!(part_1("??b?????"), 1);
    }

    #[test]
    fn test_part_1_example_6() {
        assert_eq!(part_1("???"), 1);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part_2("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"), 16);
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
