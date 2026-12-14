pub const INPUT: &str = include_str!("../../inputs/day09.txt");
pub const EXAMPLE: &str = include_str!("../../inputs/day09_example.txt");

pub fn run(mode: Option<&str>) {
    match mode {
        Some("example") => {
            println!("--- Day 09 (Example) ---");
            println!("Part 1: {}", part1(EXAMPLE));
            println!("Part 2: {}", part2(EXAMPLE));
        }
        Some("input") => {
            println!("--- Day 09 (Echter Input) ---");
            println!("Part 1: {}", part1(INPUT));
            println!("Part 2: {}", part2(INPUT));
        }
        _ => {
            println!("--- Day 09 ---");
            println!("Part 1 Answer: {}", part1(INPUT));
            println!("Part 2 Answer: {}\n", part2(INPUT));
        }
    }
}

// Direction bits. A tile's connections are a 4-bit mask of these.
const UP: u8 = 0b0001;
const RIGHT: u8 = 0b0010;
const DOWN: u8 = 0b0100;
const LEFT: u8 = 0b1000;
const DIRS: [u8; 4] = [UP, RIGHT, DOWN, LEFT];

/// The six possible trace shapes: (connection mask, tile char).
const SHAPES: [(u8, u8); 6] = [
    (UP | DOWN, b'|'),
    (LEFT | RIGHT, b'-'),
    (RIGHT | DOWN, b'F'),
    (LEFT | DOWN, b'7'),
    (UP | RIGHT, b'L'),
    (UP | LEFT, b'J'),
];

const TILE_COST: [usize; 256] = {
    let mut table = [0usize; 256];
    table[b'|' as usize] = 2;
    table[b'-' as usize] = 3;
    table[b'F' as usize] = 5;
    table[b'7' as usize] = 7;
    table[b'L' as usize] = 11;
    table[b'J' as usize] = 13;
    table
};

/// Connection mask of a fixed tile; `.`, `#` and unknown bytes connect nowhere.
fn connections(tile: u8) -> u8 {
    match tile {
        b'|' => UP | DOWN,
        b'-' => LEFT | RIGHT,
        b'F' => RIGHT | DOWN,
        b'7' => LEFT | DOWN,
        b'L' => UP | RIGHT,
        b'J' => UP | LEFT,
        _ => 0,
    }
}

/// The direction seen from the neighbour: a 180° rotation of the 4-bit mask.
fn opposite(dir: u8) -> u8 {
    ((dir << 2) | (dir >> 2)) & 0b1111
}

/// Board padded with a border of `#`, so every interior cell has 4 valid neighbours.
struct Grid {
    cells: Vec<u8>,
    stride: usize,
    rows: usize,
    cols: usize,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let rows = input.lines().count();
        let cols = input.lines().next().map_or(0, str::len);
        let stride = cols + 2;
        let mut cells = vec![b'#'; (rows + 2) * stride];
        for (r, line) in input.lines().enumerate() {
            let start = (r + 1) * stride + 1;
            cells[start..start + cols].copy_from_slice(line.as_bytes());
        }
        Grid {
            cells,
            stride,
            rows,
            cols,
        }
    }

    fn index(&self, r: usize, c: usize) -> usize {
        (r + 1) * self.stride + c + 1
    }

    fn neighbour(&self, idx: usize, dir: u8) -> usize {
        match dir {
            UP => idx - self.stride,
            RIGHT => idx + 1,
            DOWN => idx + self.stride,
            _ => idx - 1, // LEFT
        }
    }

    /// Bitset over `SHAPES`: bit k is set if `SHAPES[k]` fits the neighbours of `idx`.
    fn candidates(&self, idx: usize) -> u8 {
        let mut forced = 0; // neighbours that point at this cell
        let mut allowed = 0; // directions that could still connect
        for dir in DIRS {
            let tile = self.cells[self.neighbour(idx, dir)];
            if tile == b'.' {
                allowed |= dir;
            } else if connections(tile) & opposite(dir) != 0 {
                forced |= dir;
                allowed |= dir;
            }
        }
        let mut bits: u8 = 0;
        for (k, &(mask, _)) in SHAPES.iter().enumerate() {
            if forced & !mask == 0 && mask & !allowed == 0 {
                bits |= 1u8 << k;
            }
        }
        bits
    }
}

