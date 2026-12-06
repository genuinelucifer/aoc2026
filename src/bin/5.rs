use std::{collections::HashSet, println};

#[derive(Debug)]
enum Operation {
    Input(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Octal,
    Backspace,
}

fn buf_to_vec_ops(buf: &str) -> Vec<Operation> {
    let mut ops = Vec::new();
    for op_str in buf.trim().split_whitespace() {
        match op_str.strip_prefix('[').unwrap().strip_suffix(']').unwrap() {
            op if op.starts_with('*') => {
                // Multiply Op
                ops.push(Operation::Multiply(op[1..].parse().unwrap()));
            },
            op if op.starts_with('/') => {
                //Divide Op
                ops.push(Operation::Divide(op[1..].parse().unwrap()));
            },
            op if op.contains("->") => {
                // Replace
                let parts: Vec<&str> = op.split("->").collect();
                ops.push(Operation::Replace(parts[0].parse().unwrap(), parts[1].parse().unwrap()));

            },
            "oct" => {
                //Octal
                ops.push(Operation::Octal);
            },
            "bksp" => {
                // Backspace
                ops.push(Operation::Backspace);
            },
            op => {
                // Input
                ops.push(Operation::Input(op.parse().unwrap()));
            }
        }
    }

    ops
}

fn octal_op(mut cur_num: i32) -> i32 {
    let max_oct_pow = i32::MAX / 8;
    let mut cur_oct_pow = 8;
    while cur_oct_pow <= max_oct_pow {
        cur_oct_pow *= 8;
    }

    let mut res = 0;
    while cur_oct_pow >= 1 {
        let cur_res = cur_num / cur_oct_pow;
        cur_num -= cur_oct_pow * cur_res;

        // println!("cur_oct_pow={cur_oct_pow}, cur_num={cur_num}, cur_res={cur_res}, res={res}");

        res *= 10;
        res += cur_res;

        cur_oct_pow /= 8;
    }

    res
}

fn replace_op(mut cur_num: i32, m: i32, n: i32) -> i32 {
    if cur_num == 0 && m == 0 {
        return n;
    }

    let mut res = 0;
    let mut digits = Vec::new();
    while cur_num > 0 {
        if cur_num % 10 == m {
            digits.push(n);
        }
        else {
            digits.push(cur_num % 10);
        }
        cur_num /= 10;
    }

    while let Some(dig) = digits.pop() {
        res *= 10;
        res += dig;
    }

    res
}

fn apply_op(cur_num: i32, op: &Operation) -> i32 {
    // println!("Apply operation: {op:?} on {cur_num}");
    match op {
        Operation::Input(n) => cur_num * 10 + n,
        Operation::Multiply(n) => cur_num * n,
        Operation::Divide(n) => cur_num / n,
        Operation::Backspace => cur_num / 10,
        Operation::Octal => octal_op(cur_num),
        Operation::Replace(m, n) => replace_op(cur_num, *m, *n),
    }
}

fn all_num_with_3_ops(buf: &str) -> Vec<i32> {
    let ops = buf_to_vec_ops(buf);
    let mut all_nums = HashSet::new();
    // println!("Operations = {:?}", ops);
    let N = ops.len();

    for i in 0..N {
        let cur_num = apply_op(0, &ops[i]);
        for j in 0..N {
            let cur_num2 = apply_op(cur_num, &ops[j]);
            for k in 0..N {
                let cur_num3 = apply_op(cur_num2, &ops[k]);
                all_nums.insert(cur_num3);
            }
        }
    }

    all_nums.into_iter().collect()
}

fn all_nums_forever(buf: &str) -> Vec<i32> {
    let ops = buf_to_vec_ops(buf);
    let mut all_nums = HashSet::new();
    all_nums.insert(0);

    loop {
        let before_len = all_nums.len();

        for op in &ops {
            let all_cur_nums = all_nums.clone();
            for cur_num in &all_cur_nums {
                let cur_res = apply_op(*cur_num, op);
                if cur_res <= 9999 {
                    all_nums.insert(cur_res);
                }
            }
        }
        if all_nums.len() == before_len {
            break;
        }
    }

    all_nums.into_iter().collect()
}

fn main() {
    let buf = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";
    let res = all_num_with_3_ops(buf);
    // println!("Result={:?}", res);
    println!("sum = {}", res.iter().sum::<i32>());

    let buf = include_str!("input5.txt");
    let res = all_num_with_3_ops(buf);
    // println!("Result={:?}", res);
    println!("Answer for Part 1 = {}", res.iter().sum::<i32>());

    let buf = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";
    let res = all_nums_forever(buf);
    // println!("Result={:?}", res);
    println!("sum = {}", res.iter().sum::<i32>());

    let buf = include_str!("input5.txt");
    let res = all_nums_forever(buf);
    // println!("Result={:?}", res);
    println!("Answer for Part 2 = {}", res.iter().sum::<i32>());
}