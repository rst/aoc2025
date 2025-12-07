use std::collections::HashMap;

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve(input: &str) {
    let map = parse(input);
    let mut lines = map.iter();
    let start = lines.next().unwrap();
    let initial = start.iter().position(|c| *c == 'S').unwrap();
    let oob = start.len() as isize;
    let mut active: HashMap<isize,usize> = HashMap::new();
    let mut nsplits: usize = 0;
    active.insert(initial as isize, 1);

    for line in lines {
        let mut nxt = HashMap::new();
        let add_nxt = |nxt: &mut HashMap<isize,usize>, pos, reps| {
            nxt.entry(pos).and_modify(|c| *c += reps).or_insert(reps);
        };
        for (pos, reps) in &active {
            let pos = *pos as isize;
            if pos < 0 || pos == oob || line[pos as usize] != '^' {
                add_nxt(&mut nxt, pos, *reps);
            } else {
                nsplits += 1;
                add_nxt(&mut nxt, pos - 1, *reps);
                add_nxt(&mut nxt, pos + 1, *reps);
            }
        }
        active = nxt;
    }

    println!("{nsplits}");
    println!("{}", active.values().sum::<usize>());
}
