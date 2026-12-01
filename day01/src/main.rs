use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader, Read},
    time::Instant,
};

const INPUT: &str = "day01/input.txt";

fn main() {
    let now = Instant::now();
    //let pwd = 0u64;
    let file = File::open(INPUT).unwrap();
    let reader = BufReader::new(file);

    let mut map: HashMap<u16, u16> = HashMap::new();

    for line in reader.lines() {
        let id = line.unwrap().parse::<u16>().unwrap();
        let mut val = *map.entry(id).or_default();
        val += 1;
        let _ = map.insert(id, val);

        //println!("{:?}", map.entry(id));
    }
    let mut vec = map.iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| (*(*b).1).cmp((*a).1));
    let len = vec.len();
    let pwd_1 = (*vec[0].0 as u64) * (*vec[1].0 as u64) * (*vec[2].0 as u64);
    let pwd_2 = (*vec[len - 1].0 as u64) * (*vec[len - 2].0 as u64) * (*vec[len - 3].0 as u64);
    //println!("{vec:?}");

    println!("Password Part 1: {}", pwd_1);
    println!("Password Part 2: {}", pwd_2);
    println!("Time: {:?}", now.elapsed());
}
