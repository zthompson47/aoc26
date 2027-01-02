use std::collections::{HashMap, HashSet};

use aoc23::{Direction, Grid, Position};
use grid_derive::Grid;

use Direction::*;
use Tile::*;

fn main() {
    let input = include_str!("input.txt");
    //let input = include_str!("test.txt");
    let mut grid = Grid::<Tile>::from(input);

    repair_obvious_traces(&mut grid);
    println!("Part 1: {}", score(&grid));

    fill_grid(&mut grid);
    println!("Part 2: {}", score(&grid));
}

fn update_prefills(grid: &mut Grid<Tile>) {
    let mut unfilled = grid.count_cells(Damaged);
    //println!("{grid}");
    loop {
        println!("start\n\n{grid}\n\n");
        block_adjacent_loops(grid);
        println!("after block_adjacent_loops\n\n{grid}\n\n");
        repair_obvious_traces(grid);
        println!("after repair_obvious_traces\n\n{grid}\n\n");
        if grid.count_cells(Damaged) == unfilled {
            break;
        }
        unfilled = grid.count_cells(Damaged);
    }
    //println!("after fill_grid\n\n{grid}\n\nafter_FIL_GR");
}

fn fill_grid(grid: &mut Grid<Tile>) {
    //println!("{grid}");
    update_prefills(grid);
    //return;

    // 8634673106 is too low...
    // 8636768237 is too hight...

    /*
    *grid.cell_mut(Position::new(0, 28)) = Damaged;

    let unfilled = grid.count_cells(Damaged);
    //println!("BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB");
    let start = Position::new(0, 28);
    let visited = follow_path(start, E, grid).2;

    for v in visited {
        println!("({},{})", v.r, v.c);
        *grid.cell_mut(v) = Damaged;
    }
    */
    println!("{grid}");

    //return;

    // Search for the loop.
    println!("unfilled: {}", grid.count_cells(Damaged));
    let Some(start) = grid.find(Damaged) else {
        return;
    };
    //println!("-_______________start: {start:?}");

    // Figure out which direction to start searching in (damaged tile with entry point).
    let from = find_start(grid);
    println!("------?????????----->> {from:?}");
    //println!("{grid}");

    let unfilled = grid.count_cells(Damaged);
    println!("Start: {start}, unfilled: {unfilled}\n");
    if let Some(solution) = find_loop(
        start,
        // Assume we start from the west since both test & real puzzle inputs have connections
        // from the west to the first damaged tile.
        //start.step(W, grid).unwrap(),
        from,
        unfilled,
        grid,
        HashMap::new(),
        vec![],
    ) {
        for (position, tile) in solution {
            *grid.cell_mut(position) = tile;
        }
        println!("Solved:\n{grid}\n");
    }
}

