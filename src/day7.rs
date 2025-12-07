use std::collections::HashMap;

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve(input: &str) {
    let map = parse(input);
    let mut lines = map.iter();
    let start = lines.next().unwrap();
    let initial = start.iter().position(|c| *c == 'S').unwrap();
    let mut active: HashMap<usize,usize> = HashMap::new();
    let mut nsplits: usize = 0;
    let oob = start.len();      // placeholder for out-of-bounds 
    active.insert(initial, 1);

    for line in lines {
        let mut nxt = HashMap::new();
        let add_nxt = |nxt: &mut HashMap<usize,usize>, pos, reps| {
            nxt.entry(pos).and_modify(|c| *c += reps).or_insert(reps);
        };
        for (pos, reps) in &active {
            if *pos == oob || line[*pos] != '^' {
                add_nxt(&mut nxt, *pos, *reps);
            } else {
                nsplits += 1;
                if *pos > 0 {
                    add_nxt(&mut nxt, *pos - 1, *reps);
                } else {
                    add_nxt(&mut nxt, oob, *reps);
                }

                if *pos < line.len() - 1 {
                    add_nxt(&mut nxt, *pos + 1, *reps);
                } else {
                    add_nxt(&mut nxt, oob, *reps);
                }
            }
        }
        active = nxt;
    }

    println!("{nsplits}");
    println!("{}", active.iter().map(|(_, reps)| reps).sum::<usize>());
}
