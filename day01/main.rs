use std::{cmp::Reverse, collections::HashMap};

fn main() {
    let mut id_ranking = include_str!("input.txt")
        .lines()
        .fold(HashMap::new(), |mut acc, x| {
            acc.entry(x.parse::<i32>().unwrap())
                .and_modify(|x| *x += 1)
                .or_insert(1);
            acc
        })
        .into_iter()
        .collect::<Vec<_>>();
    id_ranking.sort_by_key(|a| Reverse(a.1));

    let part1: i32 = id_ranking.iter().map(|x| x.0).take(3).product();
    println!("Part 1: {part1}");

    let part2: i32 = id_ranking.iter().rev().map(|x| x.0).take(3).product();
    println!("Part 2: {part2}");
}
