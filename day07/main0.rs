use std::collections::{HashMap, HashSet};

type Symbol = &'static str;
type LocationMap1 = HashMap<&'static str, Operation>;
type LocationMap2 = HashSet<(&'static str, Operation)>;
type Coordinate = (isize, isize);

fn main() {
    let input = include_str!("input.txt");

    let map: LocationMap1 = generate_map1(input);
    let part1 = locate1("SHOVEL", &map);
    println!("Part 1: {},{}", part1.0, part1.1);

    let mut map: LocationMap2 = generate_map2(input);
    println!("map orig len: {}", map.len());

    let mut before = 0;
    let mut after = map.len();
    let mut solutions = locate2("X", &map);
    while after > before {
        println!(".....calculate_location_aliases");
        calculate_location_aliases(&mut map);
        println!(".....calculate_translation_aliases");
        calculate_translation_aliases(&mut map);
        println!(".....calculate_between_aliases");
        calculate_between_aliases(&mut map);
        println!(".....calculate_extend_aliases");
        calculate_extend_aliases(&mut map);
        //        println!(".....calculate_translation_betweens");
        //        calculate_translation_betweens(&mut map);
        println!(".....calculate_extra_betweens");
        calculate_extra_betweens(&mut map, &solutions);
        println!(".....locate2");
        solutions = locate2("X", &map);
        before = after;
        after = map.len();
    }

    /*
    if let Some(solution) = search_tree("X", &map, HashSet::new()) {
        println!("???? !!!! ????? !!!! {solution:?}");
    }
    */

    println!(
        "map symbol count: {}",
        map.iter()
            .fold(HashSet::new(), |mut acc, x| {
                acc.insert(x.0);
                acc
            })
            .len()
    );

    //assert_eq!((19350, 11895), locate2("SHOVEL", &map));
    let part2 = locate2("X", &map)["X"];
    println!("Part 2: {},{}", part2.0, part2.1);
}

fn aliases(symbol: Symbol, map: &LocationMap2) -> Vec<Symbol> {
    let mut result = vec![symbol];
    for alias in map
        .iter()
        .filter(|(s, o)| *s == symbol && matches!(o, Operation::Alias(_)))
    {
        if let Operation::Alias(a) = alias.1 {
            result.push(a);
        }
    }
    result
}

fn search_tree(
    symbol: Symbol,
    map: &LocationMap2,
    mut cache: HashSet<Symbol>,
) -> Option<Coordinate> {
    if cache.contains(symbol) {
        return None;
    }
    cache.insert(symbol);

    let to_search: Vec<Operation> = map
        .iter()
        .filter(|(s, o)| *s == symbol)
        .map(|&x| x.1)
        .collect();
    if to_search.is_empty() {
        println!("EMPTY 000000000000000000000000000>>>>>!!>> {symbol}");
        return None;
    }
    let mut result: Option<Coordinate> = None;
    for op in to_search {
        match op {
            Operation::Translate(coord, sym) => {
                if let Some(c) = search_tree(sym, map, cache.clone()) {
                    result = Some((c.0 + coord.0, c.1 + coord.1));
                }
            }
            Operation::Between(left, right) => {
                if let Some(left) = search_tree(left, map, cache.clone())
                    && let Some(right) = search_tree(right, map, cache.clone())
                {
                    result = Some(((left.0 + right.0) / 2, (left.1 + right.1) / 2));
                }
            }
            Operation::Extend(end, middle) => {
                if let Some(end) = search_tree(end, map, cache.clone())
                    && let Some(middle) = search_tree(middle, map, cache.clone())
                {
                    result = Some((2 * middle.0 - end.0, 2 * middle.1 - end.1));
                }
            }
            Operation::Location(coord) => return Some(coord),
            Operation::Alias(symbol) => {
                if let Some(c) = search_tree(symbol, map, cache.clone()) {
                    result = Some(c);
                }
            }
        }
    }
    /*
    if symbol == "X" && let Some(solution) = result {
        println!("sssssssssssssssssssssssssssssssss: {solution:?}");
    } else {
        println!("NONE: -------------------> {symbol}");
    }
    None
    */
    result
}

fn calculate_location_aliases(map: &mut LocationMap2) {
    let mut la = HashMap::<Coordinate, Vec<Symbol>>::new();
    for (symbol, operation) in map.iter() {
        if let Operation::Location(coord) = operation {
            //for symbol in aliases(symbol, map) {
            la.entry(*coord)
                .and_modify(|x| x.push(symbol))
                .or_insert(vec![symbol]);
            //
        }
    }
    for (_, aliases) in la {
        if aliases.len() > 2 {
            println!("===========>>> {aliases:?}");
        }
        for l in 0..aliases.len() - 1 {
            for r in l..aliases.len() {
                map.insert((aliases[l], Operation::Alias(aliases[r])));
                map.insert((aliases[r], Operation::Alias(aliases[l])));
            }
        }
    }
    println!("map after localstion len: {}", map.len());
}

fn calculate_translation_aliases(map: &mut LocationMap2) {
    // Translation aliases.
    let mut trs = HashMap::<(Coordinate, Symbol), Vec<Symbol>>::new();
    for (symbol, operation) in map.iter() {
        if let Operation::Translate(coord, sym) = operation {
            for alias in aliases(sym, map) {
                for symbol in aliases(symbol, map) {
                    trs.entry((*coord, symbol))
                        .and_modify(|x| x.push(alias))
                        .or_insert(vec![alias]);
                    trs.entry((*coord, alias))
                        .and_modify(|x| x.push(symbol))
                        .or_insert(vec![symbol]);
                }
            }
        }
    }
    //println!("------> {:?}", trs.iter().filter(|x| x.1.len() == 2).collect::<Vec<_>>());
    //    assert_eq!(2, trs.iter().map(|x| x.1.len()).max().unwrap());
    for (_, pair) in trs {
        for l in 0..pair.len() - 1 {
            for r in l..pair.len() {
                map.insert((pair[l], Operation::Alias(pair[r])));
                map.insert((pair[r], Operation::Alias(pair[l])));
            }
        }
    }
    println!("map after translate len: {}", map.len());
}

fn calculate_translation_betweens(map: &mut LocationMap2) {
    let mut pairs = HashMap::<Coordinate, Vec<(Symbol, Symbol)>>::new();
    for (to, operation) in map.iter() {
        if let Operation::Translate(delta, from) = operation {
            pairs
                .entry(*delta)
                .and_modify(|x| x.push((from, to)))
                .or_insert(vec![(from, to)]);
        }
    }
    for pairs in pairs.values() {
        //println!("1111?????>> {pairs:?}");
        for p1 in 0..pairs.len() - 1 {
            for p2 in p1 + 1..pairs.len() {
                for a11 in aliases(pairs[p1].0, map) {
                    for a12 in aliases(pairs[p1].1, map) {
                        for b11 in aliases(pairs[p2].0, map) {
                            for b12 in aliases(pairs[p2].1, map) {
                                if a11 == b12 || b11 == a12 {
                                    println!("!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!1:>");
                                }
                            }
                        }
                    }
                }
            }
        }

        /*
        if pairs.len() == 2 {
            println!("0000?????>> {pairs:?}");
            if pairs[0].0 == pairs[1].1 || pairs[1].0 == pairs[0].1 {
                println!("1111?????>> {pairs:?}");
            }
        }
        */
    }
}

fn calculate_extra_betweens(map: &mut LocationMap2, solutions: &HashMap<Symbol, Coordinate>) {
    let mut betweens: Vec<Operation> = Vec::new();
    let mut translations: Vec<Operation> = Vec::new();
    let lm: Vec<(Symbol, Operation)> = map.clone().iter().copied().collect();
    for (l_to, operator) in &lm {
        if let Operation::Translate(l_coord, l_from) = operator {
            for (r_to, operator) in &lm {
                #[allow(clippy::collapsible_if)]
                if let Operation::Translate(r_coord, r_from) = operator {
                    //println!(
                    //    "-- {l_to:?} {l_coord:?} {l_from:?} -- {r_to:?} {r_coord:?} {r_from:?} --"
                    //);
                    if l_coord.0 == -r_coord.0 && l_coord.1 == -r_coord.1 && l_from == r_from {
                        //println!("_-_-_-_-_-_-_-_-_-_-_->> {l_from} between {l_to} {r_to}");
                        map.insert((l_from, Operation::Between(l_to, r_to)));
                        map.insert((r_to, Operation::Extend(l_to, l_from)));
                        map.insert((l_to, Operation::Extend(r_to, l_from)));
                        //unreachable!();
                    }
                    if l_coord.0 == r_coord.0 && l_coord.1 == r_coord.1 {
                        if r_to == l_from {
                            map.insert((r_to, Operation::Between(r_from, l_to)));
                            map.insert((l_to, Operation::Extend(r_from, r_to)));
                            map.insert((r_from, Operation::Between(l_to, r_to)));
                        } else if r_from == l_to {
                            map.insert((l_to, Operation::Between(l_from, r_to)));
                            map.insert((r_to, Operation::Extend(l_from, l_to)));
                            map.insert((l_from, Operation::Between(r_to, l_to)));
                        }
                        //println!("_-_-_-_-_-_-_-_-_-_-_->> {l_from} between {l_to} {r_to}");
                        //unreachable!();
                    }
                }
            }
        }
    }

    let sol: Vec<(Symbol, Coordinate)> = solutions.iter().map(|(s, o)| (*s, *o)).collect();
    for (s1, (c1_x, c1_y)) in &sol {
        for (s2, (c2_x, c2_y)) in &sol {
            for (s3, (c3_x, c3_y)) in &sol {
                #[allow(clippy::collapsible_if)]
                if s1 != s2 && s1 != s3 && s2 != s3 {
                    if (*c1_x + *c2_x) / 2 == *c3_x && (*c1_y + *c2_y) / 2 == *c3_y {
                        map.insert((s3, Operation::Between(s1, s2)));
                        map.insert((s2, Operation::Extend(s1, s3)));
                        map.insert((s1, Operation::Extend(s2, s3)));
                        //println!("!!!!!!!!!!!!!!!!!!!!!!!!! AAAAAAAAAA!!!!!!!! {s1} {s2} {s3}");
                    }
                    /*
                    else if (*c1_x + *c3_x) / 2 == *c2_x && (*c1_y + *c3_y) / 2 == *c2_y {
                        map.insert((s2, Operation::Between(s1, s3)));
                        map.insert((s3, Operation::Extend(s1, s2)));
                        map.insert((s1, Operation::Extend(s3, s2)));
                        //println!("!!!!!!!!!!!!!!!!!!!!!!!!! BBBBBBBBBB!!!!!!!! {s1} {s2} {s3}");
                    } else if (*c2_x + *c3_x) / 2 == *c1_x && (*c2_y + *c3_y) / 2 == *c1_y {
                        map.insert((s1, Operation::Between(s2, s3)));
                        map.insert((s3, Operation::Extend(s2, s1)));
                        map.insert((s2, Operation::Extend(s3, s1)));
                        //println!("!!!!!!!!!!!!!!!!!!!!!!!!! CCCCCCCCCC!!!!!!!! {s1} {s2} {s3}");
                    }
                    */
                }
            }
        }
    }
    for (s1, (c1_x, c1_y)) in &sol {
        for (s2, (c2_x, c2_y)) in &sol {
            if s1 != s2 {
                map.insert((s1, Operation::Translate((c1_x - c2_x, c1_y - c2_y), s2)));
                map.insert((s2, Operation::Translate((c2_x - c1_x, c2_y - c1_y), s1)));
            }
        }
    }
    println!("map after extra betweens len: {}", map.len());
}

fn calculate_between_aliases(map: &mut LocationMap2) {
    // Find locations that are aliased by being between the same location pair.
    let mut betweens = HashMap::<[Symbol; 2], Vec<Symbol>>::new();
    for (symbol, operation) in map.iter() {
        if let Operation::Between(left, right) = operation {
            for l_alias in aliases(left, map) {
                for r_alias in aliases(right, map) {
                    let mut key = [l_alias, r_alias];
                    key.sort();
                    betweens
                        .entry(key)
                        .and_modify(|x| x.push(symbol))
                        .or_insert(vec![symbol]);
                }
            }
        }
    }
    for (_, aliases) in betweens {
        for l in 0..aliases.len() - 1 {
            for r in l..aliases.len() {
                map.insert((aliases[l], Operation::Alias(aliases[r])));
                map.insert((aliases[r], Operation::Alias(aliases[l])));
            }
        }
    }
    println!("map after betweens len: {}", map.len());
}

fn calculate_extend_aliases(map: &mut LocationMap2) {
    // Extend aliases.
    let mut extends = HashMap::<[Symbol; 2], Vec<Symbol>>::new();
    for (symbol, operation) in map.iter() {
        if let Operation::Extend(left, right) = operation {
            for l_alias in aliases(left, map) {
                for r_alias in aliases(right, map) {
                    let mut key = [l_alias, r_alias];
                    key.sort();
                    extends
                        .entry(key)
                        .and_modify(|x| x.push(symbol))
                        .or_insert(vec![symbol]);
                }
            }
        }
    }
    for (_, aliases) in extends {
        for l in 0..aliases.len() - 1 {
            for r in l..aliases.len() {
                map.insert((aliases[l], Operation::Alias(aliases[r])));
                map.insert((aliases[r], Operation::Alias(aliases[l])));
            }
        }
    }
    println!("map after extends len: {}", map.len());
}

fn locate2(location: Symbol, map: &LocationMap2) -> HashMap<Symbol, Coordinate> {
    let mut solved = HashMap::<Symbol, Coordinate>::new();
    let mut last_len = solved.len();
    loop {
        for (loc, op) in map {
            if !solved.contains_key(loc) {
                match op {
                    Operation::Translate(delta, from) => {
                        if let Some(x) = solved.get(from) {
                            solved.insert(loc, (x.0 + delta.0, x.1 + delta.1));
                        }
                    }
                    Operation::Between(left, right) => {
                        if let Some(left) = solved.get(left)
                            && let Some(right) = solved.get(right)
                        {
                            solved.insert(loc, ((left.0 + right.0) / 2, (left.1 + right.1) / 2));
                        }
                    }
                    Operation::Extend(end, middle) => {
                        if let Some(end) = solved.get(end)
                            && let Some(middle) = solved.get(middle)
                        {
                            solved.insert(loc, (2 * middle.0 - end.0, 2 * middle.1 - end.1));
                        }
                    }
                    Operation::Location(coord) => {
                        solved.insert(loc, *coord);
                    }
                    Operation::Alias(other) => {
                        if let Some(other) = solved.get(other) {
                            solved.insert(loc, *other);
                        }
                    }
                }
            }
        }
        if last_len == solved.len() {
            println!("===========> {}", solved.len());
            break;
        }
        last_len = solved.len();

        if solved.get(location).is_some() {
            break;
        }
    }

    let symbols = map.iter().fold(HashSet::new(), |mut acc, x| {
        acc.insert(x.0);
        acc
    });

    println!("map symbols: {}, solved: {}", symbols.len(), solved.len());

    println!("shovel: {:?}", solved.get("SHOVEL"));
    println!("x: {:?}", solved.get("X"));

    solved
}

fn generate_map1(input: &'static str) -> LocationMap1 {
    input.lines().fold(HashMap::new(), |mut locations, line| {
        let (loc, op) = line.split_once(" is ").unwrap();
        let operation = if let Some((tr, from)) = op.split_once(" from ") {
            let (tr_x, tr_y) = tr.split_once(',').unwrap();
            Operation::Translate((tr_x.parse().unwrap(), tr_y.parse().unwrap()), from)
        } else if let Some(op) = op.strip_prefix("between ") {
            let (left, right) = op.split_once(" and ").unwrap();
            Operation::Between(left, right)
        } else if let Some(op) = op.strip_prefix("at ") {
            let (x, y) = op.split_once(',').unwrap();
            Operation::Location((x.parse().unwrap(), y.parse().unwrap()))
        } else {
            unreachable!(">>{loc}<< >>{op}<<")
        };
        locations.insert(loc, operation);
        locations
    })
}

fn generate_map2(input: Symbol) -> LocationMap2 {
    input.lines().fold(HashSet::new(), |mut locations, line| {
        let (loc, op) = line.split_once(" is ").unwrap();
        let mut operations = if let Some((tr, from)) = op.split_once(" from ") {
            let (tr_x, tr_y) = tr.split_once(',').unwrap();
            vec![
                (
                    loc,
                    Operation::Translate((tr_x.parse().unwrap(), tr_y.parse().unwrap()), from),
                ),
                (
                    from,
                    Operation::Translate(
                        (
                            -tr_x.parse::<isize>().unwrap(),
                            -tr_y.parse::<isize>().unwrap(),
                        ),
                        loc,
                    ),
                ),
            ]
        } else if let Some(op) = op.strip_prefix("between ") {
            let (left, right) = op.split_once(" and ").unwrap();
            vec![
                (loc, Operation::Between(left, right)),
                (right, Operation::Extend(left, loc)),
                (left, Operation::Extend(right, loc)),
            ]
        } else if let Some(op) = op.strip_prefix("at ") {
            let (x, y) = op.split_once(',').unwrap();
            vec![(
                loc,
                Operation::Location((x.parse().unwrap(), y.parse().unwrap())),
            )]
        } else {
            unreachable!(">>{loc}<< >>{op}<<")
        };
        for op in operations {
            locations.insert(op);
        }
        locations
    })
}

fn locate1(location: Symbol, map: &LocationMap1) -> Coordinate {
    match map[location] {
        Operation::Translate(coord, sym) => {
            let loc = locate1(sym, map);
            let result = (loc.0 + coord.0, loc.1 + coord.1);
            //println!("{location} TRANSLATE : loc: {loc:?} by {coord:?} => {result:?}");
            result
        }
        Operation::Between(left, right) => {
            let left = locate1(left, map);
            let right = locate1(right, map);
            let result = ((left.0 + right.0) / 2, (left.1 + right.1) / 2);
            //println!("{location} BETWEEN : {left:?}, {right:?} => {result:?}");
            result
        }
        Operation::Extend(_end, _middle) => {
            unreachable!()
            /*
            let end = locate(end, map, cache.clone());
            let middle = locate(middle, map, cache.clone());
            (2 * middle.0 - end.0, 2 * middle.1 - end.1)
            */
        }
        Operation::Location(coord) => {
            //println!("{location} AT : {coord:?}");
            coord
        }
        Operation::Alias(_symbol) => {
            unreachable!()
            /*
            println!("{location} ALIAS : {symbol}");
            locate(symbol, map, cache.clone())
            */
        }
    }
}

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
enum Operation {
    Translate(Coordinate, Symbol),
    Between(Symbol, Symbol),
    Extend(Symbol, Symbol),
    Location(Coordinate),
    Alias(&'static str),
}
