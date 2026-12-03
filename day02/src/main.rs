use aoc::timed;

aoc::main!(part1, part2);

// #[timed]
// fn get_index(a: char) -> u8 {}

//#[timed]
fn get_distance(a: i8, b: i8) -> u64 {
    let dist = (b - a).rem_euclid(6) as u64;
    match dist {
        0 => 6,
        _ => dist,
    }
}

//#[timed]
fn get_next(current: u8, colours: &[u8]) -> Option<u8> {
    let mut fartest_away = (0, 255);
    for c in colours {
        let dist = get_distance(current as i8, *c as i8);
        if dist > fartest_away.0 {
            fartest_away = (dist, *c)
        }
    }

    match fartest_away.1 {
        255 => None,
        _ => Some(fartest_away.1),
    }
}

//#[timed]
fn get_counts(buf: &[u8]) -> Vec<u64> {
    let mut counts = vec![0; 6];
    for c in buf {
        let index = *c as usize;
        counts[index] += 1;
    }

    return counts;
}
#[timed]
fn get_bytes(input: &str) -> Vec<u8> {
    let mut real_programme = "r".to_owned();
    real_programme.push_str(input);

    real_programme
        .chars()
        .map(|f| match f {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Wrong colour"),
        })
        .collect::<Vec<_>>()
}
#[timed]
fn part1(input: &str) -> i64 {
    let chars = get_bytes(input);
    let mut distance = 0u64;
    for i in 1..chars.len() {
        let dist = (chars[i] as i8 - chars[i - 1] as i8).rem_euclid(6) as u64;
        distance += match dist {
            0 => 6,
            _ => dist,
        };
    }
    return distance as i64;
}

#[timed]
fn part2(input: &str) -> i64 {
    let chars = get_bytes(input);
    let mut current = 0;
    let mut prev: u8;

    let mut used = vec![0];
    let counts = get_counts(&chars);
    let mut colours = vec![0u8, 1u8, 2u8, 3u8, 4u8, 5u8]
        .iter()
        .filter(|c| counts[**c as usize] > 0)
        .map(|c| *c)
        .collect::<Vec<_>>();

    let mut dist = 0u64;
    loop {
        let current_count = counts[current as usize] as u64;
        dist += ((current_count - 1) * 6) as u64;
        // println!(
        //     "Current: {}/{}, Dist: {}",
        //     current,
        //     (current_count - 1) * 6,
        //     dist
        // );
        colours.remove(colours.iter().position(|c| *c == current).unwrap());
        prev = current;
        match get_next(current, &colours) {
            None => break,
            Some(i) => current = i,
        }
        used.push(current);
        dist += get_distance(prev as i8, current as i8) as u64;
    }

    return dist as i64;
}
