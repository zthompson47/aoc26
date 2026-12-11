use std::collections::{HashMap, HashSet};

fn main() {
    let lights: HashMap<usize, Vec<usize>> =
        include_str!("input.txt")
            .lines()
            .fold(HashMap::new(), |mut acc, line| {
                let (key_id, ids) = line.split_once('-').unwrap();
                let key_id = key_id.parse().unwrap();
                let ids: Vec<usize> = ids.split(',').map(|x| x.parse().unwrap()).collect();
                for id in ids {
                    acc.entry(key_id)
                        .and_modify(|x| x.push(id))
                        .or_insert(vec![id]);
                    acc.entry(id)
                        .and_modify(|x| x.push(key_id))
                        .or_insert(vec![key_id]);
                }
                acc
            });

    // Get distance from corner to center
    let half_side = lights.len().isqrt() / 2;

    // Find a corner: a light that goes to only two other lights
    let (mut corner, mut next_two) = lights
        .iter()
        .map(|x| (*x.0, x.1.clone()))
        .find(|(_, x)| x.len() == 2)
        .unwrap();

    for _ in 0..half_side {
        corner = next_corner(corner, &lights[&next_two[0]], &lights[&next_two[1]]);
        next_two = lights[&corner]
            .iter()
            // Remove two lights that this corner came from
            .filter(|x| !next_two.contains(x))
            .copied()
            .collect();
    }

    println!("Part 1: {}", corner);

    let side_len = lights.len().isqrt() as isize;
    let mut coords: HashMap<(isize, isize), Light> = HashMap::new();
    let mut asdf: Vec<((isize, isize), Light)> = Vec::new();
    let (corner_id, mut open_connections) = lights
        .iter()
        .map(|x| (*x.0, x.1.clone()))
        .find(|(_, x)| x.len() == 2)
        .unwrap();
    let mut cur_light_id = open_connections.pop().unwrap();

    let light = Light {
        id: corner_id,
        connection: open_connections.pop(),
    };
    coords.insert((0, 0), light.clone());

    println!("corner: {corner_id}, coords: {coords:?}, next_light_id: {cur_light_id:?}");
    let mut prev_light_id = corner_id;
    asdf.push(((0, 0), light));
    for x in 1..side_len {
        let mut connections = lights[&cur_light_id].clone();
        connections.retain(|id| *id != prev_light_id);

        if connections.len() == 1 {
            let light = Light {
                id: cur_light_id,
                connection: Some(connections[0]),
            };
            coords.insert((x, 0), light.clone());
            asdf.push(((x, 0), light));
            break;
        }

        assert_eq!(connections.len(), 2);
        let (connection, next_light_id) = if lights[&connections[0]].len() == 4 {
            (connections[0], connections[1])
        } else {
            (connections[1], connections[0])
        };

        let light = Light {
            id: cur_light_id,
            connection: Some(connection),
        };
        coords.insert((x, 0), light.clone());
        asdf.push(((x, 0), light));

        prev_light_id = cur_light_id;
        cur_light_id = next_light_id;

        /*
        let mut next_connections: HashSet<usize> = lights[&cur_light_id.unwrap()].iter().copied().collect();
        next_connections.remove(&prev_light_id);
        let connection = if next_connections.len() == 1 {
            next_connections.iter().last().unwrap()
        } else {

        };
        println!("{cur_light_id:?} next_connection: {next_connections:?}");
        let connection: usize = next_connections
            .iter()
            .find(|x| {
                **x != prev_light_id && (**x as isize == side_len - 1 || lights[x].len() == 4)
            })
            //.find(|x| **x != next_light_id && lights[x].len() <= 3)
            .copied()
            .unwrap();
        println!("connection: {connection}");
        let light = Light {
            id: cur_light_id.unwrap(),
            connection,
        };
        coords.insert((x, 0), light.clone());
        asdf.push(((x, 0), light));
        prev_light_id = cur_light_id.unwrap();
        cur_light_id = Some(connection);
        */
    }
    println!("{asdf:?}, {}", asdf.len());
    println!(
        "Corners: {:?}",
        lights
            .iter()
            .filter(|x| x.1.len() == 2)
            .map(|x| x.0)
            .collect::<Vec<_>>()
    );

    for y in 1..side_len {
        let row: Vec<usize> = (0..side_len)
            .into_iter()
            .map(|x| coords[&(x, y - 1)].connection.unwrap())
            .collect();
        println!("ROW: {row:?}, {}, side_len: {}", row.len(), side_len);
        for x in 0..side_len {
            let light_id = row[x as usize];
            let lower_light_id = &coords[&(x, y - 1)].id;
            println!("  light_id: {light_id}, lower_light_id: {lower_light_id}, x: {x}, y: {y}");
            let connection = lights[&light_id]
                .iter()
                .find(|conn_id| {
                    *conn_id != lower_light_id
                        && (x == 0 || **conn_id != row[x as usize - 1])
                        && (x == side_len - 1 || **conn_id != row[x as usize + 1])
                })
                .copied();
            let light = Light {
                id: light_id,
                connection,
            };
            coords.insert((x, y), light.clone());
            asdf.push(((x, y), light));
        }
    }

    println!("{asdf:?}");
    println!(
        "Corners: {:?}",
        lights
            .iter()
            .filter(|x| x.1.len() == 2)
            .map(|x| x.0)
            .collect::<Vec<_>>()
    );

    println!("middle: {:?}", coords[&(20, 20)]);

    let mut triangle: HashMap<isize, (isize, isize)> = HashMap::new();
    coords
        .iter()
        .filter(|(_, light)| [1usize, 2, 3, 2026].contains(&light.id))
        .for_each(|l| {
            triangle.insert(l.1.id as isize, *l.0);
        });
    let orientation = (triangle[&1], triangle[&2], triangle[&3], triangle[&2026]);
    let orientation_flip = (
        (orientation.0.1, orientation.0.0),
        (orientation.1.1, orientation.1.0),
        (orientation.2.1, orientation.2.0),
        (orientation.3.1, orientation.3.0),
    );

    #[allow(clippy::type_complexity)]
    let mut orientations: Vec<(
        (isize, isize),
        (isize, isize),
        (isize, isize),
        (isize, isize),
    )> = Vec::from([orientation, orientation_flip])
        .into_iter()
        .flat_map(|mut o| {
            let mut result = Vec::from([o]);
            for _ in 0..3 {
                o = (
                    (o.0.1, side_len - o.0.0),
                    (o.1.1, side_len - o.1.0),
                    (o.2.1, side_len - o.2.0),
                    (o.3.1, side_len - o.3.0),
                );
                result.push(o);
            }
            result
        })
        .collect();

    let mut solution = None;
    let target = ((47, 30), (29, 59), (56, 35));
    for or in &orientations {
        let dx = target.0.0 - or.0.0;
        let dy = target.0.1 - or.0.1;
        if dx == target.1.0 - or.1.0
            && dx == target.2.0 - or.2.0
            && dy == target.1.1 - or.1.1
            && dy == target.2.1 - or.2.1
        {
            println!("------> {dx} {dy}, ({}, {})", or.3.0 + dx, or.3.1 + dy);
            solution = Some((or.3.0 + dx, or.3.1 + dy));
            break;
        }
    }

    println!("triangle: {triangle:?}");
    println!("orientation: {orientation:?}");
    println!("orientation_flip: {orientation_flip:?}");
    println!("orientations: {orientations:?}");

    println!("before: {}", orientations.len());
    orientations.dedup();
    println!("after: {}", orientations.len());

    println!("Part 2: {:?}", solution.unwrap());

    // let orientations =

    //println!("side_len: {side_len}, coords.len: {} ({})", asdf.len(), coords.len());

    /*
        let mut lights: HashMap<usize, Light> = lights
            .into_iter()
            .map(|(id, open_connections)| {
                (
                    id,
                    Light {
                        id,
                        coord: None,
                        open_connections,
                    },
                )
            })
            .collect();
        let (_, corner) = lights
            .iter_mut()
            .find(|x| x.1.open_connections.len() == 2)
            .unwrap();

        corner.coord = Some((0, 0));
        let mut y = 0;
        let mut last_light_id = corner.id;
        let mut next_light_id = corner.open_connections.pop().unwrap();
        for x in 1..side_len {
            lights.get_mut(&next_light_id).unwrap().coord = Some((x, y));
            let oc = lights[&next_light_id].open_connections.clone();
            lights.get_mut(&next_light_id).unwrap().open_connections =
                oc.into_iter().filter(|x| *x != last_light_id).collect();

            /*
            next_light_id = if lights[&light.open_connections[0]].open_connections.len() <= 2 {
                light.open_connections[0]
            } else {
                light.open_connections[1]
            }
            */
        }
    */

    //println!("{corner:?}");
}

#[derive(Debug, Clone)]
struct Light {
    id: usize,
    connection: Option<usize>,
}

/// Find the next common light that two other lights are connected to
fn next_corner(from_corner: usize, a: &[usize], b: &[usize]) -> usize {
    for i in a {
        if *i != from_corner && b.contains(i) {
            return *i;
        }
    }
    unreachable!()
}
