use std::{fs::File, io::Read, time::Instant};

const INPUT: &str = "day02/input.txt";

fn get_index(a: char) -> i64 {
    match a {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Wrong colour"),
    }
}

fn get_distance(a: char, b: char) -> u64 {
    let index_a = get_index(a);
    let index_b = get_index(b);
    let dist = (index_b - index_a).rem_euclid(6) as u64;
    match dist {
        0 => 6,
        _ => dist,
    }
}

#[allow(dead_code)]
fn print_buf(buf: &[u8], size: usize) {
    for i in 0..size {
        print!("{}", buf[i] as char);
    }
    println!("");
}

fn get_next(current: char, colours: &[char]) -> Option<char> {
    let mut fartest_away = (0, 'a');
    for c in colours {
        let dist = get_distance(current, *c);
        if dist > fartest_away.0 {
            fartest_away = (dist, *c)
        }
    }

    match fartest_away.1 {
        'a' => None,
        _ => Some(fartest_away.1),
    }
}

fn get_counts(buf: &[u8]) -> Vec<u64> {
    let mut counts = vec![0; 6];
    for c in buf {
        let index = get_index(*c as char) as usize;
        counts[index] += 1;
    }

    return counts;
}

fn main() {
    let now = Instant::now();
    //let pwd = 0u64;
    let mut file = File::open(INPUT).expect("File not found");
    let mut contents = vec![0 as u8; 1024];
    contents[0] = 'r' as u8;
    let size = file.read(&mut contents[1..]).unwrap() + 1;
    let io = now.elapsed();
    let now_compute = Instant::now();
    //print_buf(&contents, size);
    let mut distance = 0u64;
    for i in 1..size {
        let dis = get_distance(contents[i - 1] as char, contents[i] as char);
        // println!(
        //     "{} -> {} : {}",
        //     contents[i - 1] as char,
        //     contents[i] as char,
        //     dis
        // );
        distance += dis;
    }
    let now_compute = now_compute.elapsed();
    let part_1 = now.elapsed();
    // PART 2
    let now_part_2 = Instant::now();
    let mut current = 'r';
    let mut prev: char;

    let mut used = vec!['r'];
    let counts = get_counts(&contents[..size]);
    let mut colours = vec!['r', 'o', 'y', 'g', 'b', 'v']
        .iter()
        .filter(|c| counts[get_index(**c) as usize] > 0)
        .map(|c| *c)
        .collect::<Vec<_>>();
    //println!("{counts:?}");
    let mut dist = 0u64;
    loop {
        let current_count = counts[get_index(current) as usize] as u64;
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
        dist += get_distance(prev, current)
    }
    let part_2 = now_part_2.elapsed();
    //println!("{vec:?}");
    println!(
        "Time Part 1 -> Total: {:?}, IO: {:?}, Compute: {:?}",
        part_1, io, now_compute,
    );
    println!(
        "Time Part 2 -> Total: {:?}, IO: {:?}, Compute: {:?}",
        io + part_2,
        io,
        part_2
    );
    println!("Password Part 1: {}", distance);
    println!("Password Part 2: {}", dist);
    //    println!("Password Part 2: {}", pwd_2);
}
