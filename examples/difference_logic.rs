//! Small integer difference systems: x[v] - x[u] <= w.
type Edge = (usize, usize, i128);

fn solve(n: usize, edges: &[Edge]) -> Option<Vec<i128>> {
    let mut x = vec![0i128; n];
    // All vertices are reachable via an implicit source and zero-cost edges.
    for _ in 0..n {
        let mut changed = false;
        for &(u, v, w) in edges {
            let candidate = x[u].checked_add(w).expect("distance overflow");
            if x[v] > candidate {
                x[v] = candidate;
                changed = true;
            }
        }
        if !changed {
            return Some(x);
        }
    }
    (n == 0).then_some(x)
}

fn valid(edges: &[Edge], values: &[i128]) -> bool {
    edges.iter().all(|&(u, v, w)| values[v] - values[u] <= w)
}

fn test() {
    let pairs = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];
    for mask in 0..4096 {
        let mut edges = Vec::new();
        for (i, &(u, v)) in pairs.iter().enumerate() {
            let digit = (mask >> (2 * i)) & 3;
            if digit != 0 {
                edges.push((u, v, i128::from(digit) - 2));
            }
        }
        // A simple shortest path uses at most two edges after the source.
        // Since each costs at least -1 and direct source edges cost zero,
        // every shortest distance of a feasible instance lies in [-2, 0].
        let oracle = (-2..=0).any(|a| {
            (-2..=0).any(|b| (-2..=0).any(|c| valid(&edges, &[a, b, c])))
        });
        let x = solve(3, &edges);
        assert_eq!(x.is_some(), oracle);
        if let Some(x) = x {
            assert!(valid(&edges, &x));
        }
    }
    assert_eq!(solve(1, &[(0, 0, -1)]), None);
    assert_eq!(solve(0, &[]), Some(vec![]));
    println!("4096 graphs checked against bounded enumeration");
}

fn demo() {
    let mut edges = vec![(1, 0, -1), (2, 1, -1)];
    let x = solve(3, &edges).expect("feasible schedule");
    let first = x.iter().min().expect("nonempty schedule");
    let slots: Vec<_> = x.iter().map(|v| v - first).collect();
    assert!(valid(&edges, &slots));
    println!("sort file review: {} {} {}", slots[0], slots[1], slots[2]);
    edges.push((0, 2, 1));
    assert!(solve(3, &edges).is_none());
    println!("one-slot deadline: infeasible");
}

fn main() {
    if std::env::args().skip(1).eq(["--test"]) {
        test();
    } else {
        demo();
    }
}
