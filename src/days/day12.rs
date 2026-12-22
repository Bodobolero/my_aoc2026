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

// the question is: does a higher level shortest path only consist of lower level shortest paths or can a lower level
// longer path still be optimal for a higher level?
// let's assume for now we just compute the absolute shortest path

/// Door pair between two sides: (index on side a, index on side b, in-room length).
type Pair = (usize, usize, usize);
/// doors[a][b] holds every pair between sides a and b, stored in both orders.
type Doors = [[Vec<Pair>; 4]; 4];

#[derive(Debug)]
pub struct Room<'a> {
    name: u8,
    r: Vec<&'a [u8]>, // recursive mode: names of the child rooms
    doors: Doors,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Direction {
    Left,
    Top,
    Right,
    Bottom,
}

impl Direction {
    const ALL: [Direction; 4] = [Direction::Left, Direction::Top, Direction::Right, Direction::Bottom];

    fn index(self) -> usize {
        self as usize
    }

    fn opposite(self) -> Direction {
        match self {
            Direction::Left => Direction::Right,
            Direction::Top => Direction::Bottom,
            Direction::Right => Direction::Left,
            Direction::Bottom => Direction::Top,
        }
    }

    /// step from a cell to the neighbour across this side
    fn delta(self) -> (isize, isize) {
        match self {
            Direction::Left => (0, -1),
            Direction::Top => (-1, 0),
            Direction::Right => (0, 1),
            Direction::Bottom => (1, 0),
        }
    }

    /// local cell of door `idx` on this side of a square room of width `len`
    fn cell(self, idx: usize, len: usize) -> (usize, usize) {
        match self {
            Direction::Left => (idx, 0),
            Direction::Top => (0, idx),
            Direction::Right => (idx, len - 1),
            Direction::Bottom => (len - 1, idx),
        }
    }

    /// door index of a cell along this side: its row for Left/Right, its column for Top/Bottom
    fn along(self, (row, col): (usize, usize)) -> usize {
        match self {
            Direction::Left | Direction::Right => row,
            Direction::Top | Direction::Bottom => col,
        }
    }

    /// whether the room at quadrant (qr, qc) of an n x n grid touches the grid's edge on this side
    fn touches_edge(self, (qr, qc): (usize, usize), n: usize) -> bool {
        match self {
            Direction::Left => qc == 0,
            Direction::Top => qr == 0,
            Direction::Right => qc == n - 1,
            Direction::Bottom => qr == n - 1,
        }
    }
}

fn add_pair(doors: &mut Doors, a: Direction, b: Direction, idx_a: usize, idx_b: usize, len: usize) {
    doors[a.index()][b.index()].push((idx_a, idx_b, len));
    doors[b.index()][a.index()].push((idx_b, idx_a, len));
}

/// whether a room has any door pair on `side` at index `idx`
fn has_door(room: &Room, side: Direction, idx: usize) -> bool {
    room.doors[side.index()].iter().flatten().any(|&(i, _, _)| i == idx)
}

fn shortest_path_one_room_mundane(m: &[&[u8]], start: (usize, usize), end: (usize, usize)) -> usize {
    // pad with a border of walls so neighbours never leave the grid
    let cols = m[0].len();
    let mut grid = vec![vec![b'#'; cols + 2]];
    grid.extend(m.iter().map(|row| {
        std::iter::once(b'#')
            .chain(row.iter().copied())
            .chain(std::iter::once(b'#'))
            .collect::<Vec<u8>>()
    }));
    grid.push(vec![b'#'; cols + 2]);

    let start = (start.0 + 1, start.1 + 1);
    let end = (end.0 + 1, end.1 + 1);
    grid[start.0][start.1] = b'#';
    let mut frontier = vec![start];
    let mut steps = 1;
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (r, c) in frontier {
            for d in Direction::ALL {
                let (dr, dc) = d.delta();
                let (nr, nc) = ((r as isize + dr) as usize, (c as isize + dc) as usize);
                if (nr, nc) == end {
                    return steps;
                }
                if grid[nr][nc] == b'.' {
                    grid[nr][nc] = b'#';
                    next.push((nr, nc));
                }
            }
        }
        frontier = next;
        steps += 1;
    }
    0
}

/// Door pairs of a room in mundane mode: every pair of sides, through the middle door of each side.
fn mundane_doors(m: &[&[u8]]) -> Doors {
    let n = m.len();
    let mid = n / 2;
    let mut doors = Doors::default();
    for (i, &a) in Direction::ALL.iter().enumerate() {
        for &b in &Direction::ALL[i + 1..] {
            let (ca, cb) = (a.cell(mid, n), b.cell(mid, n));
            let d = shortest_path_one_room_mundane(m, ca, cb);
            if d > 0 {
                add_pair(&mut doors, a, b, a.along(ca), b.along(cb), d);
            }
        }
    }
    doors
}

