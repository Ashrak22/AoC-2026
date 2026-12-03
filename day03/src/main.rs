use aoc::timed;
use point::Point;

mod point;

aoc::main!(part1, part2);

const TREE: char = '#';

// Top Left: self.x + self.y*map_width
// Top Right self.x + self.len_x + (self.y + self.len_y)*map_width
// Lower Left: self.x + (self.y+self.len) * map_width
// Lower Right: self.x + self.len + (self.y+self.len) * map_width
struct SquareCandidate {
    point1: Point,
    point2: Point,
    len_x: isize,
    len_y: isize,
}

impl SquareCandidate {
    fn validate_sqare(&self, map: &[char], map_width: isize) -> bool {
        //let point1_coords = self.point1.coords();
        let point2_coords = self.point2.coords();

        let point3 = match Point::new(
            point2_coords.0 - self.len_y,
            point2_coords.1 + self.len_x,
            map_width,
        ) {
            Some(x) => x,
            None => return false,
        };

        let point4 = match Point::new(
            point2_coords.0 - self.len_y - self.len_x,
            point2_coords.1 + self.len_x - self.len_y,
            map_width,
        ) {
            Some(x) => x,
            None => return false,
        };
        return point3.index() < (((map_width + 1) * map_width) - 1) as usize
            && map[point3.index()] == TREE
            && point4.index() < (((map_width + 1) * map_width) - 1) as usize
            && map[point4.index()] == TREE;
    }
}

#[timed]
fn part1(input: &str) -> i64 {
    let map_width = (input.len() as f64).sqrt().floor() as isize;
    let input = input.chars().collect::<Vec<_>>();
    let mut candidates = vec![];
    //    println!("Map size with '\\n' is: {}x{map_width}", map_width + 1);
    for y in 0..map_width - 1 {
        for x in 0..map_width - 1 {
            let point_1 = Point::new(x, y, map_width).unwrap();
            if input[point_1.index()] != TREE {
                continue;
            }
            for len_x in 1..map_width - x {
                //                println!("I'm in {x},{y},{len_x}");
                let point = Point::new(x + len_x, y, map_width).unwrap();
                if input[point.index()] == TREE {
                    candidates.push(SquareCandidate {
                        point1: point_1.clone(),
                        point2: point.clone(),
                        len_x,
                        len_y: 0,
                    });
                }
            }
        }
    }
    return candidates
        .iter()
        .filter(|x| x.validate_sqare(&input, map_width))
        .count() as i64;
}

#[timed]
fn part2(input: &str) -> i64 {
    let map_width = (input.len() as f64).sqrt().floor() as isize;
    let input = input.chars().collect::<Vec<_>>();
    let mut candidates = vec![];

    for y in 0..map_width - 1 {
        for x in 0..map_width - 1 {
            let point_1 = Point::new(x, y, map_width).unwrap();
            if input[point_1.index()] != TREE {
                continue;
            }
            for len_x in 1..map_width - x {
                for len_y in 0..map_width - y {
                    let point = Point::new(x + len_x, y + len_y, map_width).unwrap();
                    if point.index() >= (((map_width + 1) * map_width) - 1) as usize {
                        continue;
                    }
                    if input[point.index()] == TREE {
                        candidates.push(SquareCandidate {
                            point1: point_1.clone(),
                            point2: point.clone(),
                            len_x,
                            len_y,
                        });
                    }
                }
            }
        }
    }
    return candidates
        .iter()
        .filter(|x| x.validate_sqare(&input, map_width))
        .count() as i64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part1(input), 1);
    }
    #[test]
    fn part1_2() {
        let input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(part1(input), 1);
    }
    #[test]
    fn part1_3() {
        let input = "#.....
.....
.##..
.##..
.....";
        assert_eq!(part1(input), 1);
    }
    #[test]
    fn part1_4() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part1(input), 1);
    }
    #[test]
    fn part1_5() {
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(part1(input), 2);
    }
    #[test]
    fn part1_6() {
        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(part1(input), 2);
    }
    #[test]
    fn part1_7() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(part1(input), 2);
    }
    #[test]
    fn part1_8() {
        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(part1(input), 2);
    }
    #[test]
    fn part1_9() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(input), 5);
    }
    #[test]
    fn part1_10() {
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn part2_1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn part2_2() {
        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn part2_3() {
        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn part2_4() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn part2_5() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(part2(input), 6);
    }

    #[test]
    fn part2_6() {
        let input = ".#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(part2(input), 6);
    }

    #[test]
    fn part2_7() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(input), 5);
    }

    #[test]
    fn part2_8() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(input), 196);
    }
}
