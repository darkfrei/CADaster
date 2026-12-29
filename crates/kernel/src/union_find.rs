// the root of a place in a union-find, kept as a list of parents: parent[x] == x says x is a root. Two forms, which
// give the same root and differ only in what they leave in the list.

/// The root of x; on the way every place passed is hung to its grandparent, so the next search is shorter.
pub(crate) fn root_halving(p: &mut [usize], mut x: usize) -> usize {
    while p[x] != x {
        p[x] = p[p[x]];
        x = p[x];
    }
    x
}

/// The root of x; the list is left as it is.
pub(crate) fn root_walk(p: &mut [usize], mut x: usize) -> usize {
    while p[x] != x {
        x = p[x];
    }
    x
}
