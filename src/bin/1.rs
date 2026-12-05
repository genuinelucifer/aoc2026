use std::{collections::HashMap, println};

fn main() -> std::io::Result<()> {
    let buf = include_str!("input1.txt");

    let mut num_to_freq = HashMap::new();

    let mut cur: i32;
    for word in buf.split_terminator('\n') {
        cur = word.parse().unwrap();
        if num_to_freq.contains_key(&cur) {
            *num_to_freq.get_mut(&cur).unwrap() += 1;
        }
        else {
            num_to_freq.insert(cur, 1);
        }
    }

    let mut freq_vec: Vec<(i32, i32)> = num_to_freq.into_iter().collect();
    let N = freq_vec.len();
    freq_vec.sort_by_key(|(_, v)| *v);

    println!("freq_vec: {freq_vec:?}");
    println!("freq_vec[N-1]: {:?}", freq_vec[N-1]);
    println!("freq_vec[N-2]: {:?}", freq_vec[N-2]);
    println!("freq_vec[N-3]: {:?}", freq_vec[N-3]);

    println!("Result for part 1 = {}", freq_vec[N-1].0 * freq_vec[N-2].0 * freq_vec[N-3].0);

    println!("freq_vec[0]: {:?}", freq_vec[0]);
    println!("freq_vec[1]: {:?}", freq_vec[1]);
    println!("freq_vec[2]: {:?}", freq_vec[2]);

    println!("Result for part 2 = {}", freq_vec[0].0 * freq_vec[1].0 * freq_vec[2].0);

    Ok(())
}