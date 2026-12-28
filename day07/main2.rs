use std::collections::{HashMap, HashSet};

type Symbol = &'static str;
type LocationMap = HashMap<Symbol, Vec<Operation>>;
type OperationMap = HashMap<Operation, Vec<Symbol>>;
type Coordinate = (isize, isize);

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
enum Operation {
    Translate(Coordinate, Symbol),
    Between(Symbol, Symbol),
    Location(Coordinate),
    Extend(Symbol, Symbol),
}

/*
impl Operation {
    fn between((l, r): (Symbol, Symbol)) -> Operation {
        let mut pair: [Symbol; 2] = [l, r];
        pair.sort();
        Operation::Between(pair[0], pair[1])
    }
}
*/

fn main() {
    let input = include_str!("input.txt");
    let map = generate_map(input);
    //println!("{:?}", map.1);

    //let part1 = locate("SHOVEL", &map, Vec::new()).unwrap();
    //println!("Part 1: {},{}", part1.0, part1.1);

    let mut solved = HashMap::new();
    let to_solve = "X";
    if let Some(part2) = locate(to_solve, &map, Vec::new(), &mut solved) {
        println!("Part 2: {},{}", part2.0, part2.1);
    } else {
        println!("::::::_________POOP_______:::::::");
    }
    println!("SOLVED: {}", solved.len());

    /*
    //println!("{map:?} {} {}", map.0.len(), map.1.len());
    let loc = map
        .0
        .iter()
        .flat_map(|x| {
            let mut v = Vec::new();
            for o in x.1 {
                v.push((x.0, o));
            }
            v
        })
        .collect::<Vec<_>>();
    for l in &loc {
        if let Operation::Location(c) = l.1 {
            println!("{} {c:?}", l.0);
        }
    }

    for a in &loc {
        if let (a_l, Operation::Between(a_m, a_r)) = a {
            for b in &loc {
                if let (b_l, Operation::Between(b_m, b_r)) = b {
                    if (a_m == *b_l && a_r == b_m) || (a_m == b_r && a_r == b_m) {
                        println!("AAAAAAAAAAAAAAAAAAAAAAAAAAAAA!!!!!!!!!!!!");
                    }
                    for c in &loc {
                        println!("{a:?} {b:?} {c:?}");
                        if let (c_l, Operation::Between(c_m, c_r)) = c {
                            if a_m == *b_l && a_r == b_m && b_l == c_l && b_m == c_r {
                                println!(
                                    "BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    */
}

fn locate(
    location: Symbol,
    map: &(LocationMap, OperationMap),
    mut cache: Vec<Symbol>,
    solved: &mut HashMap<Symbol, Coordinate>,
) -> Option<Coordinate> {
    if cache.contains(&location) {
        //println!("[got cache] {location}");
        return None;
    }
    cache.push(location);

    if let Some(coord) = solved.get(location) {
        return Some(*coord);
    }

    let mut space = String::new();
    let mut space_fill = String::new();
    for _ in 1..cache.len() {
        space.push('_');
        space_fill.push(' ');
    }

    //println!("{space}locate({location})");

    if let Some(operations) = &map.0.get(location) {
        //println!("{space_fill}{operations:?}");
        for operation in *operations {
            //println!("{space}operation: {operation:?}");
            let result = match operation {
                Operation::Translate(coord, sym) => locate(sym, map, cache.clone(), solved)
                    .map(|loc| (loc.0 + coord.0, loc.1 + coord.1)),
                Operation::Between(left, right) => {
                    if let Some(left) = locate(left, map, cache.clone(), solved)
                        && let Some(right) = locate(right, map, cache.clone(), solved)
                    {
                        Some(((left.0 + right.0) / 2, (left.1 + right.1) / 2))
                    } else {
                        None
                    }
                }
                Operation::Extend(end, middle) => {
                    if let Some(end) = locate(end, map, cache.clone(), solved)
                        && let Some(middle) = locate(middle, map, cache.clone(), solved)
                    {
                        Some((2 * middle.0 - end.0, 2 * middle.1 - end.1))
                    } else {
                        None
                    }
                }
                Operation::Location(coord) => Some(*coord),
            };

            if let Some(coord) = result {
                /*println!(
                    "{space}!!!!! GOT COORD {coord:?} {location} {:?}",
                    map.0.get(location)
                );*/
                solved.insert(location, coord);
                return Some(coord);
            }

            for location in &map.1[operation] {
                //println!("{space}location {location:?}");
                if let Some(coord) = locate(location, map, cache.clone(), solved) {
                    //println!("{space}__ GOT CHECK location REVERSE {location:?}");
                    solved.insert(location, coord);
                    return Some(coord);
                }
            }
        }
        //println!("{space}--{location}------GOT NONE of {operations:?}");
    }
    //println!("{space}--------COULNDT RESOLVE {location}");

    None
}

