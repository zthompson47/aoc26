use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
};

type Symbol = &'static str;
type Coordinate = (isize, isize);
type Rules = HashSet<(Symbol, Expr)>;

#[allow(unused)]
fn locations_solved(rules: &Rules) -> usize {
    rules
        .iter()
        .filter(|(_, expr)| matches!(expr, Expr::Location(_)))
        .count()
}

fn main() {
    let input = include_str!("input.txt");
    let mut rules = parse_input(input);

    println!("Rules start len: {}", rules.len());

    /*
    //translate_known_locations(&mut rules);
    find_tunnels(&mut rules);
    for r1 in &rules {
        if let (to1, Expr::Translate((x1, y1), from1)) = r1 {
            for r2 in &rules {
                if let (mid2, Expr::Between(a2, b2)) = r2 {
                    if to1 == a2 && from1 == b2
                        || to1 == a2 && from1 == mid2
                        || to1 == mid2 && from1 == b2
                        || from1 == a2 && to1 == b2
                        || from1 == a2 && to1 == mid2
                        || from1 == mid2 && to1 == b2
                    {
                        println!("{r1:?} {r2:?}");
                    }
                }
            }
        }
    }
    return;
    */

    let mut prior_rules_len = rules.len();
    loop {
        let mut len = rules.len();
        /*
        translate_known_locations(&mut rules);
        println!(
            "Rules after translate_known_locations: +{} => {}",
            rules.len() - len,
            rules.len()
        );
        */

        len = rules.len();
        //fill_translations(&mut rules);
        println!(
            "Rules after fill_translations: +{} => {}",
            rules.len() - len,
            rules.len()
        );

        len = rules.len();
        //resolve_aliases(&mut rules);
        println!(
            "Rules after resolve_aliases: +{} => {}",
            rules.len() - len,
            rules.len()
        );

        len = rules.len();
        //fill_aliases(&mut rules);
        println!(
            "Rules after fill_aliases: +{} => {}",
            rules.len() - len,
            rules.len()
        );

        len = rules.len();
        find_tunnels(&mut rules);
        println!(
            "Rules after find_tunnels: +{} => {}",
            rules.len() - len,
            rules.len()
        );
        if rules.len() == prior_rules_len {
            break;
        }
        prior_rules_len = rules.len();

        /*println!(
            "Overlapping betweens: {:?}",
            check_for_overlapping_betweens(&mut rules)
        );*/
    }

    /*
    let mut prior_rules_len = rules.len();
    println!("rules len orig: {}", rules.len());
    resolve_aliases(&mut rules);
    loop {
        println!("  rules enter loop: {}", rules.len());
        resolve_aliases(&mut rules);
        println!("  rules after resolve_aliases: {}", rules.len());
        translate_known_locations(&mut rules);
        println!("  rules after translate_known_locations: {}", rules.len());
        fill_translations(&mut rules);
        println!("  rules after fill_translation: {}", rules.len());
        find_tunnels(&mut rules);
        println!("  rules after find_tunnels: {}", rules.len());
        //reverse_fill(&mut rules);
        //println!("  rules after reverse_fill: {}", rules.len());
        if prior_rules_len == rules.len() {
            break;
        }
        prior_rules_len = rules.len();
        println!("rules len: {prior_rules_len}");
    }
    println!("rules len after loop: {}", rules.len());
    resolve_aliases(&mut rules);
    println!("rules after resolve_aliases: {}", rules.len());
    */

    //let to_solve = "SHOVEL";
    let to_solve = "X";

    //let to_solve = "SWCVBC";
    //let to_solve = "BKHGSV";
    //let to_solve = "PCC";
    //let to_solve = "TKP";
    //let to_solve = "PW";

    let mut rules: Vec<(Symbol, Expr)> = rules.into_iter().collect();
    rules.sort();

    // Pre-fill solutions with known locations.
    let mut solutions = rules
        .iter()
        .filter(|(_, expr)| matches!(expr, Expr::Location(_)))
        .fold(HashMap::new(), |mut acc, (loc, expr)| {
            if let Expr::Location(coord) = expr {
                acc.insert(*loc, Some(*coord));
            }
            acc
        });

    // Try to solve for every location and cache solutions.
    let locations: HashSet<Symbol> = rules.iter().fold(HashSet::new(), |mut acc, (loc, expr)| {
        acc.insert(loc);
        match expr {
            Expr::Translate(_, from) => {
                acc.insert(from);
            }
            Expr::Between(a, b) => {
                acc.insert(a);
                acc.insert(b);
            }
            Expr::Extend(a, b) => {
                acc.insert(a);
                acc.insert(b);
            }
            Expr::Location(_) => {}
            Expr::Alias(_) => {}
        }
        acc
    });
    for loc in locations {
        let mut s_clone = solutions.clone();
        let mut nones: HashMap<usize, Vec<Symbol>> = HashMap::new();
        if let Some(solution) = locate(loc, &rules, Vec::new(), &mut s_clone, &mut nones) {
            solutions.insert(loc, Some(solution));
        }
    }

    //let _ = locate(to_solve, &rules, Vec::new(), &mut solutions);

    let mut nones: HashMap<usize, Vec<Symbol>> = HashMap::new();

    if let Some(solution) = locate(to_solve, &rules, Vec::new(), &mut solutions, &mut nones) {
        println!("Solved! {},{}", solution.0, solution.1);
    } else {
        println!("PPPPPPPPPOOOOOOOOOOOOOOPPPPPPPPPPPPPPPPPP!");
    }
    return;

    let mut nones: Vec<(usize, Vec<Symbol>)> = nones.into_iter().collect();
    nones.sort();
    for (count, symbols) in nones {
        println!("{count} {symbols:?}");
    }

    //println!("{solutions:?}");
    let mut solved = solutions
        .iter()
        .filter(|x| (*(x.1)).is_some())
        .collect::<Vec<_>>();
    solved.sort();
    for (loc, coord) in &solved {
        println!("{} {:?}", loc, coord.unwrap());
    }

    /* ALIASES
    let mut aliases = Vec::new();
    for r in rules {
        if let (loc, Expr::Alias(other)) = r {
            aliases.push((loc, other));
        }
    }
    aliases.sort();
    for a in aliases {
        println!("{a:?}");
    }
    */

    /*
    println!(
        "solved: {}",
        solutions
            .iter()
            .filter(|x| (*(x.1)).is_some())
            .collect::<Vec<_>>()
            .len()
    );
    */
    //println!("{solutions:?}");
}

