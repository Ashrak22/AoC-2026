use aoc::timed;

aoc::main!(part1, part2);

#[timed]
fn get_counts(input: &str) -> Vec<u32> {
    let mut counts = vec![0u32; 1024];
    let parts = input.split('\n');

    for part in parts {
        let index = part.parse::<usize>().expect("Part must be a Number");
        counts[index] += 1;
    }

    return counts;
}

#[timed]
fn part1(input: &str) -> i64 {
    let counts = get_counts(input);
    let mut sorted = counts.iter().enumerate().collect::<Vec<_>>();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let res = sorted[0].0 * sorted[1].0 * sorted[2].0;

    return res as i64;
}

#[timed]
fn part2(input: &str) -> i64 {
    let counts = get_counts(input);
    let mut sorted = counts
        .iter()
        .enumerate()
        .filter(|x| *x.1 > 0u32)
        .collect::<Vec<_>>();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let len = sorted.len();
    let res = sorted[len - 1].0 * sorted[len - 2].0 * sorted[len - 3].0;

    return res as i64;
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
