use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RC {
    pub r: i32,
    pub c: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rect {
    pub a: RC,
    pub b: RC,
}

#[derive(Copy, Clone)]
pub enum Rotation {
    _0,
    _90,
    _180,
    _270,
}

impl RC {
    pub fn new(r: i32, c: i32) -> Self {
        Self { r, c }
    }
    
    pub fn as_usize_tuple(&self) -> (usize, usize) {
        (self.r as usize, self.c as usize)
    }

    pub fn add(&self, dr: i32, dc: i32) -> Self {
        Self { r: self.r + dr, c: self.c + dc }
    }

    pub fn add_rc(&self, rc: RC) -> Self {
        self.add(rc.r, rc.c)
    }

    pub fn diff(&self, other: Self) -> Self {
        Self { r: self.r - other.r, c: self.c - other.c }
    }

    pub fn bounded_by(&self, max: Self) -> bool {
        self.r >= 0 && self.c >= 0 && self.r <= max.r && self.c <= max.c
    }

    pub fn walk(&self, dr: i32, dc: i32, max: Self) -> impl Iterator<Item = Self> {
        let start = self.bounded_by(max).then_some(*self);
        std::iter::successors(start, move |curr| {
            let next = curr.add(dr, dc);
            next.bounded_by(max).then_some(next)
        })
    }

    pub fn rotate_90(&self, pivot: RC) -> Self {
        let dr = self.r - pivot.r;
        let dc = self.c - pivot.c;
        Self { r: pivot.r + dc, c: pivot.c - dr }
    }

    pub fn rotate_180(&self, pivot: RC) -> Self {
        let dr = self.r - pivot.r;
        let dc = self.c - pivot.c;
        Self {
            r: self.r - 2 * dr,
            c: self.c - 2 * dc,
        }
    }

    pub fn rotate_270(&self, pivot: RC) -> Self {
        let dr = self.r - pivot.r;
        let dc = self.c - pivot.c;
        Self { r: pivot.r - dc, c: pivot.c + dr }
    }

    pub fn rotate(&self, rotation: Rotation, pivot: RC) -> Self {
        match rotation {
            Rotation::_0 => *self,
            Rotation::_90 => self.rotate_90(pivot),
            Rotation::_180 => self.rotate_180(pivot),
            Rotation::_270 => self.rotate_270(pivot),
        }
    }

    pub fn get_rotation(&self, target: RC, pivot: RC) -> Option<Rotation> {
        if target == *self {
            return Some(Rotation::_0)
        }
        if target == self.rotate_90(pivot) {
            return Some(Rotation::_90)
        }
        if target == self.rotate_180(pivot) {
            return Some(Rotation::_180)
        }
        if target == self.rotate_270(pivot) {
            return Some(Rotation::_270)
        }
        None
    }

    pub fn neighbors(&self) -> [RC; 4] {
        [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .map(|(r, c)| Self::new(self.r + r, self.c + c))
    }
}

impl fmt::Display for RC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.r, self.c)
    }
}

impl Rect {
    pub fn new(a: RC, b: RC) -> Self {
        Self { a, b }
    }

    pub fn other_diag(&self) -> Self {
        Self { a: RC::new(self.a.r, self.b.c), b: RC::new(self.b.r, self.a.c) }
    }
}

pub fn char_cordinates(input: &str, detect_chr: u8) -> impl Iterator<Item = RC> + '_ {
    input
        .lines()
        .enumerate()
        .flat_map(move |(r, line)| {
            let row = i32::try_from(r).unwrap();
            line
                .as_bytes()
                .iter()
                .enumerate()
                .filter(move |&(_, chr)| *chr == detect_chr)
                .map(move |(c, _)| RC::new(row, i32::try_from(c).unwrap()))
        })
}

pub fn bounds(input: &str) -> RC
{
    let mut lines = input.lines();
    let cols = lines.next().map_or(0, |line| line.chars().count());
    let rows = if input.is_empty() { 0 } else { lines.count() + 1 };
    RC::new(i32::try_from(rows).unwrap(), i32::try_from(cols).unwrap())
}