fn check_for_overlapping_betweens(rules: &mut Rules) -> Vec<((Symbol, Expr), (Symbol, Expr))> {
    let mut result = Vec::new();
    for r1 in &*rules {
        for r2 in &*rules {
            if let (mid1, Expr::Between(a1, b1)) = r1
                && let (mid2, Expr::Between(a2, b2)) = r2
                && ((mid1 == a2 && mid2 == b1)
                    || (mid1 == b2 && mid2 == b1)
                    || (mid1 == a2 && mid2 == a1)
                    || (mid1 == b2 && mid2 == a1))
            {
                result.push((*r1, *r2));
            }
        }
    }
    result
}

fn resolve_aliases(rules: &mut Rules) {
    let exprs: HashMap<Expr, Vec<Symbol>> = rules
        .iter()
        .filter(|(_, e)| !matches!(e, Expr::Alias(_)) && !matches!(e, Expr::Location(_)))
        .copied()
        .fold(HashMap::new(), |mut exprs, (loc, expr)| {
            exprs
                .entry(expr)
                .and_modify(|x| x.push(loc))
                .or_insert(vec![loc]);
            exprs
        });
    for (_, locs) in exprs {
        if locs.len() > 1 {
            for loc1 in &locs {
                for loc2 in &locs {
                    if *loc1 != *loc2 {
                        rules.insert((loc1, Expr::Alias(loc2)));
                        rules.insert((loc2, Expr::Alias(loc1)));
                    }
                }
            }
        }
    }
}