fn print_cost(grid: &Grid) -> usize {
    let mut cost = 0;
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let tile = grid.cells[grid.index(r, c)];
            let factor = 1 + r + c * 1000;
            cost += TILE_COST[tile as usize] * factor;
        }
    }
    cost
}

pub fn part1(input: &str) -> usize {
    let mut grid = Grid::parse(input);
    let mut stack: Vec<usize> = (0..grid.cells.len())
        .filter(|&i| grid.cells[i] == b'.')
        .collect();
    while let Some(idx) = stack.pop() {
        if grid.cells[idx] != b'.' {
            continue;
        }
        let candidates = grid.candidates(idx);
        if candidates.count_ones() != 1 {
            continue;
        }
        let (_, tile) = SHAPES[candidates.trailing_zeros() as usize];
        grid.cells[idx] = tile;
        for dir in DIRS {
            let n = grid.neighbour(idx, dir);
            if grid.cells[n] == b'.' {
                stack.push(n);
            }
        }
    }
    print_cost(&grid)
}

/// Backtracking search state for part 2.
struct Solver {
    grid: Grid,
    /// For each open path end: the other end of its path fragment.
    other: Vec<usize>,
    /// Undo log for `other`: (index, previous value).
    trail: Vec<(usize, usize)>,
    /// Cells fixed by `place`, in order; undo log for the grid.
    placed: Vec<usize>,
    /// Number of non-obstacle cells; a closed loop must cover all of them.
    total: usize,
    /// Cells whose candidates may have changed and need re-checking.
    queue: Vec<usize>,
    /// Cached candidate bitset per undecided cell; kept fresh by `place` and `undo`.
    cand: Vec<u8>,
    /// Dense list of undecided cells (every `.` cell).
    open: Vec<usize>,
    /// Position of each cell in `open`, or `usize::MAX` if it is not open.
    pos: Vec<usize>,
}

impl Solver {
    fn new(mut grid: Grid) -> Self {
        let len = grid.cells.len();
        let total = grid.cells.iter().filter(|&&t| t != b'#').count();
        let pipes: Vec<(usize, u8)> = (0..len)
            .filter(|&i| !matches!(grid.cells[i], b'.' | b'#'))
            .map(|i| (i, grid.cells[i]))
            .collect();
        for &(i, _) in &pipes {
            grid.cells[i] = b'.';
        }
        let mut solver = Solver {
            grid,
            other: vec![0; len],
            trail: Vec::new(),
            placed: Vec::new(),
            total,
            queue: Vec::new(),
            cand: vec![0; len],
            open: Vec::new(),
            pos: vec![usize::MAX; len],
        };
        for i in 0..len {
            if solver.grid.cells[i] == b'.' {
                solver.add_open(i);
                solver.cand[i] = solver.grid.candidates(i);
            }
        }
        for (i, tile) in pipes {
            solver
                .place(i, tile)
                .expect("input already contains a loop that closes early");
        }
        solver.queue = solver.open.clone();
        solver
    }

    fn set_other(&mut self, idx: usize, value: usize) {
        self.trail.push((idx, self.other[idx]));
        self.other[idx] = value;
    }

    fn add_open(&mut self, idx: usize) {
        self.pos[idx] = self.open.len();
        self.open.push(idx);
    }

    fn remove_open(&mut self, idx: usize) {
        let p = self.pos[idx];
        let last = self.open.pop().expect("open list is non-empty");
        if last != idx {
            self.open[p] = last;
            self.pos[last] = p;
        }
        self.pos[idx] = usize::MAX;
    }

