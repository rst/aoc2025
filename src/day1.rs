pub fn solve(input: &str) {
    let mut pos: i32 = 50;
    let mut zero_count: i32 = 0;
    let mut cross_count: i32 = 0;
    for line in input.lines() {
        let delta;
        if let Some(num) = line.strip_prefix('L') {
            delta = -num.parse::<i32>().unwrap();
        } else if let Some(num) = line.strip_prefix('R') {
            delta = num.parse::<i32>().unwrap();
        } else {
            panic!("can't parse {}", line)
        }
        pos = pos + delta;
        while pos < 0 {
            if pos != delta {
                cross_count += 1;
            }
            pos = pos + 100;
        }
        while pos >= 100 {
            if pos > 100 {
                cross_count += 1;
            }
            pos = pos - 100;
        }
        if pos == 0 {
            zero_count += 1;
        }
        // println!("pos {} zc {} cc {}", pos, zero_count, cross_count);
    }
    println!("{}", zero_count);
    println!("{}", zero_count + cross_count);
}
