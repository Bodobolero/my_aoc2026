pub const INPUT: &str = include_str!("../../inputs/day06.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day06_example.txt");

/// Positions the lights with IDs 1, 2 and 3 must be placed at for the real input.
const PART2_ANCHORS: [(u16, (i32, i32)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
/// Positions for the example from the puzzle text.
const EXAMPLE_ANCHORS: [(u16, (i32, i32)); 3] = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 06 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {:?}", locate(EXAMPLE, EXAMPLE_ANCHORS, 7));
        }
        Some("input") => {
            println!("--- Day 06 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {:?}", part2(INPUT));
        }
        _ => {
            println!("--- Day 06 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {:?}\n", part2(INPUT));
        }
    }
}

/// Adjacency entry for one light, indexed directly by light ID.
/// A grid vertex has at most 4 neighbours, so they fit inline (no heap allocation).
#[derive(Clone, Copy, Default)]
struct Node {
    len: u8,
    to: [u16; 4],
}

type Adj = Vec<Node>;

struct Grid {
    adj: Adj,
    side: usize,
    corner: u16,
}

fn push_neighbour(adj: &mut Adj, from: u16, to: u16) {
    let idx = from as usize;
    if idx >= adj.len() {
        adj.resize(idx + 1, Node::default());
    }
    let node = &mut adj[idx];
    node.to[node.len as usize] = to;
    node.len += 1;
}

fn neighbours(adj: &[Node], v: u16) -> impl Iterator<Item = u16> + '_ {
    let node = &adj[v as usize];
    node.to[..node.len as usize].iter().copied()
}

/// In a square grid, the straight-through neighbour `next` of `cur` (coming from `prev`)
/// shares no common neighbour with `prev` except `cur`. A perpendicular neighbour
/// always shares a diagonal vertex with `prev`.
fn is_straight(adj: &[Node], prev: u16, cur: u16, next: u16) -> bool {
    !neighbours(adj, prev).any(|m| m != cur && neighbours(adj, next).any(|x| x == m))
}

fn step_straight(adj: &[Node], prev: u16, cur: u16) -> u16 {
    neighbours(adj, cur)
        .find(|&n| n != prev && is_straight(adj, prev, cur, n))
        .unwrap()
}

/// The turn at `cur` (coming from `prev`) on a border: the only non-straight neighbour.
fn inward(adj: &[Node], prev: u16, cur: u16) -> u16 {
    neighbours(adj, cur)
        .find(|&n| n != prev && !is_straight(adj, prev, cur, n))
        .unwrap()
}

fn parse_grid(input: &str) -> Grid {
    let mut adj: Adj = Vec::new();
    for line in input.lines() {
        let (id, targets) = line.split_once('-').unwrap();
        let id: u16 = id.parse().unwrap();
        for target in targets.split(',') {
            let target: u16 = target.parse().unwrap();
            push_neighbour(&mut adj, id, target);
            push_neighbour(&mut adj, target, id);
        }
    }
    let vertex_count = adj.iter().filter(|n| n.len > 0).count();
    let side = vertex_count.isqrt();
    // corners are the only vertices with exactly two neighbours in a grid
    let corner = adj.iter().position(|n| n.len == 2).unwrap() as u16;
    Grid { adj, side, corner }
}

/// Walk from a corner: `k` steps along one side, turn inward, `k` steps further.
/// Ends at the center of the square (for side length 2k + 1).
fn find_center(adj: &[Node], corner: u16, k: usize) -> u16 {
    let mut prev = corner;
    let mut cur = neighbours(adj, corner).next().unwrap();
    for _ in 1..k {
        let next = step_straight(adj, prev, cur);
        (prev, cur) = (cur, next);
    }
    (prev, cur) = (cur, inward(adj, prev, cur));
    for _ in 1..k {
        let next = step_straight(adj, prev, cur);
        (prev, cur) = (cur, next);
    }
    cur
}

pub fn part1(input: &str) -> u32 {
    let Grid { adj, side, corner } = parse_grid(input);
    find_center(&adj, corner, (side - 1) / 2) as u32
}

/// Walks one row of the grid from its left-most light, labelling each light (row, column).
fn fill_row(adj: &[Node], coords: &mut [(i32, i32)], left: u16, first: u16, row: i32, side: usize) {
    coords[left as usize] = (row, 0);
    let (mut prev, mut cur) = (left, first);
    for col in 1..side {
        coords[cur as usize] = (row, col as i32);
        if col + 1 < side {
            let next = step_straight(adj, prev, cur);
            (prev, cur) = (cur, next);
        }
    }
}

/// Gives every light its (row, column) position, with `corner` at (0, 0).
fn label_grid(adj: &[Node], corner: u16, side: usize) -> Vec<(i32, i32)> {
    let mut coords = vec![(0, 0); adj.len()];
    let mut corner_neighbours = neighbours(adj, corner);
    let first_of_row0 = corner_neighbours.next().unwrap();
    let below_corner = corner_neighbours.next().unwrap();

    fill_row(adj, &mut coords, corner, first_of_row0, 0, side);
    let (mut prev, mut left) = (corner, below_corner);
    for row in 1..side {
        let first = inward(adj, prev, left);
        fill_row(adj, &mut coords, left, first, row as i32, side);
        if row + 1 < side {
            let next = step_straight(adj, prev, left);
            (prev, left) = (left, next);
        }
    }
    coords
}

/// One of the 8 symmetries of the square: optional mirror (transpose), then a quarter turn.
fn transform((x, y): (i32, i32), sym: usize) -> (i32, i32) {
    let (x, y) = if sym & 4 != 0 { (y, x) } else { (x, y) };
    match sym & 3 {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

/// Finds the orientation that places the `anchors` lights at their given positions,
/// and returns the position of the `target` light in that orientation.
fn locate(input: &str, anchors: [(u16, (i32, i32)); 3], target: u16) -> (i32, i32) {
    let Grid { adj, side, corner } = parse_grid(input);
    let coords = label_grid(&adj, corner, side);
    let (anchor0, (wanted_x, wanted_y)) = anchors[0];
    let rest = &anchors[1..];

    (0..8)
        .find_map(|sym| {
            let (ax, ay) = transform(coords[anchor0 as usize], sym);
            let (dx, dy) = (wanted_x - ax, wanted_y - ay);
            let placed = |id: u16| {
                let (x, y) = transform(coords[id as usize], sym);
                (x + dx, y + dy)
            };
            rest.iter()
                .all(|&(id, wanted)| placed(id) == wanted)
                .then(|| placed(target))
        })
        .expect("no orientation places the anchor lights")
}

pub fn part2(input: &str) -> (i32, i32) {
    locate(input, PART2_ANCHORS, 2026)
}
