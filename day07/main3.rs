use std::collections::{HashMap, HashSet};

type Symbol = &'static str;
type Coordinate = (isize, isize);
type Rules = HashSet<(Symbol, Expr)>;

fn main() {
    let input = include_str!("input.txt");
    let mut rules = parse_input(input);
    //println!("{rules:?}");

    println!("start rules count: {}", rules.len());
    let rules_clone = rules.clone();
    fill_translations(&mut rules, &rules_clone);
    println!("after fill_translations rules count: {}", rules.len());
    fill_betweens(&mut rules);
    println!("after fill_betweens rules count: {}", rules.len());
    let new_rules = find_tunnels(&mut rules);
    println!("after find_tunnels rules count: {}", rules.len());

    fill_translations(&mut rules, &new_rules);
    println!("after fill_translations rules count: {}", rules.len());
    fill_betweens(&mut rules);
    println!("after fill_betweens rules count: {}", rules.len());
    let new_rules = find_tunnels(&mut rules);
    println!("after find_tunnels rules count: {}", rules.len());

    /*
    let mut prior_len = rules.len();
    loop {
        println!("start rules count: {}", rules.len());
        fill_translations(&mut rules);
        println!("after fill_translations rules count: {}", rules.len());
        fill_betweens(&mut rules);
        println!("after fill_betweens rules count: {}", rules.len());
        find_tunnels(&mut rules);
        println!("after find_tunnels rules count: {}", rules.len());
        if rules.len() == prior_len {
            break;
        }
        prior_len = rules.len();
    }
    */

    //let to_solve = "SHOVEL";
    let to_solve = "X";

    let mut solutions = HashMap::new();
    if let Some(solution) = locate(to_solve, &rules, Vec::new(), &mut solutions) {
        println!("Solved! {solution:?}");
    } else {
        println!("PPPPPPPPPOOOOOOOOOOOOOOPPPPPPPPPPPPPPPPPP!");
    }
    //println!("{solutions:?}");
    println!(
        "solved: {}",
        solutions
            .iter()
            .filter(|x| (*(x.1)).is_some())
            .collect::<Vec<_>>()
            .len()
    );

    /*
    for ((s, _)) in solutions.iter().filter(|(_, o)| o.is_none()) {
        println!("{s}");
    }
    */
}

fn find_tunnels(rules: &mut Rules) -> HashSet<(Symbol, Expr)> {
    let mut new_rules = HashSet::new();

    let trans: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
        .copied()
        .collect();
    let extends: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Extend(_, _)))
        .copied()
        .collect();
    let betweens: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Between(_, _)))
        .copied()
        .collect();

    for a in 0..trans.len() - 1 {
        for b in a + 1..trans.len() {
            let ((ato, Expr::Translate((ax, ay), afrom)), (bto, Expr::Translate((bx, by), bfrom))) =
                (trans[a], trans[b])
            else {
                panic!()
            };

            let btwstraight1 = Expr::Between(afrom, bfrom);
            let btwstraight2 = Expr::Between(ato, bto);
            let btwcross1 = Expr::Between(afrom, bto);
            let btwcross2 = Expr::Between(ato, bfrom);
            if let Some((mid1, _)) = betweens.iter().find(|(_, exp)| *exp == btwstraight1)
                && let Some((mid2, _)) = betweens.iter().find(|(_, exp)| *exp == btwstraight2)
            {
                //println!(
                //    "______________________________STRAIGHT_____________________________________"
                //);
                if (ax - bx) % 2 == 0 && (ay - by) % 2 == 0 {
                    let x = ax + (ax - bx) / 2;
                    let y = ay + (ay - by) / 2;
                    rules.insert((mid1, Expr::Translate((x, y), mid2)));
                    rules.insert((mid2, Expr::Translate((-x, -y), mid1)));
                    new_rules.insert((*mid1, Expr::Translate((x, y), mid2)));
                    new_rules.insert((*mid2, Expr::Translate((-x, -y), mid1)));
                }
            }
            if let Some((mid1, _)) = betweens.iter().find(|(_, exp)| *exp == btwcross1)
                && let Some((mid2, _)) = betweens.iter().find(|(_, exp)| *exp == btwcross2)
            {
                //println!(
                //    "______________________________CROSS_____________________________________"
                //);
                if (ax - bx) % 2 == 0 && (ay - by) % 2 == 0 {
                    let x = ax + (ax - bx) / 2;
                    let y = ay + (ay - by) / 2;
                    rules.insert((mid1, Expr::Translate((1, 1), mid2)));
                    rules.insert((mid2, Expr::Translate((-1, -1), mid1)));
                    new_rules.insert((*mid1, Expr::Translate((1, 1), mid2)));
                    new_rules.insert((*mid2, Expr::Translate((-1, -1), mid1)));
                }
            }

            /*
            if (ax, ay) == (bx, by)
                && let Some((e1, Expr::Extend(l1, mid1))) = extends
                    .iter()
                    .find(|x| x.0 == afrom && matches!(x.1, Expr::Extend(bfrom, _)))
                && let Some((e2, Expr::Extend(l2, mid2))) = extends
                    .iter()
                    .find(|x| x.0 == ato && matches!(x.1, Expr::Extend(bto, _)))
            {
                rules.insert((mid1, Expr::Translate((ax, ay), mid2)));
                rules.insert((mid2, Expr::Translate((-ax, -ay), mid1)));
                //println!(
                //    "___________________________!!__{e1}__{e2}__{l1}__{mid1}__{l2}__{mid2}_____"
                //);
            }
            */
        }
    }
    new_rules
}