/// Shortest path inside `parent` (an n x n grid of child rooms of side `cl`) from door `start` to door `end`.
/// Breadth-first relaxation over the child rooms; `distances` keeps the best arrival per (child, side).
fn shortest_path(
    parent: &Room,
    rooms: &[Room],
    index: &[usize; 128],
    cl: usize,
    start: (Direction, usize),
    end: (Direction, usize),
) -> Option<usize> {
    let n = parent.r.len();
    let width = n * cl;
    let child_at = |(qr, qc): (usize, usize)| &rooms[index[parent.r[qr][qc] as usize]];

    let (sr, sc) = start.0.cell(start.1, width);
    let end_cell = end.0.cell(end.1, width);
    let end_quadrant = (end_cell.0 / cl, end_cell.1 / cl);
    let end_index = end.0.along((end_cell.0 % cl, end_cell.1 % cl));

    // best arrival per (quadrant, side), stored flat: index = (row * n + col) * 4 + side
    let slot = |(qr, qc): (usize, usize), side: Direction| (qr * n + qc) * 4 + side.index();
    let mut distances = vec![usize::MAX; n * n * 4];
    let start_quadrant = (sr / cl, sc / cl);
    distances[slot(start_quadrant, start.0)] = 0;
    let mut points = vec![(start.0, sr, sc)];
    let mut new_points = Vec::new();
    let mut result = usize::MAX;

    while !points.is_empty() {
        for &(side, r, c) in &points {
            let q = (r / cl, c / cl);
            let child = child_at(q);
            let entry = side.along((r % cl, c % cl));
            let here = distances[slot(q, side)];

            if q == end_quadrant {
                for &(idx_in, idx_out, len) in &child.doors[side.index()][end.0.index()] {
                    if idx_in == entry && idx_out == end_index {
                        result = result.min(here + len);
                    }
                }
            }

            for exit in Direction::ALL.into_iter().filter(|&e| e != side) {
                if exit.touches_edge(q, n) {
                    continue;
                }
                let (dr, dc) = exit.delta();
                let nq = ((q.0 as isize + dr) as usize, (q.1 as isize + dc) as usize);
                let next_room = child_at(nq);
                let entry_side = exit.opposite();
                for &(idx_in, idx_out, len) in &child.doors[side.index()][exit.index()] {
                    if idx_in != entry || !has_door(next_room, entry_side, idx_out) {
                        continue;
                    }
                    // stepping across the door into the neighbour costs one more step
                    let arrival = here + len + 1;
                    if arrival < distances[slot(nq, entry_side)] {
                        distances[slot(nq, entry_side)] = arrival;
                        let (lr, lc) = exit.cell(idx_out, cl);
                        let (er, ec) = (q.0 * cl + lr, q.1 * cl + lc);
                        let next_cell = ((er as isize + dr) as usize, (ec as isize + dc) as usize);
                        new_points.push((entry_side, next_cell.0, next_cell.1));
                    }
                }
            }
        }
        std::mem::swap(&mut points, &mut new_points);
        new_points.clear();
    }
    (result != usize::MAX).then_some(result)
}

/// Door pairs of `parent` in recursive mode, given the door pairs of its children (side length `cl`).
fn path_lengths_single_room_recursive(parent: &Room, rooms: &[Room], index: &[usize; 128], cl: usize) -> Doors {
    let n = parent.r.len();
    // door indices (global along the side) that the children on each side of the parent expose
    let candidates: [Vec<usize>; 4] = Direction::ALL.map(|side| {
        let mut v: Vec<usize> = Vec::new();
        for i in 0..n {
            let (qr, qc) = side.cell(i, n);
            let child = &rooms[index[parent.r[qr][qc] as usize]];
            for pairs in &child.doors[side.index()] {
                v.extend(pairs.iter().map(|&(idx, _, _)| i * cl + idx));
            }
        }
        v.sort_unstable();
        v.dedup();
        v
    });

    let mut doors = Doors::default();
    for (i, &a) in Direction::ALL.iter().enumerate() {
        for &b in &Direction::ALL[i + 1..] {
            for &x in &candidates[a.index()] {
                for &y in &candidates[b.index()] {
                    if let Some(d) = shortest_path(parent, rooms, index, cl, (a, x), (b, y)) {
                        add_pair(&mut doors, a, b, x, y, d);
                    }
                }
            }
        }
    }
    doors
}

fn grid_rows(text: &str) -> Vec<&[u8]> {
    text.lines().map(str::as_bytes).collect()
}

fn parse_room(block: &str) -> Room<'_> {
    let mut parts = block.split("\n\n");
    let name = parts.next().unwrap().as_bytes()[6];
    let r = grid_rows(parts.next().unwrap());
    let m = grid_rows(parts.next().unwrap());
    Room {
        name,
        r,
        doors: mundane_doors(&m),
    }
}

pub fn part1(input: &str) -> usize {
    let mut rooms: Vec<Room> = input.split("\n\n\n").map(parse_room).collect();
    let mut index = [0usize; 128];
    for (i, room) in rooms.iter().enumerate() {
        index[room.name as usize] = i;
    }
    let n = rooms[0].r.len();
    // side length of a child room's coordinate space; mundane rooms are n wide
    let mut child_len = n;
    // pass 1 = 0 expansions (n*n cells wide), so 8 expansions need 9 passes
    for _ in 0..9 {
        // compute the whole level before writing back, so no room sees a half-updated level
        let next_level: Vec<Doors> = rooms
            .iter()
            .map(|room| path_lengths_single_room_recursive(room, &rooms, &index, child_len))
            .collect();
        for (room, doors) in rooms.iter_mut().zip(next_level) {
            room.doors = doors;
        }
        child_len *= n;
    }

    rooms[index[b'T' as usize]].doors[Direction::Left.index()][Direction::Right.index()]
        .iter()
        .map(|&(_, _, d)| d)
        .min()
        .unwrap_or(usize::MAX)
}

pub fn part2(_input: &str) -> i64 {
    0 // part 2 doesn't exist on day12
}
