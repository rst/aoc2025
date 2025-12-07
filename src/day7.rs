pub fn solve(input: &str) {
    let mut lines = input.lines();
    let start = lines.next().unwrap();
    let initial = start.chars().position(|c| c == 'S').unwrap();

    // No splitters in first or last column, so subscripts will never
    // go past array bounds. So we can just do this...

    let mut nsplits = 0usize;

    let len = start.len();
    let mut active = vec![0usize; len];
    active[initial] = 1;

    for line in lines {
        let mut nxt = vec![0usize; len];
        for ((pos, reps), chr) in active.iter().enumerate().zip(line.chars()) {
            if chr != '^' {
                nxt[pos] += reps;
            } else if *reps > 0 {
                nsplits += 1;
                nxt[pos - 1] += reps;
                nxt[pos + 1] += reps;
            }
        }
        active = nxt;
    }

    println!("{nsplits}");
    println!("{}", active.iter().sum::<usize>());
}
