use std::ops::RangeInclusive;

fn parse_range(rstr: &str) -> RangeInclusive<usize> {
    if let Some((low, hi)) = rstr.split_once("-") &&
        let Ok(lowu) = low.parse::<usize>() &&
        let Ok(hiu) = hi.parse::<usize>()
    {
        return lowu..=hiu;
    }
    else {
        panic!("Can't parse range {rstr}");
    }
}

fn parse(input: &str) -> (Vec<RangeInclusive<usize>>, Vec<usize>) {
    let mut ranges = Vec::<RangeInclusive<usize>>::new();
    let mut ingredients = Vec::<usize>::new();
    let mut lines = input.lines();

    while let Some(range_str) = lines.next() {
        if range_str == "" {
            break;
        }
        ranges.push(parse_range(range_str));
    }

    for ingredient_str in lines {
        ingredients.push(ingredient_str.parse::<usize>().unwrap());
    }

    (ranges, ingredients)
}

pub fn solve(input: &str) {
    // part 1
    let (mut ranges, ingredients) = parse(input);
    let mut part1 = 0;
    for ingredient in &ingredients {
        if ranges.iter().any(|r| r.contains(ingredient)) {
            part1 += 1;
        }
    }
    println!("{part1}");

    // part 2
    ranges.sort_by_key(|r| *r.start());

    let mut merged_ranges = Vec::<RangeInclusive<usize>>::new();
    let mut cur = ranges.first().unwrap().clone();
    for nxt in &ranges[1..] {
        if !cur.contains(nxt.start()) {
            merged_ranges.push(cur);
            cur = nxt.clone();
        } else if nxt.end() > cur.end() {
            cur = *cur.start()..=*nxt.end();
        }
    }
    merged_ranges.push(cur);
    println!("{}", merged_ranges.iter().map(|r| r.end() - r.start() + 1).sum::<usize>());
}
