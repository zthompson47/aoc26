use std::collections::HashMap;

fn main() {
    let input = include_str!("input.txt").trim();

    let part1 = total_distance(input);
    println!("Part 1: {part1}");

    let letter_count = input
        .chars()
        .fold(HashMap::<char, usize>::new(), |mut acc, c| {
            acc.entry(c).and_modify(|x| *x += 1).or_insert(1);
            acc
        });
    let mut prev = 'r';
    let mut part2 = 0;
    for cur in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(count) = letter_count.get(&cur) {
            part2 += distance(prev, cur);
            part2 += (count - 1) * 6;
            prev = cur;
        }
    }
    println!("Part 2: {part2}");
}

fn distance(from: char, to: char) -> usize {
    const WAYPOINTS: &str = "roygbvroygbv";
    let start = WAYPOINTS.find(from).unwrap();
    let end = start + 1 + WAYPOINTS[start + 1..].find(to).unwrap();
    end - start
}

fn total_distance(route: &str) -> usize {
    route
        .chars()
        .fold(('r', 0), |(prev, d), cur| (cur, d + distance(prev, cur)))
        .1
}