fn find_start(grid: &Grid<Tile>) -> Position {
    for r in 0..grid.dim().r {
        for c in 0..grid.dim().c {
            let pos = Position::new(r, c);
            if *grid.cell(pos) == Damaged {
                for dir in Direction::all() {
                    if let Some(from_pos) = pos.step(dir, grid) {
                        match grid.cell(from_pos) {
                            Obstruction => {}
                            Damaged => {}
                            Vertical => {
                                if dir == N || dir == S {
                                    return from_pos;
                                }
                            }
                            Horizontal => {
                                if dir == W || dir == E {
                                    return from_pos;
                                }
                            }
                            TopLeft => {
                                if dir == N || dir == W {
                                    return from_pos;
                                }
                            }
                            TopRight => {
                                if dir == N || dir == E {
                                    return from_pos;
                                }
                            }
                            BottomLeft => {
                                if dir == W || dir == S {
                                    return from_pos;
                                }
                            }
                            BottomRight => {
                                if dir == E || dir == S {
                                    return from_pos;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    unreachable!()
}

fn repair_obvious_traces(grid: &mut Grid<Tile>) {
    loop {
        let mut updated = false;
        grid.visit(|adjacent, cell| {
            //if *cell == Obstruction {
            if *cell != Damaged {
                return;
            }
            let mut connections = vec![];
            for (direction, tile) in adjacent {
                if match direction {
                    N => [Damaged, Vertical, TopLeft, TopRight],
                    E => [Damaged, Horizontal, TopRight, BottomRight],
                    S => [Damaged, Vertical, BottomLeft, BottomRight],
                    W => [Damaged, Horizontal, TopLeft, BottomLeft],
                }
                .contains(&tile)
                {
                    connections.push((direction, tile));
                }
            }
            if connections.len() != 2 {
                connections.retain(|(_, tile)| *tile != Damaged);
            }
            if connections.len() == 2 {
                let mut c = [connections[0].0, connections[1].0];
                c.sort();
                let prior_cell = *cell;
                *cell = if c == [N, S] {
                    Vertical
                } else if c == [N, E] {
                    BottomLeft
                } else if c == [E, S] {
                    TopLeft
                } else if c == [S, W] {
                    TopRight
                } else if c == [N, W] {
                    BottomRight
                } else if c == [E, W] {
                    Horizontal
                } else {
                    unreachable!()
                };
                if prior_cell != *cell {
                    updated = true;
                }
            }
        });
        //println!("\n{grid}");
        if !updated {
            break;
        }
    }
}

fn follow_path(
    start: Position,
    mut direction: Direction,
    grid: &Grid<Tile>,
) -> (Position, Position, Vec<Position>) {
    let mut from = start;
    let mut visited = Vec::new();
    if let Some(mut cur_pos) = start.step(direction, grid) {
        let mut cur_cell = grid.cell(cur_pos);
        //println!("first: start: {start:?}, direction: {direction:?}, cur_cell: {cur_cell:?}");
        while ![Damaged, Obstruction].contains(cur_cell) {
            visited.push(cur_pos);
            //println!("__ {direction:?} {cur_pos:?} {cur_cell:?}");
            //println!("??POS?? {cur_pos:?}");
            direction = match grid.cell(cur_pos) {
                Obstruction => unreachable!(),
                Damaged => unreachable!(),
                Vertical => match direction {
                    N => N,
                    S => S,
                    _ => return (from, cur_pos, visited),
                },
                Horizontal => match direction {
                    E => E,
                    W => W,
                    _ => return (from, cur_pos, visited),
                },
                TopLeft => match direction {
                    N => E,
                    W => S,
                    _ => return (from, cur_pos, visited),
                },
                TopRight => match direction {
                    N => W,
                    E => S,
                    _ => return (from, cur_pos, visited),
                },
                BottomLeft => match direction {
                    W => N,
                    S => E,
                    _ => return (from, cur_pos, visited),
                },
                BottomRight => match direction {
                    E => N,
                    S => W,
                    _ => return (from, cur_pos, visited),
                },
            };
            from = cur_pos;
            cur_pos = cur_pos.step(direction, grid).unwrap();
            cur_cell = grid.cell(cur_pos);
        }
        return (from, cur_pos, visited);
    }
    (from, start, visited)
}

fn block_adjacent_loops(grid: &mut Grid<Tile>) {
    // Find each Damaged cell.
    for r in 0..grid.dim().r {
        for c in 0..grid.dim().c {
            let cur_pos = Position::new(r, c);

            let test = Position::new(7, 6);

            if *grid.cell(cur_pos) == Damaged {
                // Horizontal pairs.
                if let Some(east) = cur_pos.step(E, grid)
                    && *grid.cell(east) == Damaged
                    && let west = cur_pos.step(W, grid)
                    && (west.is_none() || *grid.cell(west.unwrap()) != Damaged)
                {
                    if cur_pos == test {
                        println!("____>> Horizontal E");
                    }
                    if follow_path(cur_pos, N, grid).1 == east {
                        if let Some(w_pos) = west
                            && [TopLeft, BottomLeft, Horizontal].contains(grid.cell(w_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 0");
                            }
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 1");
                            }
                            *grid.cell_mut(cur_pos) = Vertical;
                        }
                    }
                    if follow_path(cur_pos, S, grid).1 == east {
                        if let Some(w_pos) = west
                            && [TopLeft, BottomLeft, Horizontal].contains(grid.cell(w_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 2");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 3");
                            }
                            *grid.cell_mut(cur_pos) = Vertical;
                        }
                    }
                    if follow_path(cur_pos, W, grid).1 == east {
                        //---------
                        /*
                        if cur_pos.step(N, grid).is_none() {
                            if cur_pos == test {
                                println!("____>> Horizontal 4");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else if let Some(north) = cur_pos.step(N, grid)
                            && [Horizontal, BottomRight, BottomLeft, Obstruction]
                                .contains(grid.cell(north))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 5");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        }
                        if cur_pos.step(S, grid).is_none() {
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Horizontal, TopRight, TopLeft, Obstruction]
                                .contains(grid.cell(south))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 6");
                            }
                            *grid.cell_mut(cur_pos) = BottomRight;
                        }
                        */
                        //---------
                        /*
                        if let Some(north) = cur_pos.step(N, grid)
                            && [Vertical, TopRight, TopLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Vertical, BottomRight, BottomLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = TopRight;
                        }
                        */
                        if let Some(north) = cur_pos.step(N, grid)
                            && [Vertical, TopRight, TopLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else if let Some(north) = cur_pos.step(N, grid)
                            && [Horizontal, BottomRight, BottomLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Vertical, BottomRight, BottomLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Horizontal, TopRight, TopLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = BottomRight;
                        }
                        //---------
                    }
                }
                if let Some(west) = cur_pos.step(W, grid)
                    && *grid.cell(west) == Damaged
                    && let east = cur_pos.step(E, grid)
                    && (east.is_none() || *grid.cell(east.unwrap()) != Damaged)
                {
                    if cur_pos == test {
                        println!("____>> Horizontal W");
                    }
                    if follow_path(cur_pos, N, grid).1 == west {
                        if let Some(e_pos) = east
                            && [TopRight, BottomRight, Horizontal].contains(grid.cell(e_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 7");
                            }
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 8");
                            }
                            *grid.cell_mut(cur_pos) = Vertical;
                        }
                    }

                    if follow_path(cur_pos, S, grid).1 == west {
                        if let Some(e_pos) = east
                            && [TopRight, BottomRight, Horizontal].contains(grid.cell(e_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 9");
                            }
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 10");
                            }
                            *grid.cell_mut(cur_pos) = Vertical;
                        }
                    }
                    if follow_path(cur_pos, E, grid).1 == west {
                        //---------
                        /*
                        if cur_pos.step(N, grid).is_none() {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else if let Some(north) = cur_pos.step(N, grid)
                            && [Horizontal, BottomRight, BottomLeft, Obstruction]
                                .contains(grid.cell(north))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 11");
                            }
                            *grid.cell_mut(cur_pos) = TopLeft;
                        }
                        if cur_pos.step(S, grid).is_none() {
                            if cur_pos == test {
                                println!("____>> Horizontal 12");
                            }
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Horizontal, TopRight, TopLeft, Obstruction]
                                .contains(grid.cell(south))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 13");
                            }
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        }
                        */
                        //---------
                        if let Some(north) = cur_pos.step(N, grid)
                            && [Vertical, TopRight, TopLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else if let Some(north) = cur_pos.step(N, grid)
                            && [Horizontal, BottomRight, BottomLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Vertical, BottomRight, BottomLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Horizontal, TopRight, TopLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        }
                        /*
                        if let Some(north) = cur_pos.step(N, grid)
                            && [Vertical, TopRight, TopLeft].contains(grid.cell(north))
                        {
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else if let Some(south) = cur_pos.step(S, grid)
                            && [Vertical, BottomRight, BottomLeft].contains(grid.cell(south))
                        {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        }
                        */
                        //---------
                    }
                }
                // Vertical pair.
                if let Some(south) = cur_pos.step(S, grid)
                    && *grid.cell(south) == Damaged
                    && let north = cur_pos.step(N, grid)
                    && (north.is_none() || *grid.cell(north.unwrap()) != Damaged)
                {
                    if cur_pos == test {
                        println!("____>> Vertical S");
                    }
                    if follow_path(cur_pos, W, grid).1 == south {
                        if let Some(n_pos) = north
                            && [TopLeft, TopRight, Vertical].contains(grid.cell(n_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 14");
                            }
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 15");
                            }
                            *grid.cell_mut(cur_pos) = Horizontal;
                        }
                    }
                    if follow_path(cur_pos, E, grid).1 == south {
                        if let Some(n_pos) = north
                            && [TopLeft, TopRight, Vertical].contains(grid.cell(n_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 16");
                            }
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 17");
                            }
                            *grid.cell_mut(cur_pos) = Horizontal;
                        }
                    }
                    if follow_path(cur_pos, N, grid).1 == south {
                        //---------
                        /*
                        if cur_pos.step(W, grid).is_none() {
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        } else if let Some(west) = cur_pos.step(W, grid)
                            && [Vertical, BottomRight, TopRight, Obstruction]
                                .contains(grid.cell(west))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 18");
                            }
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        }
                        if cur_pos.step(E, grid).is_none() {
                            if cur_pos == test {
                                println!("____>> Horizontal 19");
                            }
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else if let Some(east) = cur_pos.step(E, grid)
                            && [Vertical, BottomLeft, TopLeft, Obstruction]
                                .contains(grid.cell(east))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 20");
                            }
                            *grid.cell_mut(cur_pos) = BottomRight;
                        }
                        */
                        //---------
                        if let Some(west) = cur_pos.step(W, grid)
                            && [Horizontal, BottomLeft, TopLeft].contains(grid.cell(west))
                        {
                            *grid.cell_mut(cur_pos) = BottomRight;
                        } else if let Some(east) = cur_pos.step(E, grid)
                            && [Horizontal, BottomRight, TopRight].contains(grid.cell(east))
                        {
                            *grid.cell_mut(cur_pos) = BottomLeft;
                        }
                        //---------
                    }
                }
                if let Some(north) = cur_pos.step(N, grid)
                    && *grid.cell(north) == Damaged
                    && let south = cur_pos.step(S, grid)
                    && (south.is_none() || *grid.cell(south.unwrap()) != Damaged)
                {
                    if cur_pos == test {
                        println!("____>> Vertical N");
                    }
                    if follow_path(cur_pos, W, grid).1 == north {
                        if let Some(s_pos) = south
                            && [BottomLeft, BottomRight, Vertical].contains(grid.cell(s_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 21");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else {
                            if cur_pos == test {
                                println!("____>> Horizontal 22");
                            }
                            *grid.cell_mut(cur_pos) = Horizontal;
                        }
                    }
                    if follow_path(cur_pos, E, grid).1 == north {
                        if let Some(s_pos) = south
                            && [BottomLeft, BottomRight, Vertical].contains(grid.cell(s_pos))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 23");
                            }
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else {
                            if cur_pos == test {
                                println!(
                                    "____>> Horizontal 24 cur: {cur_pos:?} south: {south:?}, cell_s: {:?}",
                                    grid.cell(south.unwrap())
                                );
                            }
                            *grid.cell_mut(cur_pos) = Horizontal;
                        }
                    }
                    if follow_path(cur_pos, S, grid).1 == north {
                        //---------
                        /*
                        if cur_pos.step(W, grid).is_none() {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        } else if let Some(west) = cur_pos.step(W, grid)
                            && [Vertical, BottomRight, TopRight, Obstruction]
                                .contains(grid.cell(west))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 25");
                            }
                            *grid.cell_mut(cur_pos) = TopLeft;
                        }
                        if cur_pos.step(E, grid).is_none() {
                            if cur_pos == test {
                                println!("____>> Horizontal 26");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else if let Some(east) = cur_pos.step(E, grid)
                            && [Vertical, BottomLeft, TopLeft, Obstruction]
                                .contains(grid.cell(east))
                        {
                            if cur_pos == test {
                                println!("____>> Horizontal 27");
                            }
                            *grid.cell_mut(cur_pos) = TopRight;
                        }
                        */
                        //---------
                        if let Some(west) = cur_pos.step(W, grid)
                            && [Horizontal, TopLeft, BottomLeft].contains(grid.cell(west))
                        {
                            *grid.cell_mut(cur_pos) = TopRight;
                        } else if let Some(east) = cur_pos.step(E, grid)
                            && [Horizontal, TopRight, BottomRight].contains(grid.cell(east))
                        {
                            *grid.cell_mut(cur_pos) = TopLeft;
                        }
                        //---------
                    }
                }
            }
        }
    }
}

fn find_loop(
    start: Position,
    from: Position,
    unfilled: usize,
    grid: &Grid<Tile>,
    visited: HashMap<Position, Tile>,
    visited2: Vec<Position>,
) -> Option<HashMap<Position, Tile>> {
    //println!("{:?}", grid.dim());
    //println!("start: {start}, from: {from:?}, visited: {}", visited.len());

    // End case where all damaged tiles are filled in - solution.
    if visited.len() == unfilled {
        //println!("------------->>>> SOLUTION");
        return Some(visited);
    }

    // Check for loop.
    if visited.contains_key(&start) {
        //println!("==============>>> LOOP!!!!!! at: {}", visited.len());
        return None;
    }

    // Find adjacent tiles and fill in visited tiles.
    let mut adjacent = start.full_adjacent(grid);
    adjacent.iter_mut().for_each(|a| {
        if let Some(tile) = visited.get(&a.position) {
            a.cell = *tile;
        }
    });

    // Extract `from` tile.
    let from = &adjacent
        .extract_if(.., |a| a.position == from)
        .collect::<Vec<_>>()[0];

    //println!("Visit: {start}, from: {from}, visited: {}", visited.len());

    // If this tile is already filled in, follow it to the next tile.
    if let Some(direction) = match grid.cell(start) {
        Obstruction => unreachable!(),
        Damaged => None,
        Vertical => match from.direction {
            N => Some(S),
            S => Some(N),
            _ => unreachable!(),
        },
        Horizontal => match from.direction {
            W => Some(E),
            E => Some(W),
            _ => unreachable!(),
        },
        TopLeft => match from.direction {
            E => Some(S),
            S => Some(E),
            _ => unreachable!(),
        },
        TopRight => match from.direction {
            W => Some(S),
            S => Some(W),
            _ => {
                //for v in &visited2 {
                //    println!("({},{}) {:?}", v.r, v.c, visited[v]);
                //    //*grid.cell_mut(*v) = visited[v];
                //}
                //for k in visited.keys() {
                //    println!(" ({},{})", k.r, k.c);
                //}
                //println!("\n{grid}");
                unreachable!()
            }
        },
        BottomLeft => match from.direction {
            N => Some(E),
            E => Some(N),
            _ => unreachable!(),
        },
        BottomRight => match from.direction {
            N => Some(W),
            W => Some(N),
            _ => unreachable!(),
        },
    } {
        // Short
        //println!("  ---------->> Alread filled - direction: {direction:?}");
        return find_loop(
            start.step(direction, grid).unwrap(),
            start,
            unfilled,
            grid,
            visited,
            visited2,
        );
    }

    // Find possible connections in adjacent tiles.
    adjacent.retain(|a| {
        (match a.direction {
            N => [Damaged, Vertical, TopLeft, TopRight],
            E => [Damaged, Horizontal, TopRight, BottomRight],
            S => [Damaged, Vertical, BottomLeft, BottomRight],
            W => [Damaged, Horizontal, TopLeft, BottomLeft],
        })
        .contains(&a.cell)
    });

    // If there is an undamaged connection then there must only be one, and we must take it.
    let mut undamaged = adjacent.clone();
    undamaged.retain(|u| u.cell != Damaged);
    if undamaged.len() > 1 {
        unreachable!("start: {start:?}, from: {from:?}, {undamaged:?}")
    } else if undamaged.len() == 1 {
        let tile = Tile::from([from.direction, undamaged[0].direction]);
        let mut visited = visited.clone();
        visited.insert(start, tile);
        let mut visited2 = visited2.clone();
        visited2.push(start);

        // Shortcut through existing path to avoid extra recursion.
        let (short_from, short_to, _) = follow_path(start, undamaged[0].direction, grid);
        return find_loop(short_to, short_from, unfilled, grid, visited, visited2);

        /*
        return find_loop(
            undamaged[0].position,
            start,
            unfilled,
            grid,
            visited,
            visited2,
        );
        */
    }

    //for a in &adjacent {
    //    println!("adjacent({}): {a}", visited.len());
    //}

    let a_len = adjacent.len();
    for a in adjacent {
        let len = visited.len();
        //println!("___BEF__{a_len}___adjacent: {a} at {len}");
        let tile = Tile::from([from.direction, a.direction]);
        let mut visited = visited.clone();
        visited.insert(start, tile);
        let mut visited2 = visited2.clone();
        visited2.push(start);
        if let Some(solution) = find_loop(a.position, start, unfilled, grid, visited, visited2) {
            //println!("??????????????????????????????????????????????????????????????????");
            return Some(solution);
        }
        //println!("___AFT__{a_len}___adjacent: {a} at {len}");
    }

    //let mut grid = grid.clone();
    /*
    for v in &visited2 {
        println!("> ({},{}) {:?}", v.r, v.c, visited[v]);
        *grid.cell_mut(*v) = visited[v];
    }
    */
    //println!("({},{})\n{grid}\n", start.r, start.c);
    //unreachable!("ug crash {}", visited.len())
    None
}

fn score(grid: &Grid<Tile>) -> usize {
    let mut score = 0;
    for r in 0..grid.dim().r {
        for c in 0..grid.dim().c {
            let position_factor = 1 + r + c * 1000;
            score += position_factor
                * match grid.cell(Position::new(r, c)) {
                    Obstruction => 0,
                    Damaged => 0,
                    Vertical => 2,
                    Horizontal => 3,
                    TopLeft => 5,
                    TopRight => 7,
                    BottomLeft => 11,
                    BottomRight => 13,
                };
        }
    }
    score
}

#[derive(Debug, Grid, Copy, Clone, PartialEq)]
enum Tile {
    #[symbol = '#']
    Obstruction,
    #[symbol = '.']
    Damaged,
    #[symbol = '|']
    Vertical,
    #[symbol = '-']
    Horizontal,
    #[symbol = 'F']
    TopLeft,
    #[symbol = '7']
    TopRight,
    #[symbol = 'L']
    BottomLeft,
    #[symbol = 'J']
    BottomRight,
}

impl From<[Direction; 2]> for Tile {
    fn from(value: [Direction; 2]) -> Self {
        let mut direction = value;
        direction.sort();
        match direction {
            [N, E] => BottomLeft,
            [N, S] => Vertical,
            [N, W] => BottomRight,
            [E, S] => TopLeft,
            [E, W] => Horizontal,
            [S, W] => TopRight,
            _ => unreachable!(),
        }
    }
}

/*
if let north = cur_pos.step(N, grid)
    && (north.is_none() || *grid.cell(north.unwrap()) != Damaged)
{
    if cur_pos == test {
        println!("____>> Horizontal E - goes W TopRight {cur_pos:?}");
    }
    *grid.cell_mut(cur_pos) = TopRight;
} else {
    if cur_pos == test {
        println!("____>> Horizontal E - goes W BottomRight");
    }
    *grid.cell_mut(cur_pos) = BottomRight;
}
*/

/*
if follow_path(cur_pos, E, grid).1 == west {
    if let north = cur_pos.step(N, grid)
        && (north.is_none() || *grid.cell(north.unwrap()) != Damaged)
    {
        *grid.cell_mut(cur_pos) = TopLeft;
    } else {
        *grid.cell_mut(cur_pos) = BottomLeft;
    }
}
*/

/*
if let west = cur_pos.step(W, grid)
    && (west.is_none() || *grid.cell(west.unwrap()) != Damaged)
{
    *grid.cell_mut(cur_pos) = BottomLeft;
} else {
    *grid.cell_mut(cur_pos) = BottomRight;
}
*/

/*
if let west = cur_pos.step(W, grid)
    && (west.is_none() || *grid.cell(west.unwrap()) != Damaged)
{
    *grid.cell_mut(cur_pos) = TopLeft;
} else {
    *grid.cell_mut(cur_pos) = TopRight;
}
*/
