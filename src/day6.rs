#[derive(Debug)]
struct Column {
    op: String,
    nums: Vec<usize>
}

impl Column {
    fn eval(&self) -> usize {
        match self.op.as_str() {
            "+" => self.nums.iter().sum::<usize>(),
            "*" => self.nums.iter().product::<usize>(),
            _ => panic!("Bad op {}", self.op)
        }
    }
}

fn parse1(input: &str) -> Vec<Column> {
    let line1 = input.lines().next().unwrap();
    let ncols = line1.split_whitespace().count();
    let mut vecs: Vec<Vec<usize>> = vec![Vec::<usize>::new(); ncols];
    for line in input.lines() {
        if line.starts_with("+") || line.starts_with("*") {
            // Last line; operators
            return line.split_whitespace()
                .zip(vecs.into_iter())
                .map(|(op, nums)| Column{op: op.to_string(), nums: nums.to_vec()})
                .collect();
        }
        else {
            for (num, nums) in line.split_whitespace().zip(vecs.iter_mut()) {
                nums.push(num.parse::<usize>().unwrap());
            }
        }
    }
    panic!("ops not found in parse")
}

fn parse2(input: &str) -> Vec<Column> {
    // The one saving grace: no ragged whitespace at the ends of the lines,
    // so we can gather columns like so:
    let line1 = input.lines().next().unwrap();
    let mut chr_cols = vec![String::from(""); line1.chars().count()];
    for line in input.lines() {
        if !(line.starts_with("+") || line.starts_with("*")) {
            // digits row; just keep accumulating...
            for (chr, chr_col) in line.chars().zip(chr_cols.iter_mut()) {
                chr_col.push(chr);
            }
        } else {
            // Have the operator row. Note that we know it starts with an
            // operator, which will force us to make a new column, so
            // we initialize "current" to something with value 0, just
            // to get the ball rolling...
            let mut result = Vec::<Column>::new();
            let mut cur_col = Column{op: "+".to_string(), nums: vec![0; 1]};
            for (maybe_op, num_str) in line.chars().zip(chr_cols.iter()) {
                if maybe_op != ' ' {
                    result.push(cur_col);
                    cur_col = Column{op: maybe_op.to_string(),
                                     nums: Vec::<usize>::new()};
                }

                let num_str = num_str.trim();
                if num_str != "" {
                    cur_col.nums.push(num_str.parse::<usize>().unwrap());
                }
            }
            result.push(cur_col);
            return result;
        }
    }
    panic!("ops not found in parse")
}

pub fn solve(input: &str) {
    let columns = parse1(input);
    println!("{}", columns.iter().map(|c| c.eval()).sum::<usize>());

    let columns = parse2(input);
    println!("{}", columns.iter().map(|c| c.eval()).sum::<usize>());
}
