use std::time::Instant;
use std::collections::HashMap;

fn part_1(contents: &str) -> usize {
    let lines = contents.lines();
    let num_rows = lines.count();
    let num_cols = contents.lines().next().unwrap().len();
    let mut store = vec![0; num_cols * num_rows];
    for (i, line) in contents.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                store[i * num_cols + j] = 1;
            }
        }
    }

    let mut answer = 0;
    for (i, flag) in store.iter().enumerate() {
        if *flag == 0 {
            continue;
        }
        let row = i / num_cols;
        let col = i % num_cols;
        let max_size = std::cmp::min(num_rows - row, num_cols - col);
        for size in 1..max_size {
            let checks = [(row, col + size), (row + size, col), (row + size, col + size)];
            if checks.iter().all(|(r, c)| store[*r * num_cols + *c] == 1) {
                answer += 1;
            }
        }
    }    
    return answer;
}

fn part_2(contents: &str) -> usize { 
    let lines = contents.lines();
    let num_rows = lines.count();
    let num_cols = contents.lines().next().unwrap().len();
    let mut store = vec![0; num_cols * num_rows];
    for (i, line) in contents.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                store[i * num_cols + j] = 1;
            }
        }
    }

    let mut answer = 0;
    for (i, flag) in store.iter().enumerate() {
        if *flag == 0 {
            continue;
        }
        let row = i / num_cols;
        let col = i % num_cols;
        // Can only consider the positive case for both offsets, otherwise the
        // square would get counted by another top(-left) corner
        for row_size in 1..(num_rows - row) {
            for col_size in 0..(num_cols - col) {
                // As we're considering top(-left) corners only, we only need to
                // check going left off the grid here, not off the top. Right
                // and bottom are handled by the check later.
                if col < row_size {
                    continue;
                }
                let checks = [
                    (row + row_size, col + col_size),
                    (row + row_size + col_size, col + col_size - row_size),
                    (row + col_size, col - row_size)
                ];
                if checks.iter().all(
                    |(r, c)| *r < num_rows && *c < num_cols && store[*r * num_cols + *c] == 1
                ) {
                    answer += 1;
                }
            }
        }
    }    
    return answer;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_example_1() {
        assert_eq!(part_1("#...#
.....
.....
.....
#...#"), 1);
    }

    #[test]
    fn test_part_1_example_2() {
        assert_eq!(part_1(".#..#
.....
.....
.#..#
....."), 1);
    }

    #[test]
    fn test_part_1_example_3() {
        assert_eq!(part_1(".....
.....
.##..
.##..
....."), 1);
    }

    #[test]
    fn test_part_1_example_4() {
        assert_eq!(part_1("#.###
.##.#
##.##
.#.#.
.##.#"), 1);
    }
    
    #[test]
    fn test_part_1_example_5() {
        assert_eq!(part_1("#.#.#
.....
#.#.#
.....
#.#.#"), 5);
    }

    #[test]
    fn test_part_1_example_6() {
        assert_eq!(part_1("#####
#####
#####
#####
#####"), 30);
    }

    #[test]
    fn test_part_2_example_1() {
        assert_eq!(part_2(".#...
....#
.....
#....
...#."), 1);
    }

    #[test]
    fn test_part_2_example_2() {
        assert_eq!(part_2("..#..
.....
#...#
.....
..#.."), 1);
    }

    #[test]
    fn test_part_2_example_3() {
        assert_eq!(part_2("....#..
.......
#......
.......
......#
.......
..#...."), 1);
    }

    #[test]
    fn test_part_2_example_4() {
        assert_eq!(part_2("..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."), 6);
    }

    #[test]
    fn test_part_2_example_5() {
        assert_eq!(part_2("#.###
.##.#
##.##
.#.#.
.##.#"), 5);
    }

    /*#[test]
    fn test_part_2_example_6() {
        assert_eq!(part_2("#######
#######
#######
#######
#######
#######
#######"), 196);
    }
*/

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