fn fill_betweens(rules: &mut Rules) {
    let trans: Vec<(Symbol, Expr)> = rules
        .iter()
        .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
        .copied()
        .collect();
    for a in 0..trans.len() - 1 {
        for b in a + 1..trans.len() {
            let ((ato, Expr::Translate((ax, ay), afrom)), (bto, Expr::Translate((bx, by), bfrom))) =
                (trans[a], trans[b])
            else {
                panic!()
            };
            if afrom == bto && ato != bfrom && (ax, ay) == (bx, by) {
                rules.insert((afrom, Expr::Between(ato, bfrom)));
                rules.insert((ato, Expr::Extend(bfrom, afrom)));
                rules.insert((bfrom, Expr::Extend(ato, afrom)));
            }
            if bfrom == ato && bto != afrom && (ax, ay) == (bx, by) {
                rules.insert((bfrom, Expr::Between(bto, afrom)));
                rules.insert((bto, Expr::Extend(afrom, bfrom)));
                rules.insert((afrom, Expr::Extend(bto, bfrom)));
            }
        }
    }
}

fn fill_translations(rules: &mut Rules, new_rules: &Rules) {
    let mut prior_len = rules.len();
    loop {
        let trans0: Vec<(Symbol, Expr)> = new_rules
            .iter()
            .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
            .copied()
            .collect();
        let trans: Vec<(Symbol, Expr)> = rules
            .iter()
            .filter(|(_, o)| matches!(o, Expr::Translate(_, _)))
            .copied()
            .collect();

        println!("trans0.len: {}, trans.len: {}", trans0.len(), trans.len());

        for a in 0..trans0.len() - 1 {
            for b in a + 1..trans.len() {
                let (
                    (ato, Expr::Translate((ax, ay), afrom)),
                    (bto, Expr::Translate((bx, by), bfrom)),
                ) = (trans0[a], trans[b])
                else {
                    panic!()
                };
                if afrom == bto && ato != bfrom {
                    rules.insert((ato, Expr::Translate((ax + bx, ay + by), bfrom)));
                    rules.insert((bfrom, Expr::Translate((-(ax + bx), -(ay + by)), ato)));

                    /*
                    println!("{:?}", (ato, Expr::Translate((ax + bx, ay + by), bfrom)));
                    println!(
                        "{:?}",
                        (bfrom, Expr::Translate((-(ax + bx), -(ay + by)), ato))
                    );
                    */
                }
                if bfrom == ato && bto != afrom {
                    rules.insert((bto, Expr::Translate((ax + bx, ay + by), afrom)));
                    rules.insert((afrom, Expr::Translate((-(ax + bx), -(ay + by)), bto)));
                }
            }
        }

        let new_len = rules.len();
        println!(
            "----trans len in fill_translations: {}",
            new_len - prior_len
        );
        if new_len == prior_len {
            break;
        }
        prior_len = new_len;
    }
}

fn locate(
    target: Symbol,
    rules: &Rules,
    mut visited: Vec<Symbol>,
    solutions: &mut HashMap<Symbol, Option<Coordinate>>,
) -> Option<Coordinate> {
    if let Some(solution) = solutions.get(target) {
        return *solution;
    }
    let mut space = String::new();
    for _ in 0..visited.len() {
        space.push(' ');
        space.push(' ');
    }
    if visited.contains(&target) {
        //println!("{space}VISITED: {target}");
        return None;
    }
    visited.push(target);

    for (left, right) in rules.iter().filter(|r| r.0 == target) {
        //println!("{space}FWD: {left:?} => {right:?}");
        let solution = match right {
            Expr::Translate(delta, from) => locate(from, rules, visited.clone(), solutions)
                .map(|from| (delta.0 + from.0, delta.1 + from.1)),
            Expr::Between(a, b) => {
                if let Some(a_coord) = locate(a, rules, visited.clone(), solutions)
                    && let Some(b_coord) = locate(b, rules, visited.clone(), solutions)
                {
                    Some(((a_coord.0 + b_coord.0) / 2, (a_coord.1 + b_coord.1) / 2))
                } else {
                    None
                }
            }
            Expr::Extend(end, mid) => {
                if let Some(end_coord) = locate(end, rules, visited.clone(), solutions)
                    && let Some(mid_coord) = locate(mid, rules, visited.clone(), solutions)
                {
                    Some((2 * mid_coord.0 - end_coord.0, 2 * mid_coord.1 - end_coord.1))
                } else {
                    None
                }
            }
            Expr::Location(coord) => {
                //println!("{space}_______LOC_____SOLU_______{coord:?}___");
                Some(*coord)
            } //Expr::Var(sym) => locate(sym, rules),
        };
        if let Some(coord) = solution {
            //println!("{space}SOLUTION {solution:?}");
            if left == &"X" {
                println!("???????????????????????????????????????????????????????????????");
            }
            solutions.insert(left, Some(coord));
            return solution;
        }
        for (left, right) in rules.iter().filter(|r| r.1 == *right && r.0 != *left) {
            //println!("{space}REV: {left:?} => {right:?}");
            if let Some(solution) = locate(left, rules, visited.clone(), solutions) {
                if left == &"X" {
                    println!("???????????????????????????????????????????????????????????????");
                }
                solutions.insert(left, Some(solution));
                return Some(solution);
            }
        }
    }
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
            unreachable!(">>{var}<< >>{op}<<")
        };
        for (var, rule) in r_expr {
            rules.insert((var, rule));
        }
        rules
    })
}

#[derive(Debug, Clone, Eq, Copy)]
enum Expr {
    Translate(Coordinate, Symbol),
    Between(Symbol, Symbol),
    Extend(Symbol, Symbol),
    Location(Coordinate),
    //Var(Symbol),
}

impl std::hash::Hash for Expr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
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
            //(Self::Var(l0), Self::Var(r0)) => l0 == r0,
            _ => false,
        }
    }
}
