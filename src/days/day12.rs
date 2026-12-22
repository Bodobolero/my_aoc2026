use std::collections::HashSet;
pub const INPUT: &str = include_str!("../../inputs/day12.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day12_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 12 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 12 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 12 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

// scale:
// resulting cube is approx. 5*2^40 wide and 5*2^40 deep
// we somehow must compute the pathlength for each combination of room types and use that input
// question: does the pattern change with the number of recursions or can we compute the length of the path
// for e.g. one level of recursion or replacement and then just multiply that value
// in the example the path length without recursion is 40
// with recursion it is 19472200
// which is 19472200/40=486.805 so it is a multiple of the simple solution
// the question is how do we determine the multiplier and if this is a solution
// the width of the final map is 9765625 while the width of the initial map is 25 which is a multiplier of 390.625
// which is close but not the same
// somehow the intuition above ignores that we have different room types
// maybe we need to expand each single room once, compute its shortest path and then somehow add all these up by counting
// how often each room expands in the recursion

// todos
// example: n=5, input: n=19
// read in rooms
// determine paths for each room's mundane mode
// pathlength for left->top (LT), LR, LB, TR, TB, BR - value of 0 means no connection
// pathlength for each room's recursive mode expanded once
// L(0-18), T(0-18), R(0-18), B(0-18) which connections exist and how long are they e.g L0-T0, L1-T=,...L18,T0, L0,T1,...

// the question is: does a higher level shortest path only consist of lower level shortest paths or can a lower level
// longer path still be optimal for a higher level?
// let's assume for now we just compute the absolute shortest path

#[derive(Debug)]
pub struct Room<'a> {
    name: u8,
    r: Vec<&'a [u8]>, // recursive mode
    // m: Vec<&'a [u8]>, // mundane mode
    m_path_lengths: (
        Vec<(usize, usize, usize)>,
        Vec<(usize, usize, usize)>,
        Vec<(usize, usize, usize)>,
        Vec<(usize, usize, usize)>,
        Vec<(usize, usize, usize)>,
        Vec<(usize, usize, usize)>,
    ), // LT, LR, LB, TR, TB, BR
}
#[derive(Copy, PartialEq, Clone, Debug)]
pub enum Direction {
    Left,
    Top,
    Right,
    Bottom,
}
const DIRECTIONS: [(i8, i8); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
pub fn shortest_path_one_room_mundane(
    m: &[&[u8]],
    start: (usize, usize),
    end: (usize, usize),
) -> usize {
    // enclose m in #
    let cols = m[0].len();
    let border_row = vec![b'#'; cols + 2];
    let middle_rows = m.iter().map(|row| {
        std::iter::once(&b'#')
            .chain(row.iter())
            .chain(std::iter::once(&b'#'))
            .copied()
            .collect::<Vec<u8>>()
    });
    let mut mutable_m: Vec<Vec<u8>> = std::iter::once(border_row.clone())
        .chain(middle_rows)
        .chain(std::iter::once(border_row))
        .collect();
    let mut distance = 1;
    let mut points: Vec<(usize, usize)> = Vec::new();
    points.push((start.0 + 1, start.1 + 1));
    mutable_m[start.0 + 1][start.1 + 1] = b'#';
    let mut new_points: Vec<(usize, usize)> = Vec::new();
    loop {
        for p in &points {
            for d in DIRECTIONS {
                let new = (
                    (p.0 as i64 + d.0 as i64) as usize,
                    (p.1 as i64 + d.1 as i64) as usize,
                );
                if new == (end.0 + 1, end.1 + 1) {
                    return distance;
                }
                if mutable_m[new.0][new.1] == b'.' {
                    mutable_m[new.0][new.1] = b'#';
                    new_points.push(new);
                }
            }
        }
        if new_points.is_empty() {
            break;
        }
        points.clear();
        points.append(&mut new_points);
        distance += 1;
    }
    0
}

// LT, LR, LB, TR, TB, BR - value of 0 means no connection
pub fn path_lengths_single_room_mundane(
    m: &[&[u8]],
) -> (
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
) {
    let len = m.len();
    let mid = len / 2;
    let (l, t, r, b) = ((mid, 0usize), (0usize, mid), (mid, len - 1), (len - 1, mid));
    (
        {
            let d = shortest_path_one_room_mundane(m, l, t);
            if d > 0 {
                vec![(l.0, t.1, d)]
            } else {
                Vec::new()
            }
        },
        {
            let d = shortest_path_one_room_mundane(m, l, r);
            if d > 0 {
                vec![(l.0, r.0, d)]
            } else {
                Vec::new()
            }
        },
        {
            let d = shortest_path_one_room_mundane(m, l, b);
            if d > 0 {
                vec![(l.0, b.1, d)]
            } else {
                Vec::new()
            }
        },
        {
            let d = shortest_path_one_room_mundane(m, t, r);
            if d > 0 {
                vec![(t.1, r.0, d)]
            } else {
                Vec::new()
            }
        },
        {
            let d = shortest_path_one_room_mundane(m, t, b);
            if d > 0 {
                vec![(t.1, b.1, d)]
            } else {
                Vec::new()
            }
        },
        {
            let d = shortest_path_one_room_mundane(m, b, r);
            if d > 0 {
                vec![(b.1, r.0, d)]
            } else {
                Vec::new()
            }
        },
    )
}

// index of an entry side into the per-side distance arrays
fn side(d: Direction) -> usize {
    match d {
        Direction::Left => 0,
        Direction::Top => 1,
        Direction::Right => 2,
        Direction::Bottom => 3,
    }
}

pub fn shortest_path_recursive(
    room: &Room,
    start: (Direction, usize, usize),
    end: (Direction, usize, usize),
    room_by_name: &[usize; 128],
    all_rooms: &[Room],
    child_room_len: usize,
) -> usize {
    let dim = room.r.len();
    let mut points: Vec<(Direction, usize, usize)> = Vec::new();
    let mut new_points: Vec<(Direction, usize, usize)> = Vec::new();
    points.push(start);
    // distance per quadrant and per entry side: distances[row][col][side(entry)]
    let mut distances: Vec<Vec<[usize; 4]>> = vec![vec![[usize::MAX; 4]; dim]; dim];
    distances[start.1 / child_room_len][start.2 / child_room_len][side(start.0)] = 0;
    let r_pos_end = (end.1 / child_room_len, end.2 / child_room_len);
    let p_in_end = (end.1 % child_room_len, end.2 % child_room_len);
    let mut result = usize::MAX;
    loop {
        for p in &points {
            let r_pos = (p.1 / child_room_len, p.2 / child_room_len);
            let current_room = &all_rooms[room_by_name[room.r[r_pos.0][r_pos.1] as usize]];
            let p_in_room = (p.1 % child_room_len, p.2 % child_room_len);
            // arrival distance of this point (its own entry side, not the quadrant's best)
            let here = distances[r_pos.0][r_pos.1][side(p.0)];
            if r_pos == r_pos_end {
                // we are in the target quadrant
                // check if within target quadrant we have a connection from its p to end
                // println!(
                //     "we are in the target quadrant p: {:?}, target: {:?}",
                //     p, end
                // );
                // LT, LR, LB, TR, TB, BR
                match (p.0, end.0) {
                    (Direction::Left, Direction::Top) => {
                        for path in &current_room.m_path_lengths.0 {
                            if path.0 == p_in_room.0 && path.1 == p_in_end.1 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Top, Direction::Left) => {
                        for path in &current_room.m_path_lengths.0 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Left, Direction::Right) => {
                        for path in &current_room.m_path_lengths.1 {
                            if path.0 == p_in_room.0 && path.1 == p_in_end.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Right, Direction::Left) => {
                        for path in &current_room.m_path_lengths.1 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Left, Direction::Bottom) => {
                        for path in &current_room.m_path_lengths.2 {
                            if path.0 == p_in_room.0 && path.1 == p_in_end.1 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Bottom, Direction::Left) => {
                        for path in &current_room.m_path_lengths.2 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Top, Direction::Right) => {
                        for path in &current_room.m_path_lengths.3 {
                            if path.0 == p_in_room.1 && path.1 == p_in_end.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Right, Direction::Top) => {
                        for path in &current_room.m_path_lengths.3 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Top, Direction::Bottom) => {
                        for path in &current_room.m_path_lengths.4 {
                            if path.0 == p_in_room.1 && path.1 == p_in_end.1 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Bottom, Direction::Top) => {
                        for path in &current_room.m_path_lengths.4 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.1 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Bottom, Direction::Right) => {
                        for path in &current_room.m_path_lengths.5 {
                            if path.0 == p_in_room.1 && path.1 == p_in_end.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (Direction::Right, Direction::Bottom) => {
                        for path in &current_room.m_path_lengths.5 {
                            if path.0 == p_in_end.1 && path.1 == p_in_room.0 {
                                result = result.min(here + path.2);
                            }
                        }
                    }
                    (_, _) => {
                        panic!("not expected");
                    }
                }
                // if result != usize::MAX {
                //     println!(
                //         "We found a path from {:?} to {:?} with length {}",
                //         start, end, result
                //     );
                // }
            }

            // LT, LR, LB, TR, TB, BR
            // left
            if p.0 != Direction::Left && r_pos.1 > 0 {
                let next_room = &all_rooms[room_by_name[room.r[r_pos.0][r_pos.1 - 1] as usize]];
                // check if next_room is reachable and add distance to current_room's distance
                // find left position and distance in current room
                if let Some((leftpos, distance)) = current_room
                    .m_path_lengths
                    .0
                    .iter()
                    .filter(|(_l, t, _d)| p.0 == Direction::Top && *t == p_in_room.1)
                    .map(|(l, _, d)| (l, d))
                    .chain(
                        current_room
                            .m_path_lengths
                            .1
                            .iter()
                            .filter(|(_l, r, _d)| p.0 == Direction::Right && *r == p_in_room.0)
                            .map(|(l, _, d)| (l, d)),
                    )
                    .chain(
                        current_room
                            .m_path_lengths
                            .2
                            .iter()
                            .filter(|(_l, b, _d)| p.0 == Direction::Bottom && *b == p_in_room.1)
                            .map(|(l, _, d)| (l, d)),
                    )
                    .next()
                {
                    if next_room
                        .m_path_lengths
                        .1
                        .iter()
                        .filter(|(_, r, _)| *r == *leftpos)
                        .chain(
                            next_room
                                .m_path_lengths
                                .3
                                .iter()
                                .filter(|(_, r, _)| *r == *leftpos),
                        )
                        .chain(
                            next_room
                                .m_path_lengths
                                .5
                                .iter()
                                .filter(|(_, r, _)| *r == *leftpos),
                        )
                        .next()
                        .is_some()
                        && here + distance + 1
                            < distances[r_pos.0][r_pos.1 - 1][side(Direction::Right)]
                    {
                        // set distances if smaller than current distance
                        // add next_room to new_points
                        new_points.push((
                            Direction::Right,
                            r_pos.0 * child_room_len + leftpos,
                            (r_pos.1 - 1) * child_room_len + child_room_len - 1, // one to the left of current room's left exit
                        ));
                        distances[r_pos.0][r_pos.1 - 1][side(Direction::Right)] =
                            here + distance + 1;
                    }
                }
                // search L p_in_room.0 in next_room.m_path_lengths R
            }
            // LT, LR, LB, TR, TB, BR
            // top
            if p.0 != Direction::Top && r_pos.0 > 0 {
                let next_room = &all_rooms[room_by_name[room.r[r_pos.0 - 1][r_pos.1] as usize]];
                if let Some((toppos, distance)) = current_room
                    .m_path_lengths
                    .0
                    .iter()
                    .filter(|(l, _t, _d)| p.0 == Direction::Left && *l == p_in_room.0)
                    .map(|(_, t, d)| (t, d))
                    .chain(
                        current_room
                            .m_path_lengths
                            .3
                            .iter()
                            .filter(|(_t, r, _d)| p.0 == Direction::Right && *r == p_in_room.0)
                            .map(|(t, _, d)| (t, d)),
                    )
                    .chain(
                        current_room
                            .m_path_lengths
                            .4
                            .iter()
                            .filter(|(_t, b, _d)| p.0 == Direction::Bottom && *b == p_in_room.1)
                            .map(|(t, _, d)| (t, d)),
                    )
                    .next()
                {
                    // search T p_in_room.0 in next_room.m_path_lengths B
                    if next_room
                        .m_path_lengths
                        .2
                        .iter()
                        .filter(|(_, b, _)| *b == *toppos)
                        .chain(
                            next_room
                                .m_path_lengths
                                .4
                                .iter()
                                .filter(|(_, b, _)| *b == *toppos),
                        )
                        .chain(
                            next_room
                                .m_path_lengths
                                .5
                                .iter()
                                .filter(|(b, _, _)| *b == *toppos),
                        )
                        .next()
                        .is_some()
                        && here + distance + 1
                            < distances[r_pos.0 - 1][r_pos.1][side(Direction::Bottom)]
                    {
                        // set distances if smaller than current distance
                        // add next_room to new_points
                        new_points.push((
                            Direction::Bottom,
                            (r_pos.0 - 1) * child_room_len + child_room_len - 1,
                            (r_pos.1) * child_room_len + toppos, // one to the left of current room's left exit
                        ));
                        distances[r_pos.0 - 1][r_pos.1][side(Direction::Bottom)] =
                            here + distance + 1;
                    }
                }
            }
            // LT, LR, LB, TR, TB, BR
            // right
            if p.0 != Direction::Right && r_pos.1 < dim - 1 {
                let next_room = &all_rooms[room_by_name[room.r[r_pos.0][r_pos.1 + 1] as usize]];
                if let Some((rightpos, distance)) = current_room
                    .m_path_lengths
                    .1
                    .iter()
                    .filter(|(l, _r, _d)| p.0 == Direction::Left && *l == p_in_room.0)
                    .map(|(_, r, d)| (r, d))
                    .chain(
                        current_room
                            .m_path_lengths
                            .3
                            .iter()
                            .filter(|(t, _r, _d)| p.0 == Direction::Top && *t == p_in_room.1)
                            .map(|(_, r, d)| (r, d)),
                    )
                    .chain(
                        current_room
                            .m_path_lengths
                            .5
                            .iter()
                            .filter(|(b, _r, _d)| p.0 == Direction::Bottom && *b == p_in_room.1)
                            .map(|(_, r, d)| (r, d)),
                    )
                    .next()
                {
                    // search R p_in_room.0 in next_room.m_path_lengths L
                    if next_room
                        .m_path_lengths
                        .0
                        .iter()
                        .filter(|(l, _, _)| *l == *rightpos)
                        .chain(
                            next_room
                                .m_path_lengths
                                .1
                                .iter()
                                .filter(|(l, _, _)| *l == *rightpos),
                        )
                        .chain(
                            next_room
                                .m_path_lengths
                                .2
                                .iter()
                                .filter(|(l, _, _)| *l == *rightpos),
                        )
                        .next()
                        .is_some()
                        && here + distance + 1
                            < distances[r_pos.0][r_pos.1 + 1][side(Direction::Left)]
                    {
                        // set distances if smaller than current distance
                        // add next_room to new_points
                        new_points.push((
                            Direction::Left,
                            r_pos.0 * child_room_len + rightpos,
                            (r_pos.1 + 1) * child_room_len, // one to the right of current room's right exit
                        ));
                        distances[r_pos.0][r_pos.1 + 1][side(Direction::Left)] =
                            here + distance + 1;
                    }
                }
            }
            // LT, LR, LB, TR, TB, BR
            // bottom
            if p.0 != Direction::Bottom && r_pos.0 < dim - 1 {
                let next_room = &all_rooms[room_by_name[room.r[r_pos.0 + 1][r_pos.1] as usize]];
                if let Some((bottompos, distance)) = current_room
                    .m_path_lengths
                    .2
                    .iter()
                    .filter(|(l, _, _)| p.0 == Direction::Left && *l == p_in_room.0)
                    .map(|(_, b, d)| (b, d))
                    .chain(
                        current_room
                            .m_path_lengths
                            .4
                            .iter()
                            .filter(|(t, _, _)| p.0 == Direction::Top && *t == p_in_room.1)
                            .map(|(_, b, d)| (b, d)),
                    )
                    .chain(
                        current_room
                            .m_path_lengths
                            .5
                            .iter()
                            .filter(|(_, r, _)| p.0 == Direction::Right && *r == p_in_room.0)
                            .map(|(b, _, d)| (b, d)),
                    )
                    .next()
                {
                    // search B p_in_room.0 in next_room.m_path_lengths T
                    if next_room
                        .m_path_lengths
                        .0
                        .iter()
                        .filter(|(_, t, _)| *t == *bottompos)
                        .chain(
                            next_room
                                .m_path_lengths
                                .3
                                .iter()
                                .filter(|(t, _, _)| *t == *bottompos),
                        )
                        .chain(
                            next_room
                                .m_path_lengths
                                .4
                                .iter()
                                .filter(|(t, _, _)| *t == *bottompos),
                        )
                        .next()
                        .is_some()
                        && here + distance + 1
                            < distances[r_pos.0 + 1][r_pos.1][side(Direction::Top)]
                    {
                        // set distances if smaller than current distance
                        // add next_room to new_points
                        new_points.push((
                            Direction::Top,
                            (r_pos.0 + 1) * child_room_len,
                            (r_pos.1) * child_room_len + bottompos, // one to the left of current room's left exit
                        ));
                        distances[r_pos.0 + 1][r_pos.1][side(Direction::Top)] =
                            here + distance + 1;
                    }
                }
            }
        }
        if new_points.is_empty() {
            break;
        }
        points.clear();
        points.append(&mut new_points);
    }
    result
}

// returns for each combination LT, LR, LB, TR, TB, BR a vector of (index1, index2, shortest_length)
pub fn path_lengths_single_room_recursive(
    room: &Room,
    room_by_name: &[usize; 128],
    all_rooms: &[Room],
    child_room_len: usize,
) -> (
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
    Vec<(usize, usize, usize)>,
) {
    // TODO: len of sub-rooms paths depends on recursion depth!!
    let len = room.r.len(); // assuming precondition mentioned in text: squares
    let mut candidates_left: HashSet<usize> = HashSet::new();
    let mut candidates_right: HashSet<usize> = HashSet::new();
    let mut candidates_top: HashSet<usize> = HashSet::new();
    let mut candidates_bottom: HashSet<usize> = HashSet::new();
    for i in 0..len {
        //LT, LR, LB, TR, TB, BR
        let roomref = &all_rooms[room_by_name[room.r[i][0] as usize]];
        for j in &roomref.m_path_lengths.0 {
            // LT
            candidates_left.insert(i * child_room_len + j.0);
        }
        for j in &roomref.m_path_lengths.1 {
            // LR
            candidates_left.insert(i * child_room_len + j.0);
        }
        for j in &roomref.m_path_lengths.2 {
            // LB
            candidates_left.insert(i * child_room_len + j.0);
        }
    }

    for i in 0..len {
        //LT, LR, LB, TR, TB, BR
        let roomref = &all_rooms[room_by_name[room.r[i][len - 1] as usize]];
        for j in &roomref.m_path_lengths.1 {
            // LR
            candidates_right.insert(i * child_room_len + j.1);
        }
        for j in &roomref.m_path_lengths.3 {
            // TR
            candidates_right.insert(i * child_room_len + j.1);
        }
        for j in &roomref.m_path_lengths.5 {
            //BR
            candidates_right.insert(i * child_room_len + j.1);
        }
    }

    for i in 0..len {
        //LT, LR, LB, TR, TB, BR
        let roomref = &all_rooms[room_by_name[room.r[0][i] as usize]];
        for j in &roomref.m_path_lengths.0 {
            // LT
            candidates_top.insert(i * child_room_len + j.1);
        }
        for j in &roomref.m_path_lengths.3 {
            // TR
            candidates_top.insert(i * child_room_len + j.0);
        }
        for j in &roomref.m_path_lengths.4 {
            // TB
            candidates_top.insert(i * child_room_len + j.0);
        }
    }

    for i in 0..len {
        let roomref = &all_rooms[room_by_name[room.r[len - 1][i] as usize]];
        for j in &roomref.m_path_lengths.2 {
            candidates_bottom.insert(i * child_room_len + j.1);
        }
        for j in &roomref.m_path_lengths.4 {
            candidates_bottom.insert(i * child_room_len + j.1);
        }
        for j in &roomref.m_path_lengths.5 {
            candidates_bottom.insert(i * child_room_len + j.0);
        }
    }

    //LT, LR, LB, TR, TB, BR
    let mut lt: Vec<(usize, usize, usize)> = Vec::new();
    for left in &candidates_left {
        for top in &candidates_top {
            let path = shortest_path_recursive(
                room,
                (Direction::Left, *left, 0),
                (Direction::Top, 0, *top),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                lt.push((*left, *top, path));
            }
        }
    }
    let mut lr: Vec<(usize, usize, usize)> = Vec::new();
    for left in &candidates_left {
        for right in &candidates_right {
            let path = shortest_path_recursive(
                room,
                (Direction::Left, *left, 0),
                (Direction::Right, *right, (child_room_len * len) - 1),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                lr.push((*left, *right, path));
            }
        }
    }
    let mut lb: Vec<(usize, usize, usize)> = Vec::new();
    for left in &candidates_left {
        for bottom in &candidates_bottom {
            let path = shortest_path_recursive(
                room,
                (Direction::Left, *left, 0),
                (Direction::Bottom, (child_room_len * len) - 1, *bottom),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                lb.push((*left, *bottom, path));
            }
        }
    }
    let mut tr: Vec<(usize, usize, usize)> = Vec::new();
    for top in &candidates_top {
        for right in &candidates_right {
            let path = shortest_path_recursive(
                room,
                (Direction::Top, 0, *top),
                (Direction::Right, *right, (child_room_len * len) - 1),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                tr.push((*top, *right, path));
            }
        }
    }
    let mut tb: Vec<(usize, usize, usize)> = Vec::new();
    for top in &candidates_top {
        for bottom in &candidates_bottom {
            let path = shortest_path_recursive(
                room,
                (Direction::Top, 0, *top),
                (Direction::Bottom, (child_room_len * len) - 1, *bottom),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                tb.push((*top, *bottom, path));
            }
        }
    }
    let mut br: Vec<(usize, usize, usize)> = Vec::new();
    for bottom in &candidates_bottom {
        for right in &candidates_right {
            let path = shortest_path_recursive(
                room,
                (Direction::Bottom, (child_room_len * len) - 1, *bottom),
                (Direction::Right, *right, (child_room_len * len) - 1),
                room_by_name,
                all_rooms,
                child_room_len,
            );
            if path < usize::MAX {
                br.push((*bottom, *right, path));
            }
        }
    }
    // //LT, LR, LB, TR, TB, BR
    // println!(
    //     "Room {} has shortest paths  LT {}, LR {}, LB {}, TR {}, TB {}, BR {}",
    //     room.name as char,
    //     lt.len(),
    //     lr.len(),
    //     lb.len(),
    //     tr.len(),
    //     tb.len(),
    //     br.len()
    // );

    (lt, lr, lb, tr, tb, br)
}

pub fn part1(input: &str) -> usize {
    let mut rooms = input
        .split("\n\n\n")
        .map(|roomstr| {
            let mut parts = roomstr.split("\n\n");
            let name = parts.next().unwrap().chars().nth(6).unwrap() as u8;
            let r = parts
                .next()
                .unwrap()
                .lines()
                .map(|line| line.as_bytes())
                .collect::<Vec<&[u8]>>();
            let m = parts
                .next()
                .unwrap()
                .lines()
                .map(|line| line.as_bytes())
                .collect::<Vec<&[u8]>>();
            let m_path_lengths = path_lengths_single_room_mundane(&m);
            println!(
                "Rooms with name {} and m_path_lengths {:?}",
                name as char, m_path_lengths
            );
            Room {
                name,
                r,
                m_path_lengths,
            }
        })
        .collect::<Vec<Room>>();
    let mut room_by_name: [usize; 128] = [0usize; 128];
    for (index, room) in rooms.iter().enumerate() {
        room_by_name[room.name as usize] = index;
    }
    let dim = rooms[0].r[0].len();
    // side length of a child room's coordinate space; mundane rooms are dim wide
    let mut child_room_len = dim;
    // pass 1 = 0 expansions (25 cells wide), so 8 expansions need 9 passes
    for _ in 0..9 {
        // compute the whole level before writing back, so no room sees a half-updated level
        let next_level: Vec<_> = rooms
            .iter()
            .map(|room| {
                path_lengths_single_room_recursive(room, &room_by_name, &rooms, child_room_len)
            })
            .collect();
        for (room, lengths) in rooms.iter_mut().zip(next_level) {
            room.m_path_lengths = lengths;
        }
        child_room_len *= dim;
    }

    let t = rooms
        .iter()
        .find(|room| room.name == b'T')
        .expect("room T not found");
    t.m_path_lengths
        .1
        .iter()
        .map(|&(_, _, d)| d)
        .min()
        .unwrap_or(usize::MAX)
}

pub fn part2(input: &str) -> i64 {
    input
        .lines()
        .map(|line| line.parse::<i64>().unwrap_or(0) * 2)
        .sum()
}
