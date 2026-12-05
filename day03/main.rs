fn main() {
    let grid: Vec<Vec<Cell>> = include_str!("input.txt")
        //include_str!("test1.txt")
        .lines()
        .fold(Vec::new(), |mut acc, line| {
            let mut row = Vec::new();
            for cell in line.chars() {
                row.push(Cell::from(cell));
            }
            acc.push(row);
            acc
        });
    let dim = (grid.len(), grid[0].len());

    // Check diagonal from each cell for possible squares
    let mut squares = 0;
    for (r, row) in grid[0..dim.0 - 1].iter().enumerate() {
        for (c, cell) in row[0..dim.1 - 1].iter().enumerate() {
            if let Cell::Tree = cell {
                let diag = (dim.0 - r).min(dim.1 - c);
                for i in 1..diag {
                    if let Cell::Tree = grid[r + i][c + i]
                        && let Cell::Tree = grid[r][c + i]
                        && let Cell::Tree = grid[r + i][c]
                    {
                        //println!("(r, c) {r}, {c}, i = {i}");
                        squares += 1;
                    }
                }
            }
        }
    }
    //print_grid(&grid);
    println!("Part 1: {squares}");

    squares = 0;
    // Check each tree that could form a square in sequence from top left
    for (rr, row) in grid[0..dim.0 - 1].iter().enumerate() {
        for (cc, cell) in row[0..dim.1 - 1].iter().enumerate() {
            if let Cell::Tree = cell {
                // Check every tree in columns to the right for square (rotated or not)
                for (mut r, row) in grid[rr..].iter().enumerate() {
                    let dr = r;
                    r += rr;
                    for (mut c, cell) in row[cc + 1..].iter().enumerate() {
                        let dc = c + 1;
                        c += cc + 1;
                        if let Cell::Tree = cell {
                            //println!("(rr, cc) {rr}, {cc} : (r, c) {r}, {c} : (dr, dc) {dr}, {dc}");
                            if grid.get(rr + dc).is_some()
                                && grid.get(r + dc).is_some()
                                && cc >= dr
                                && c >= dr
                                && let Cell::Tree = grid[rr + dc][cc - dr]
                                && let Cell::Tree = grid[r + dc][c - dr]
                            {
                                //println!("-- > (rr, cc) {rr}, {cc} : (r, c) {r}, {c}");
                                squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("Part 2: {squares}");
}

#[allow(unused)]
fn print_grid(grid: &[Vec<Cell>]) {
    for row in grid {
        for cell in row {
            print!(
                "{}",
                match cell {
                    Cell::Ground => '.',
                    Cell::Tree => '#',
                }
            );
        }
        println!();
    }
}

#[derive(Debug)]
enum Cell {
    Tree,
    Ground,
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '#' => Cell::Tree,
            '.' => Cell::Ground,
            _ => unreachable!(),
        }
    }
}