fn generate_map(input: &'static str) -> (LocationMap, OperationMap) {
    let mut locations: LocationMap = HashMap::new();
    let mut operations: OperationMap = HashMap::new();
    let mut rules: HashSet<(Symbol, Operation)> = HashSet::new();
    for line in input.lines() {
        let (loc, op) = line.split_once(" is ").unwrap();
        let ops = if let Some((tr, from)) = op.split_once(" from ") {
            let (tr_x, tr_y) = tr.split_once(',').unwrap();
            let (tr_x, tr_y) = (tr_x.parse().unwrap(), tr_y.parse().unwrap());
            vec![
                (loc, Operation::Translate((tr_x, tr_y), from)),
                (from, Operation::Translate((-tr_x, -tr_y), loc)),
            ]
        } else if let Some(op) = op.strip_prefix("between ") {
            let (l, r) = op.split_once(" and ").unwrap().into();
            vec![
                (loc, Operation::Between(l, r)),
                (loc, Operation::Between(r, l)),
                (l, Operation::Extend(r, loc)),
                (r, Operation::Extend(l, loc)),
            ]
        } else if let Some(op) = op.strip_prefix("at ") {
            let (x, y) = op.split_once(',').unwrap();
            let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
            vec![(loc, Operation::Location((x, y)))]
        } else {
            unreachable!(">>{loc}<< >>{op}<<")
        };
        for rule in ops {
            rules.insert(rule);
        }
    }

    let mut l = rules.len();
    println!("ORIG rules: {l}");

    // Create translation rules from known locations.
    // TODO

    // Find all translations in chained translations.
    let mut new_trans: HashSet<(Symbol, Operation)> = rules
        .iter()
        .filter(|x| matches!(x.1, Operation::Translate(_, _)))
        .copied()
        .collect();
    let mut prev_len = 0usize;
    let mut cur_len = new_trans.len();
    loop {
        if cur_len == prev_len {
            break;
        }
        let new_trans_vec: Vec<(Symbol, Operation)> = new_trans.iter().copied().collect();
        #[allow(clippy::needless_range_loop)]
        for i in 0..new_trans_vec.len() - 1 {
            let (l_to, Operation::Translate((l_dx, l_dy), l_from)) = new_trans_vec[i] else {
                panic!()
            };
            for j in i..new_trans_vec.len() {
                let (r_to, Operation::Translate((r_dx, r_dy), r_from)) = new_trans_vec[j] else {
                    panic!()
                };
                if l_from == r_to && l_to != r_from {
                    /*println!(
                        "new_trans: {l_to}, {}, {}, {r_from}",
                        l_dx + r_dx,
                        l_dy + r_dy
                    );*/
                    new_trans.insert((
                        l_to,
                        Operation::Translate((l_dx + r_dx, l_dy + r_dy), r_from),
                    ));
                } else if r_from == l_to && r_to != l_from {
                    /*println!(
                        "new_trans: {r_to}, {}, {}, {l_from}",
                        l_dx + r_dx,
                        l_dy + r_dy
                    );*/
                    new_trans.insert((
                        r_to,
                        Operation::Translate((r_dx + l_dx, r_dy + l_dy), l_from),
                    ));
                }
            }
        }
        prev_len = cur_len;
        cur_len = new_trans.len();
        //println!("{prev_len} {cur_len}");
    }
    for rule in new_trans.iter() {
        rules.insert(*rule);
    }
    println!("ADDED new_trans +{} {}", rules.len() - l, rules.len());
    l = rules.len();

    // Find all betweens.
    let trans_vec = rules
        .iter()
        .filter(|x| matches!(x.1, Operation::Translate(_, _)))
        .copied()
        .collect::<Vec<_>>();
    #[allow(clippy::needless_range_loop)]
    for i in 0..trans_vec.len() - 1 {
        let (l_to, Operation::Translate((l_dx, l_dy), l_from)) = trans_vec[i] else {
            panic!()
        };
        for j in i + 1..trans_vec.len() {
            let (r_to, Operation::Translate((r_dx, r_dy), r_from)) = trans_vec[j] else {
                panic!()
            };

            //println!("{l_to} ({l_dx}, {l_dy}) {l_from}  {r_to} ({r_dx}, {r_dy}) {r_from}");

            if l_from == r_from && (l_dx, l_dy) == (-r_dx, -r_dy) && l_to != r_to {
                println!("000000000000000000000000000000000000000000000000000000000000");
                rules.insert((l_from, Operation::Between(l_to, r_to)));
                rules.insert((l_from, Operation::Between(r_to, l_to)));
                rules.insert((l_to, Operation::Extend(r_to, l_from)));
                rules.insert((r_to, Operation::Extend(l_to, l_from)));
            }
            if l_to == r_to && (l_dx, l_dy) == (-r_dx, -r_dy) && l_from != r_from {
                //println!("111111111111111111100000000000000000000000000000000000000000");
                rules.insert((l_to, Operation::Between(l_from, r_from)));
                rules.insert((l_to, Operation::Between(r_from, l_from)));
                rules.insert((l_from, Operation::Extend(r_from, l_to)));
                rules.insert((r_from, Operation::Extend(l_from, l_to)));
            }
            if l_to == r_from && (l_dx, l_dy) == (r_dx, r_dy) && l_from != r_to {
                //println!("222222222222222222222222200000000000000000000000000000000000");
                rules.insert((l_to, Operation::Between(l_from, r_to)));
                rules.insert((l_to, Operation::Between(r_from, l_to)));
                rules.insert((l_from, Operation::Extend(r_to, l_to)));
                rules.insert((r_to, Operation::Extend(l_from, l_to)));
            }
            if l_from == r_to && (l_dx, l_dy) == (r_dx, r_dy) && l_to != r_from {
                //println!("333333333333333333333333333333330000000000000000000000000000");
                rules.insert((l_from, Operation::Between(l_to, r_from)));
                rules.insert((l_from, Operation::Between(r_to, l_from)));
                rules.insert((l_to, Operation::Extend(r_from, l_from)));
                rules.insert((r_from, Operation::Extend(l_to, l_from)));
            }
        }
    }
    println!("ADDED all between +{} {}", rules.len() - l, rules.len());
    l = rules.len();

    // Calculate reverse translations.
    let rules_vec = rules.iter().copied().collect::<Vec<_>>();
    for rule in rules_vec {
        if let (to, Operation::Translate((dx, dy), from)) = rule {
            rules.insert((from, Operation::Translate((-dx, -dy), to)));
        }
    }
    println!(
        "ADDED reverse translations +{} {}",
        rules.len() - l,
        rules.len()
    );
    l = rules.len();

    // Create extends from betweens.
    let rules_vec = rules.iter().copied().collect::<Vec<_>>();
    for rule in rules_vec {
        if let (mid, Operation::Between(l, r)) = rule {
            rules.insert((l, Operation::Extend(r, mid)));
            rules.insert((r, Operation::Extend(l, mid)));
        }
    }
    println!(
        "ADDED extends from betweens +{} {}",
        rules.len() - l,
        rules.len()
    );
    l = rules.len();

    for (symbol, operation) in &rules {
        locations
            .entry(symbol)
            .and_modify(|x| x.push(*operation))
            .or_insert(vec![*operation]);
        operations
            .entry(*operation)
            .and_modify(|x| x.push(symbol))
            .or_insert(vec![symbol]);
    }
    println!(
        "FINAL added operations +{} r:{} o:{}",
        rules.len() - l,
        rules.len(),
        operations.len()
    );

    (locations, operations)
}
