//! What uses what, followed without recursion: a module may chain its rules
//! as long as it likes, and the stack of the server does not grow with it.

/// Every place, after each place it uses, as far as no loop prevents it.
pub(crate) fn used_first(uses: &[Vec<usize>]) -> Vec<usize> {
    let mut out = Vec::with_capacity(uses.len());
    let mut seen = vec![false; uses.len()];
    for start in 0..uses.len() {
        if std::mem::replace(&mut seen[start], true) {
            continue;
        }
        let mut path = vec![(start, 0)];
        while let Some((at, next)) = path.last_mut() {
            let (from, n) = (*at, *next);
            *next += 1;
            match uses[from].get(n) {
                Some(&to) => {
                    if !std::mem::replace(&mut seen[to], true) {
                        path.push((to, 0));
                    }
                }
                None => {
                    out.push(from);
                    path.pop();
                }
            }
        }
    }
    out
}

/// The loop each place is in: two places have the same number if each uses
/// the other, directly or through others (Kosaraju).
pub(crate) fn loops(uses: &[Vec<usize>]) -> Vec<usize> {
    let mut used_by = vec![Vec::new(); uses.len()];
    for (from, to) in uses.iter().enumerate() {
        for &to in to {
            used_by[to].push(from);
        }
    }
    let mut number = vec![usize::MAX; uses.len()];
    for start in used_first(uses).into_iter().rev() {
        let mut todo = vec![start];
        while let Some(at) = todo.pop() {
            if number[at] == usize::MAX {
                number[at] = start;
                todo.extend(&used_by[at]);
            }
        }
    }
    number
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loops_are_found_and_what_is_used_comes_first() {
        // 0 → 1 → 2 → 1; 3 → 0; 4 → 4
        let uses = [vec![1], vec![2], vec![1], vec![0], vec![4]];
        let order = used_first(&uses);
        let place = |n: usize| order.iter().position(|x| *x == n);
        assert!(place(1) < place(0) && place(0) < place(3));
        let of = loops(&uses);
        assert_eq!(of[1], of[2]);
        assert!(of[0] != of[1] && of[3] != of[0] && of[4] != of[3]);
    }
}
