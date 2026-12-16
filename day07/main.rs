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
    while after > before {
        calculate_translation_aliases(&mut map);
        calculate_between_aliases(&mut map);
        calculate_extend_aliases(&mut map);
        before = after;
        after = map.len();
    }

    println!(
        "map symbol count: {}",
        map.iter()
            .fold(HashSet::new(), |mut acc, x| {
                acc.insert(x.0);
                acc
            })
            .len()
    );

    assert_eq!((19350, 11895), locate2("SHOVEL", &map));
    let part2 = locate2("X", &map);
    println!("Part 2: {},{}", part2.0, part2.1);
}

fn calculate_translation_aliases(map: &mut LocationMap2) {
    // Translation aliases.
    let mut trs = HashMap::<(Coordinate, Symbol), Vec<Symbol>>::new();
    for (symbol, operation) in map.iter() {
        if let Operation::Translate(coord, sym) = operation {
            for alias in aliases(sym, map) {
                trs.entry((*coord, *symbol))
                    .and_modify(|x| x.push(alias))
                    .or_insert(vec![alias]);
                trs.entry((*coord, alias))
                    .and_modify(|x| x.push(symbol))
                    .or_insert(vec![symbol]);
            }
        }
    }
    //println!("------> {:?}", trs.iter().filter(|x| x.1.len() == 2).collect::<Vec<_>>());
    //    assert_eq!(2, trs.iter().map(|x| x.1.len()).max().unwrap());
    for (_, pair) in trs {
        if pair.len() == 2 {
            map.insert((pair[0], Operation::Alias(pair[1])));
            map.insert((pair[1], Operation::Alias(pair[0])));
        } else {
            for l in 0..pair.len() - 1 {
                for r in l..pair.len() {
                    map.insert((pair[l], Operation::Alias(pair[r])));
                    map.insert((pair[r], Operation::Alias(pair[l])));
                }
            }
        }
    }
    println!("map after translate len: {}", map.len());
    println!(
        "HSPD <-> VCM {:?}",
        map.iter()
            .filter(|(s, o)| (s == &"HSPD" || s == &"VCM") && matches!(o, Operation::Alias(_)))
            .collect::<Vec<_>>()
    );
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
    //println!("{betweens:?}");
    // Assume aliases only come in pairs.
    //assert!(betweens.iter().map(|x| x.1.len()).max().unwrap() <= 3);
    for (_, pair) in betweens {
        /*
        if pair.len() == 2 {
            map.insert((pair[0], Operation::Alias(pair[1])));
            map.insert((pair[1], Operation::Alias(pair[0])));
        } else if pair.len() == 3 {
            map.insert((pair[0], Operation::Alias(pair[1])));
            map.insert((pair[0], Operation::Alias(pair[2])));
            map.insert((pair[1], Operation::Alias(pair[0])));
            map.insert((pair[1], Operation::Alias(pair[2])));
            map.insert((pair[2], Operation::Alias(pair[0])));
            map.insert((pair[2], Operation::Alias(pair[1])));
        } else {
        */
        for l in 0..pair.len() - 1 {
            for r in l..pair.len() {
                map.insert((pair[l], Operation::Alias(pair[r])));
                map.insert((pair[r], Operation::Alias(pair[l])));
            }
        }
        // }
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
    //println!("{extends:?}");
    // Assume aliases only come in pairs.
    //assert_eq!(2, extends.iter().map(|x| x.1.len()).max().unwrap());
    for (_, pair) in extends {
        //if pair.len() == 2 {
        //    map.insert((pair[0], Operation::Alias(pair[1])));
        //    map.insert((pair[1], Operation::Alias(pair[0])));
        //}

        for l in 0..pair.len() - 1 {
            for r in l..pair.len() {
                map.insert((pair[l], Operation::Alias(pair[r])));
                map.insert((pair[r], Operation::Alias(pair[l])));
            }
        }
    }
    println!("map after extends len: {}", map.len());
}

fn locate2(location: Symbol, map: &LocationMap2) -> Coordinate {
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
        if let Some(solution) = solved.get(location) {
            return *solution;
        }
    }

    let symbols = map.iter().fold(HashSet::new(), |mut acc, x| {
        acc.insert(x.0);
        acc
    });
    //println!("{symbols:?}");
    /*
    println!("not solved: {:?}", {
        let mut s = symbols
            .iter()
            .filter(|x| !solved.contains_key(*x))
            .collect::<Vec<_>>();
        s.sort();
        s
    });
    */

    /*
    fn explore(
        sym: Symbol,
        m: &LocationMap2,
        solved: &HashMap<Symbol, Coordinate>,
        mut cache: Vec<Symbol>,
    ) {
        if solved.contains_key(sym) || cache.contains(&sym) {
            cache.push(sym);
            return;
        }
        cache.push(sym);
        println!("::>> {sym}");
        for (l, o) in m {
            if *l == sym {
                match o {
                    Operation::Translate(_, s) => explore(s, m, solved, cache.clone()),
                    Operation::Between(s1, s2) => {
                        explore(s1, m, solved, cache.clone());
                        explore(s2, m, solved, cache.clone());
                    }
                    Operation::Extend(s1, s2) => {
                        explore(s1, m, solved, cache.clone());
                        explore(s2, m, solved, cache.clone());
                    }
                    Operation::Location(_) => {}
                    Operation::Alias(s) => explore(s, m, solved, cache.clone()),
                }
            }
        }
    }
    let asdf = Vec::new();
    explore("X", map, &solved, asdf);
    */

    //println!("{solved:?}");
    println!("shovel: {:?}", solved.get("SHOVEL"));
    println!("x: {:?}", solved.get("X"));
    /*
    //for (l, o) in map {
    //    if let Operation::Alias(a) = o {
    //        println!(" -> {l} {a}");
    //    }
    //}
    println!("..> {:?}", map.iter().filter(|x| x.0 == "WDMHW").collect::<Vec<_>>());
    */
    unreachable!()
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

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
enum Operation {
    Translate(Coordinate, Symbol),
    Between(Symbol, Symbol),
    Extend(Symbol, Symbol),
    Location(Coordinate),
    Alias(&'static str),
}

/*
// Find translations that equate to between relationships.
let mut trans_betweens = HashMap::<Symbol, (Symbol, Symbol)>::new();
let translations = map
    .iter()
    .filter(|(_, op)| matches!(op, Operation::Translate(_, _)))
    .collect::<Vec<_>>();
for i in 0..translations.len() - 1 {
    for j in i + 1..translations.len() {
        if translations[i].0 == translations[j].0 {
            //println!("!!{i}!!{j}!! >>>>>> {:?} {:?}", translations[i], translations[j]);
            if let Operation::Translate((ldx, ldy), lsym) = translations[i].1
                && let Operation::Translate((rdx, rdy), rsym) = translations[j].1
            {
                println!("!!{i}!!{j}!! >>>>>> ({ldx}, {ldy}) ({rdx}, {rdy})");
                if ldx == -rdx && ldy == -rdy {
                    println!(
                        "!!{i}!!{j}!! >>>>>> {:?} {:?}",
                        translations[i], translations[j]
                    );
                    trans_betweens.insert(translations[i].0, (lsym, rsym));
                }
                if ldx == rdx && ldy == rdy {
                    println!(
                        "  !!{i}!!{j}!! >>>>>> {:?} {:?}",
                        translations[i], translations[j]
                    );
                }
            }
        }
    }
}
println!("!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!1>>>>>>> {trans_betweens:?}");
*/

/*
// Find locations that are aliased by being between the same location pair.
let mut betweens = HashMap::<[Symbol; 2], Vec<Symbol>>::new();
for (symbol, operation) in &map {
    if let Operation::Between(left, right) = operation {
        let mut key = [*right, *left];
        key.sort();
        betweens
            .entry(key)
            .and_modify(|x| x.push(symbol))
            .or_insert(vec![symbol]);
    }
}
//println!("{betweens:?}");
// Assume aliases only come in pairs.
assert_eq!(2, betweens.iter().map(|x| x.1.len()).max().unwrap());
for (_, pair) in betweens {
    if pair.len() == 2 {
        map.push((pair[0], Operation::Alias(pair[1])));
        map.push((pair[1], Operation::Alias(pair[0])));
    }
}
println!("map after betweens len: {}", map.len());
*/

/*
// Translation aliases.
let mut trs = HashMap::<(Coordinate, Symbol), Vec<Symbol>>::new();
for (symbol, operation) in &map {
    if let Operation::Translate(coord, sym) = operation {
        trs.entry((*coord, *symbol))
            .and_modify(|x| x.push(sym))
            .or_insert(vec![sym]);
        trs.entry((*coord, *sym))
            .and_modify(|x| x.push(symbol))
            .or_insert(vec![symbol]);
    }
}
//println!("------> {:?}", trs.iter().filter(|x| x.1.len() == 2).collect::<Vec<_>>());
for (_, pair) in trs {
    if pair.len() == 2 {
        map.push((pair[0], Operation::Alias(pair[1])));
        map.push((pair[1], Operation::Alias(pair[0])));
    }
}
println!("map after translate len: {}", map.len());
println!(
    "HSPD <-> VCM {:?}",
    map.iter()
        .filter(|(s, o)| (s == &"HSPD" || s == &"VCM") && matches!(o, Operation::Alias(_)))
        .collect::<Vec<_>>()
);
*/

/*
// Extend aliases.
let mut extends = HashMap::<[Symbol; 2], Vec<Symbol>>::new();
for (symbol, operation) in &map {
    if let Operation::Extend(left, right) = operation {
        let mut key = [*right, *left];
        key.sort();
        extends
            .entry(key)
            .and_modify(|x| x.push(symbol))
            .or_insert(vec![symbol]);
    }
}
//println!("{extends:?}");
// Assume aliases only come in pairs.
assert_eq!(2, extends.iter().map(|x| x.1.len()).max().unwrap());
for (_, pair) in extends {
    if pair.len() == 2 {
        map.push((pair[0], Operation::Alias(pair[1])));
        map.push((pair[1], Operation::Alias(pair[0])));
    }
}
println!("map after extends len: {}", map.len());
*/
