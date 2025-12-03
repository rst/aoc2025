fn max_joltage2(bank: &str) -> u32 {
    let mut chars: Vec<char> = bank.chars().collect();
    let last_char = chars.pop().expect("nonempty line");
    let first_char = *chars.iter().max().unwrap();
    let first_posn = chars.iter().position(|c| *c == first_char).unwrap();
    chars.push(last_char);
    let second_char = chars.iter().skip(first_posn + 1).max().unwrap();
    first_char.to_digit(10).unwrap() * 10 + second_char.to_digit(10).unwrap()
}

fn max_joltage_cvec_n(bank: &mut Vec<char>, n: usize) -> u64 {
    if n == 0 {
        let max_char = bank.iter().max().unwrap();
        max_char.to_digit(10).unwrap() as u64
    }
    else {
        let len = bank.len();
        let len_viable = len - n;
        let max_char = *bank.iter().take(len_viable).max().unwrap();
        let max_char_val = max_char.to_digit(10).unwrap() as u64;
        let max_posn = bank.iter().position(|c| *c == max_char).unwrap();
        let mut rest_bank = bank.split_off(max_posn + 1);
        let mul = (10 as u64).pow(n as u32);
        max_char_val * mul + max_joltage_cvec_n(&mut rest_bank, n - 1)
    }
}

fn max_joltage12(bank: &str) -> u64 {
    let mut chars: Vec<char> = bank.chars().collect();
    max_joltage_cvec_n(&mut chars, 11)
}

pub fn solve(input: &str) {
    let mut part1 = 0;
    let mut part2 = 0;
    for l in input.lines() {
        part1 += max_joltage2(l);
        part2 += max_joltage12(l);
    }
    println!("{part1}");
    println!("{part2}");
}