fn fill_aliases(rules: &mut Rules) {
    let exprs: Vec<(Symbol, Expr)> = rules.iter().copied().collect();
    let aliases: HashMap<Symbol, Vec<Symbol>> =
        exprs.iter().copied().fold(HashMap::new(), |mut acc, x| {
            if let (l, Expr::Alias(r)) = x {
                acc.entry(l).and_modify(|x| x.push(r)).or_insert(vec![r]);
            }
            acc
        });

    for expr in &exprs {
        match expr {
            (to, Expr::Translate(delta, from)) => {
                let mut ato = vec![to];
                let mut afrom = vec![from];
                if let Some(extra_to) = aliases.get(to) {
                    for et in extra_to {
                        ato.push(et);
                    }
                }
                if let Some(extra_from) = aliases.get(from) {
                    for et in extra_from {
                        afrom.push(et);
                    }
                }
                for to in &ato {
                    for from in &afrom {
                        if to != from {
                            rules.insert((to, Expr::Translate(*delta, from)));
                        }
                    }
                }
            }
            (mid, Expr::Between(left, right)) => {
                let mut amid = vec![mid];
                let mut aleft = vec![left];
                let mut aright = vec![right];
                if let Some(extra_mid) = aliases.get(mid) {
                    for em in extra_mid {
                        amid.push(em);
                    }
                }
                if let Some(extra_left) = aliases.get(left) {
                    for el in extra_left {
                        aleft.push(el);
                    }
                }
                if let Some(extra_right) = aliases.get(right) {
                    for er in extra_right {
                        aright.push(er);
                    }
                }
                for mid in &amid {
                    for left in &aleft {
                        for right in &aright {
                            if mid != left && left != right && mid != right {
                                rules.insert((mid, Expr::Between(left, right)));
                            }
                        }
                    }
                }
            }
            (ext, Expr::Extend(end, mid)) => {
                let mut aext = vec![ext];
                let mut aend = vec![end];
                let mut amid = vec![mid];
                if let Some(extra_ext) = aliases.get(ext) {
                    for ee in extra_ext {
                        aext.push(ee);
                    }
                }
                if let Some(extra_end) = aliases.get(end) {
                    for ee in extra_end {
                        aend.push(ee);
                    }
                }
                if let Some(extra_mid) = aliases.get(mid) {
                    for em in extra_mid {
                        amid.push(em);
                    }
                }
                for ext in &aext {
                    for end in &aend {
                        for mid in &amid {
                            if ext != end && end != mid && ext != mid {
                                rules.insert((ext, Expr::Extend(end, mid)));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn translate_known_locations(rules: &mut Rules) {
    let mut locations: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Location(_)))
        .copied()
        .collect();
    /*
    println!(
        "----------------------> locations.len = {}",
        locations.len()
    );
    */
    locations.sort();
    let mut i = 0;
    for loc1 in &locations {
        for loc2 in &locations {
            let (loc1, Expr::Location((x1, y1))) = loc1 else {
                panic!()
            };
            let (loc2, Expr::Location((x2, y2))) = loc2 else {
                panic!()
            };
            if loc1 != loc2 {
                i += 1;
                rules.insert((loc1, Expr::Translate((x1 - x2, y1 - y2), loc2)));
                rules.insert((loc2, Expr::Translate((x2 - x1, y2 - y1), loc1)));
            }
        }
    }
    //println!("----------------------> loop count = {i}");
}

fn fill_translations(rules: &mut Rules) {
    let mut prior_rules = rules.len();
    loop {
        let mut trans: Vec<(Symbol, Expr)> = rules
            .iter()
            .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
            .copied()
            .collect();
        trans.sort();
        //println!("--before>>> {prior_rules}");
        if rules.len() == prior_rules {
            break;
        }

        for a in 0..trans.len() - 1 {
            for b in a + 1..trans.len() {
                let (
                    (ato, Expr::Translate((ax, ay), afrom)),
                    (bto, Expr::Translate((bx, by), bfrom)),
                ) = (trans[a], trans[b])
                else {
                    panic!()
                };
                if afrom == bto && ato != bfrom {
                    rules.insert((ato, Expr::Translate((ax + bx, ay + by), bfrom)));
                    rules.insert((bfrom, Expr::Translate((-(ax + bx), -(ay + by)), ato)));
                    if (ax, ay) == (bx, by) {
                        rules.insert((afrom, Expr::Between(ato, bfrom)));
                        rules.insert((bfrom, Expr::Extend(ato, afrom)));
                        rules.insert((ato, Expr::Extend(bfrom, afrom)));
                    }
                }
                if bfrom == ato && bto != afrom {
                    rules.insert((bto, Expr::Translate((ax + bx, ay + by), afrom)));
                    rules.insert((afrom, Expr::Translate((-(ax + bx), -(ay + by)), bto)));
                    if (ax, ay) == (bx, by) {
                        rules.insert((bfrom, Expr::Between(bto, afrom)));
                        rules.insert((afrom, Expr::Extend(bto, bfrom)));
                        rules.insert((bto, Expr::Extend(afrom, bfrom)));
                    }
                }
                if afrom == bfrom && ato != bto {
                    rules.insert((bto, Expr::Translate((-ax + bx, -ay + by), ato)));
                    rules.insert((ato, Expr::Translate((ax - bx, ay - by), bto)));
                    if (ax, ay) == (-bx, -by) {
                        rules.insert((bfrom, Expr::Between(ato, bto)));
                        rules.insert((ato, Expr::Extend(bto, bfrom)));
                        rules.insert((bto, Expr::Extend(ato, bfrom)));
                    }
                }
                if ato == bto && afrom != bfrom {
                    rules.insert((afrom, Expr::Translate((-ax + bx, -ay + by), bfrom)));
                    rules.insert((bfrom, Expr::Translate((ax - bx, ay - by), afrom)));
                    if (ax, ay) == (-bx, -by) {
                        rules.insert((ato, Expr::Between(afrom, bfrom)));
                        rules.insert((afrom, Expr::Extend(bfrom, ato)));
                        rules.insert((bfrom, Expr::Extend(afrom, ato)));
                    }
                }
            }
        }
        prior_rules = rules.len();
        //println!("--after>>> {prior_rules}");
    }
}

#[allow(unused)]
fn reverse_fill(rules: &mut Rules) {
    let mut prior_solved_count = 0;
    loop {
        let solved: HashMap<Symbol, Expr> = rules
            .iter()
            .filter(|(_, op)| matches!(op, Expr::Location(_)))
            .copied()
            .collect();
        let unsolved: HashSet<(Symbol, Expr)> = rules
            .iter()
            .filter(|(loc, _)| !solved.contains_key(loc))
            .copied()
            .collect();
        if solved.len() == prior_solved_count {
            break;
        }
        prior_solved_count = solved.len();
        for (loc, expr) in unsolved.iter() {
            match expr {
                Expr::Translate((dx, dy), from) => {
                    if let Some(Expr::Location((fromx, fromy))) = solved.get(from) {
                        rules.insert((loc, Expr::Location((fromx + dx, fromy + dy))));
                    }
                }
                Expr::Between(a, b) => {
                    if let Some(Expr::Location((ax, ay))) = solved.get(a)
                        && let Some(Expr::Location((bx, by))) = solved.get(b)
                    {
                        rules.insert((loc, Expr::Location(((ax + bx) / 2, (ay + by) / 2))));
                    }
                }
                Expr::Extend(a, mid) => {
                    if let Some(Expr::Location(end_coord)) = solved.get(a)
                        && let Some(Expr::Location(mid_coord)) = solved.get(mid)
                    {
                        rules.insert((
                            loc,
                            Expr::Location((
                                2 * mid_coord.0 - end_coord.0,
                                2 * mid_coord.1 - end_coord.1,
                            )),
                        ));
                    }
                }
                Expr::Alias(_) => todo!(),
                Expr::Location(_) => unreachable!(),
            }
        }

        // Reverse lookups.
        let mut exprs = HashMap::<Expr, Vec<Symbol>>::new();
        for (loc, expr) in unsolved {
            exprs
                .entry(expr)
                .and_modify(|x| x.push(loc))
                .or_insert(vec![loc]);
        }
        for (_, syms) in exprs {
            //if syms.len() > 1 {
            //    println!("{l:?} {syms:?}");
            //}
            for sym in syms.clone() {
                if let Some(expr_loc) = solved.get(sym) {
                    for s in syms.clone() {
                        println!("-----------------------------");
                        rules.insert((s, *expr_loc));
                    }
                }
            }
        }
    }
}

fn find_tunnels(rules: &mut Rules) {
    let mut trans: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
        .copied()
        .collect();
    let mut betweens: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Between(_, _)))
        .copied()
        .collect();
    trans.sort();
    betweens.sort();
    //println!("--> in find_tunnels trans.len: {}, betweens.len: {}", trans.len(), betweens.len());
    for a in 0..trans.len() - 1 {
        for b in a + 1..trans.len() {
            let ((ato, Expr::Translate((ax, ay), afrom)), (bto, Expr::Translate((bx, by), bfrom))) =
                (trans[a], trans[b])
            else {
                panic!()
            };

            let between1 = Expr::Between(afrom, bfrom);
            let between2 = Expr::Between(ato, bto);

            if let Some((mid1, _)) = betweens.iter().find(|(_, exp)| *exp == between1)
                && let Some((mid2, _)) = betweens.iter().find(|(_, exp)| *exp == between2)
                && (ax - bx) % 2 == 0
                && (ay - by) % 2 == 0
            {
                //let x = ax + (ax - bx) / 2;
                //let y = ay + (ay - by) / 2;
                let x = ax;
                let y = ay;

                if ax != bx {
                    /*
                    println!(
                        "-0---({ax},{ay})-({bx},{by})----->> {} {} {mid1} {mid2} : ({x},{y})",
                        ax - bx,
                        ay - by
                    );
                    */
                }

                if (ax, ay) == (bx, by) {
                    rules.insert((mid1, Expr::Translate((-x, -y), mid2)));
                    rules.insert((mid2, Expr::Translate((x, y), mid1)));
                    //rules.insert((mid1, Expr::Translate((x, y), mid2)));
                    //rules.insert((mid2, Expr::Translate((-x, -y), mid1)));
                }
            }
        }
    }
}

fn locate(
    target: Symbol,
    rules: &[(Symbol, Expr)],
    mut visited: Vec<Symbol>,
    solutions: &mut HashMap<Symbol, Option<Coordinate>>,
    nones: &mut HashMap<usize, Vec<Symbol>>,
) -> Option<Coordinate> {
    let mut space = String::new();
    for _ in 0..visited.len() {
        space.push(' ');
        space.push(' ');
    }
    let mut last_space = String::new();
    for _ in 0..visited.len().saturating_sub(1) {
        last_space.push(' ');
        last_space.push(' ');
    }
    //println!("{space}LOCATE {target}");

    // Resolve locations that evalutated to None but have solutions through an alias.
    let mut aliases = HashMap::new();
    for r in rules {
        if let (loc, Expr::Alias(other)) = r {
            aliases.insert(loc, other);
        }
    }
    for solution in solutions.clone() {
        if let (loc, Some(coord)) = solution {
            for (afrom, ato) in &aliases {
                if **afrom == loc {
                    solutions.insert(ato, Some(coord));
                }
            }
        }
    }
    /*
    for s in solutions.iter_mut() {
        if let Some(coord) = resolved.get(s) {
            s.1 = Some(coord);
        }
    }
    */

    if let Some(solution) = solutions.get(target) {
        // //println!("{last_space}SOVLED: {target} = {solution:?}");
        return *solution;
    }
    if visited.contains(&target) {
        // //println!("{last_space}VISITED: {target}");
        return None;
    }
    visited.push(target);

    for (left, right) in rules.iter().filter(|(location, _)| *location == target) {
        //if target == "SWCVBC" || target == "BKHGSV" || target == "PCC" {
        //    println!("========>>>>>>>>>>>>>>>>>>>>>>>>>>>>    FWD: {left:?} => {right:?}");
        //}
        // //println!("{space}FWD: {left:?} => {right:?}");
        let solution = match right {
            Expr::Alias(other) => {
                if target == "SWCVBC" || target == "BKHGSV" || target == "PCC" {
                    /*println!(
                        "=======>>>>>>>>>>>>>>>>>>>>>>>>>>> ALIAS: {target} => {other}, {:?} {:?} {:?}",
                        solutions.get(other),
                        visited.contains(other),
                        visited
                    );*/
                }
                // //println!("{space}ALIAS: {target} => {other}");
                locate(other, rules, visited.clone(), solutions, nones)
            }
            Expr::Translate(delta, from) => locate(from, rules, visited.clone(), solutions, nones)
                .map(|from| (delta.0 + from.0, delta.1 + from.1)),
            Expr::Between(a, b) => {
                if let Some(a_coord) = locate(a, rules, visited.clone(), solutions, nones)
                    && let Some(b_coord) = locate(b, rules, visited.clone(), solutions, nones)
                {
                    Some(((a_coord.0 + b_coord.0) / 2, (a_coord.1 + b_coord.1) / 2))
                } else {
                    None
                }
            }
            Expr::Extend(end, mid) => {
                if let Some(end_coord) = locate(end, rules, visited.clone(), solutions, nones)
                    && let Some(mid_coord) = locate(mid, rules, visited.clone(), solutions, nones)
                {
                    Some((2 * mid_coord.0 - end_coord.0, 2 * mid_coord.1 - end_coord.1))
                } else {
                    None
                }
            }
            Expr::Location(coord) => {
                // //println!("{space}_______LOC_____SOLU_______{coord:?}___");
                Some(*coord)
            }
        };
        if let Some(coord) = solution {
            // //println!("{space}SOLUTION {left} {solution:?}");
            //if left == &"X" {
            //    println!("???????????????????????????????????????????????????????????????");
            //}
            solutions.insert(left, Some(coord));
            return solution;
        }

        // See if expression is used by another location that might resolve since it's a dead end.
        for (left, _) in rules.iter().filter(|r| r.1 == *right && r.0 != *left) {
            //println!("{space}REV: {left:?} => {right:?}");
            if let Some(solution) = locate(left, rules, visited.clone(), solutions, nones) {
                //if left == &"X" {
                //    println!("???????????????????????????????????????????????????????????????");
                //}
                solutions.insert(left, Some(solution));
                return Some(solution);
            }
        }
    }
    // //println!("{space}{}-__-NONE-__- for {target}", visited.len());
    nones
        .entry(visited.len())
        .and_modify(|x| x.push(target))
        .or_insert(vec![target]);
    solutions.insert(target, None);
    None
}

fn parse_input(input: &'static str) -> Rules {
    input.lines().fold(HashSet::new(), |mut rules, line| {
        let (var, op) = line.split_once(" is ").unwrap();
        let r_expr = if let Some((delta, from)) = op.split_once(" from ") {
            let (dx, dy) = delta.split_once(',').unwrap();
            vec![
                (
                    var,
                    Expr::Translate((dx.parse().unwrap(), dy.parse().unwrap()), from),
                ),
                (
                    from,
                    Expr::Translate(
                        (-dx.parse::<isize>().unwrap(), -dy.parse::<isize>().unwrap()),
                        var,
                    ),
                ),
            ]
        } else if let Some(op) = op.strip_prefix("between ") {
            let (left, right) = op.split_once(" and ").unwrap();
            vec![
                (var, Expr::Between(left, right)),
                (left, Expr::Extend(right, var)),
                (right, Expr::Extend(left, var)),
            ]
        } else if let Some(op) = op.strip_prefix("at ") {
            let (x, y) = op.split_once(',').unwrap();
            vec![(
                var,
                Expr::Location((x.parse().unwrap(), y.parse().unwrap())),
            )]
        } else {
            unreachable!()
        };
        for (var, rule) in r_expr {
            rules.insert((var, rule));
        }
        rules
    })
}

#[derive(Debug, Clone, Eq, Copy, Ord, PartialOrd)]
enum Expr {
    Translate(Coordinate, Symbol),
    Between(Symbol, Symbol),
    Extend(Symbol, Symbol),
    Location(Coordinate),
    Alias(Symbol),
}

impl Hash for Expr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        if let Self::Between(a, b) = self {
            let mut ab = [a, b];
            ab.sort();
            ab.hash(state);
        } else {
            core::mem::discriminant(self).hash(state);
        }
    }
}

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Translate(l0, l1), Self::Translate(r0, r1)) => l0 == r0 && l1 == r1,
            (Self::Between(l0, l1), Self::Between(r0, r1)) => {
                (l0 == r0 && l1 == r1) || (l0 == r1 && l1 == r0)
            }
            (Self::Location(l0), Self::Location(r0)) => l0 == r0,
            (Self::Extend(l0, l1), Self::Extend(r0, r1)) => l0 == r0 && l1 == r1,
            (Self::Alias(l0), Self::Alias(r0)) => l0 == r0,
            _ => false,
        }
    }
}
