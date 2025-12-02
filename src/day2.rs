use std::ops::RangeInclusive;

fn parse_range(rstr: &str) -> RangeInclusive<u64> {
    if let Some((low, hi)) = rstr.split_once("-") &&
        let Ok(lowu) = low.parse::<u64>() &&
        let Ok(hiu) = hi.parse::<u64>()
    {
        return lowu..=hiu;
    }
    else {
        panic!("Can't parse range {rstr}");
    }
}

fn parse(input: &str) -> Vec<RangeInclusive<u64>> {
    input.split(",").map(|rstr| parse_range(rstr)).collect()
}

fn is_bad1(num: u64) -> bool {
    let mut split = 10;
    loop {
        let rem = num % split;
        if rem * 10 >= split && num / split == rem {
            return true;
        }
        if split > num / 2 {
            return false;
        }
        split = split * 10;
    }
}

fn is_bad2_pwr(num: u64, split: u64) -> bool {
    let rem = num % split;
    if rem * 10 < split {
        return false;           // no leading zeroes
    }
    let mut mul = split;
    let mut accum = rem;
    loop {
        if accum == num {
            return true;
        }
        if accum > num {
            return false;
        }
        accum = accum + mul * rem;
        mul = mul * split;
    }
}

fn is_bad2(num: u64) -> bool {
    let mut pwr = 10;
    loop {
        if pwr > num {
            return false;
        }
        if is_bad2_pwr(num, pwr) {
            return true;
        }
        pwr = pwr * 10;
    }
}

pub fn solve(input: &str) {
    let ranges = input.trim();
    let mut part1: u64 = 0;
    let mut part2: u64 = 0;
    for range in parse(ranges) {
        for num in range {
            if is_bad1(num) {
                part1 += num;
            }
            if is_bad2(num) {
                part2 += num;
            }
        }
    }
    println!("{part1}");
    println!("{part2}");
}
