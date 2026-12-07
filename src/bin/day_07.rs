use std::collections::{BTreeMap, HashMap};
use std::fs;

type Coord = (i128, i128);

// ---------- exact fractions ----------
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frac { n: i128, d: i128 } // always reduced, d > 0

fn gcd(a: i128, b: i128) -> i128 { if b == 0 { a.abs() } else { gcd(b, a % b) } }

impl Frac {
    fn new(n: i128, d: i128) -> Frac {
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Frac { n: s * n / g, d: s * d / g }
    }
    fn int(n: i128) -> Frac { Frac { n, d: 1 } }
    fn is_zero(self) -> bool { self.n == 0 }
    fn add(self, o: Frac) -> Frac { Frac::new(self.n * o.d + o.n * self.d, self.d * o.d) }
    fn mul(self, o: Frac) -> Frac { Frac::new(self.n * o.n, self.d * o.d) }
    fn neg(self) -> Frac { Frac { n: -self.n, d: self.d } }
    fn inv(self) -> Frac { Frac::new(self.d, self.n) }
}

// ---------- one equation: sum(coef * var) = (cx, cy) ----------
#[derive(Clone)]
struct Equation { coefs: BTreeMap<usize, Frac>, cx: Frac, cy: Frac }

impl Equation {
    // self += k * other
    fn add_scaled(&mut self, other: &Equation, k: Frac) {
        for (&v, &c) in &other.coefs {
            let e = self.coefs.entry(v).or_insert(Frac::int(0));
            *e = e.add(c.mul(k));
            if e.is_zero() { self.coefs.remove(&v); }
        }
        self.cx = self.cx.add(other.cx.mul(k));
        self.cy = self.cy.add(other.cy.mul(k));
    }
    fn scale(&mut self, k: Frac) {
        for c in self.coefs.values_mut() { *c = c.mul(k); }
        self.cx = self.cx.mul(k);
        self.cy = self.cy.mul(k);
    }
}

fn main() {
    let input = fs::read_to_string("data/day_07.txt").unwrap();
    let (eqs, ids) = parse(&input);
    if let Some(shovel_coord) = find(eqs.clone(), &ids, "SHOVEL") {
        println!("SHOVEL: {shovel_coord:?}");
    }
    if let Some(x_coord) = find(eqs, &ids, "X") {
        println!("X: {x_coord:?}");
    }
}

/// Try to deduce `target` [Coord] given a a set of equations `eq` and parameters `ids`.
/// Returns `None`, if target is not to be found.
fn find(eqs: Vec<Equation>, ids: &HashMap<String, usize>, target: &str) -> Option<Coord> {
    // Gauss-Jordan elimination. pivots[var] = the row that "owns" var.
    // Invariant: a pivot variable appears in its own row only (coef 1).
    let mut pivots: HashMap<usize, Equation> = HashMap::new();
    for mut eq in eqs {
        // Remove every already-pivoted variable from the new equation.
        let known: Vec<usize> = eq.coefs.keys().copied().filter(|v| pivots.contains_key(v)).collect();
        for v in known {
            if let Some(k) = eq.coefs.get(&v) {
                eq.add_scaled(&pivots[&v], k.neg());
            }
        }
        // Nothing left? Either redundant (0 = 0) or contradictory (0 = c).
        let Some((&p, &k)) = eq.coefs.iter().next() else {
            assert!(eq.cx.is_zero() && eq.cy.is_zero(), "input contradicts itself");
            continue;
        };
        // New pivot: normalise so its coefficient is 1 ...
        eq.scale(k.inv());
        // ... and remove it from every older pivot row.
        for row in pivots.values_mut() {
            if let Some(c) = row.coefs.get(&p) {
                row.add_scaled(&eq, c.neg());
            }
        }
        pivots.insert(p, eq);
        // A variable is determined if its row contains nothing but itself.
        if let Some(row) = ids.get(target).and_then(|v| pivots.get(v)) {
            if row.coefs.len() == 1 {
                return Some((row.cx.n / row.cx.d, row.cy.n / row.cy.d));
            }
        }
    }
    None
}

fn parse(input: &str) -> (Vec<Equation>, HashMap<String, usize>) {
    // Give every name a column number, turn every line into an equation.
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut id = |s: &str| { let n = ids.len(); *ids.entry(s.to_string()).or_insert(n) };
    let mut eqs = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, rest) = line.split_once(" is ").unwrap();
        let mut coefs = BTreeMap::new();
        let (cx, cy);
        if let Some(at) = rest.strip_prefix("at ") {
            let (x, y) = at.split_once(',').unwrap();
            coefs.insert(id(name), Frac::int(1));                 // N = x
            (cx, cy) = (x.trim().parse().unwrap(), y.trim().parse().unwrap());
        } else if let Some(b) = rest.strip_prefix("between ") {
            let (a, c) = b.split_once(" and ").unwrap();
            let (n, a, c) = (id(name), id(a), id(c));
            for (v, k) in [(n, 2), (a, -1), (c, -1)] {              // 2N - A - B = 0
                let e = coefs.entry(v).or_insert(Frac::int(0));
                *e = e.add(Frac::int(k));
            }
            coefs.retain(|_, c| !c.is_zero());
            (cx, cy) = (0, 0);
        } else {
            let (off, from) = rest.split_once(" from ").unwrap();
            let (x, y) = off.split_once(',').unwrap();
            let (n, o) = (id(name), id(from));
            coefs.insert(n, Frac::int(1));                          // N - O = d
            let e = coefs.entry(o).or_insert(Frac::int(0));
            *e = e.add(Frac::int(-1));
            coefs.retain(|_, c| !c.is_zero());
            (cx, cy) = (x.trim().parse().unwrap(), y.trim().parse().unwrap());
        }
        eqs.push(Equation { coefs, cx: Frac::int(cx), cy: Frac::int(cy) });
    }
    (eqs, ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = "\
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
            ";
        let (equations, ids) = parse(&input);
        let coord = find(equations, &ids, "SHOVEL").expect("Item not found!");
        assert_eq!(coord, (10185,13797));
    }
}
