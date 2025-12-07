use std::collections::HashSet;

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve(input: &str) {
    let map = parse(input);
    let mut lines = map.iter();
    let start = lines.next().unwrap();
    let initial = start.iter().position(|c| *c == 'S').unwrap();
    let mut active: HashSet<usize> = HashSet::new();
    let mut nsplits: usize = 0;
    active.insert(initial);

    for line in lines {
        // part 1
        let mut nxt = HashSet::new();
        for pos in &active {
            if line[*pos] != '^' {
                nxt.insert(*pos);
            } else {
                nsplits += 1;
                if *pos > 0 {
                    nxt.insert(*pos - 1);
                }
                if *pos < line.len() - 1 {
                    nxt.insert(*pos + 1);
                }
            }
        }
        active = nxt;
    }

    println!("{nsplits}");
}
