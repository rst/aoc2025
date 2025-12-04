use std::collections::HashSet;

fn parse(input: &str) -> HashSet<(usize, usize)> {
    let mut result = HashSet::<(usize,usize)>::new();
    for (y, line) in input.lines().enumerate() {
        for (x, chr) in line.chars().enumerate() {
            if chr == '@' {
                // add 1 to coords so subtracting in neighbor checks
                // doesn't underflow
                result.insert((x+1, y+1));
            }
        }
    }
    return result;
}

fn removable(map: &HashSet<(usize, usize)>) -> HashSet<(usize,usize)> {
    let mut result = HashSet::<(usize,usize)>::new();
    let chk = |x, y| { if map.contains(&(x, y)) {1} else {0} };
    for (x, y) in map {
        let x = *x; let y = *y;
        let neighbor_count =
            chk(x-1, y-1) + chk(x, y-1) + chk(x+1, y-1) +
            chk(x-1, y)                 + chk(x+1, y) +
            chk(x-1, y+1) + chk(x, y+1) + chk(x+1, y+1);
        if neighbor_count < 4 {
            result.insert((x,y));
        }
    }
    return result;
}

pub fn solve(input: &str) {
    let mut map = parse(input);
    println!("{}", removable(&map).len());
    let initial_size = map.len();
    loop {
        let nxt = removable(&map);
        if nxt.is_empty() {
            println!("{}", initial_size - map.len());
            break;
        }
        for pt in nxt {
            map.remove(&pt);
        }
    }
}