    /// Fixes `idx` to `tile`, maintaining path-fragment endpoints.
    /// Errs only when a loop closes before covering every cell.
    fn place(&mut self, idx: usize, tile: u8) -> Result<(), ()> {
        let mask = connections(tile);
        let mut ends = [0usize; 2];
        let mut fixed = 0;
        for dir in DIRS {
            if mask & dir == 0 {
                continue;
            }
            let n = self.grid.neighbour(idx, dir);
            if !matches!(self.grid.cells[n], b'.' | b'#') {
                ends[fixed] = n;
                fixed += 1;
            }
        }
        match fixed {
            0 => self.set_other(idx, idx),
            1 => {
                let end = self.other[ends[0]];
                self.set_other(end, idx);
                self.set_other(idx, end);
            }
            _ => {
                let (a, b) = (ends[0], ends[1]);
                let end_a = self.other[a];
                if end_a == b {
                    // Closing a loop is only valid if it covers every cell.
                    if self.placed.len() + 1 != self.total {
                        return Err(());
                    }
                } else {
                    let end_b = self.other[b];
                    self.set_other(end_a, end_b);
                    self.set_other(end_b, end_a);
                }
            }
        }
        self.grid.cells[idx] = tile;
        self.placed.push(idx);
        self.remove_open(idx);
        for dir in DIRS {
            let n = self.grid.neighbour(idx, dir);
            if self.grid.cells[n] == b'.' {
                self.cand[n] = self.grid.candidates(n);
                self.queue.push(n);
            }
        }
        Ok(())
    }

    /// Places every cell that has exactly one candidate. Returns false on contradiction.
    fn propagate(&mut self) -> bool {
        while let Some(idx) = self.queue.pop() {
            if self.grid.cells[idx] != b'.' {
                continue;
            }
            let candidates = self.cand[idx];
            match candidates.count_ones() {
                0 => {
                    self.queue.clear();
                    return false;
                }
                1 => {
                    let (_, tile) = SHAPES[candidates.trailing_zeros() as usize];
                    if self.place(idx, tile).is_err() {
                        self.queue.clear();
                        return false;
                    }
                }
                _ => {}
            }
        }
        true
    }

    fn undo(&mut self, trail_len: usize, placed_len: usize) {
        for (idx, old) in self.trail.drain(trail_len..).rev() {
            self.other[idx] = old;
        }
        // Restore the grid first so recomputed candidates see the final state.
        for k in placed_len..self.placed.len() {
            let idx = self.placed[k];
            self.grid.cells[idx] = b'.';
        }
        for k in placed_len..self.placed.len() {
            let idx = self.placed[k];
            self.add_open(idx);
            self.cand[idx] = self.grid.candidates(idx);
            for dir in DIRS {
                let n = self.grid.neighbour(idx, dir);
                if self.grid.cells[n] == b'.' {
                    self.cand[n] = self.grid.candidates(n);
                }
            }
        }
        self.placed.truncate(placed_len);
    }

    fn solve(&mut self) -> bool {
        if !self.propagate() {
            return false;
        }
        // Branch on the undecided cell with the fewest candidates, ties broken by
        // row-major index (keeps the search local, which prunes contradictions early).
        let mut best: Option<(usize, u8)> = None;
        for &idx in &self.open {
            let cands = self.cand[idx];
            let better = match best {
                None => true,
                Some((bi, bc)) => {
                    (cands.count_ones(), idx) < (bc.count_ones(), bi)
                }
            };
            if better {
                best = Some((idx, cands));
            }
        }
        let Some((idx, cands)) = best else {
            return true;
        };
        for (k, &(_, tile)) in SHAPES.iter().enumerate() {
            if cands & (1u8 << k) == 0 {
                continue;
            }
            let (trail_len, placed_len) = (self.trail.len(), self.placed.len());
            if self.place(idx, tile).is_ok() && self.solve() {
                return true;
            }
            self.undo(trail_len, placed_len);
        }
        false
    }
}

pub fn part2(input: &str) -> usize {
    let mut solver = Solver::new(Grid::parse(input));
    assert!(solver.solve(), "no single loop found");
    print_cost(&solver.grid)
}
