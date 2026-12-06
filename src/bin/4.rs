use std::println;

const ANY_CHAR: char = '?';

fn buf_to_vec_vec_char(buf: &str) -> Vec<Vec<char>> {
    let mut res = Vec::new();
    for row in buf.split('\n') {
        if row.is_empty() {
            break;
        }
        let mut cur_row = Vec::new();
        for col in row.chars() {
            cur_row.push(col);
        }
        res.push(cur_row);
    }

    res
}

fn is_looped_str_of_len(mut buf: Vec<char>, loop_len: usize) -> bool {
    let N = buf.len();
    let mut next_idx = loop_len;
    while next_idx < N {
        for i in 0..loop_len {
            let cur_idx = i + next_idx;
            if cur_idx >= N {
                break;
            }

            if buf[i] != ANY_CHAR && buf[cur_idx] != ANY_CHAR && buf[i] != buf[cur_idx] {
                return false;
            }

            // If any of them was '?' then now we have decided their exact value
            if buf[i] == ANY_CHAR && buf[cur_idx] != ANY_CHAR {
                buf[i] = buf[cur_idx];
            }
            if buf[i] != ANY_CHAR && buf[cur_idx] == ANY_CHAR {
                buf[cur_idx] = buf[i];
            }
        }

        next_idx += loop_len;
    }

    true
}

fn min_instructions(buf: Vec<char>) -> usize {
    let N = buf.len();
    // Let's assume we need min number of instructions then keep increasing
    for num_insts in 1..N {
        if is_looped_str_of_len(buf.clone(), num_insts) {
            return num_insts;
        }
    }

    // N will always be the final answer
    N
}

fn total_instructions(buf: &str) -> usize {
    let v = buf_to_vec_vec_char(buf);

    let mut res = 0;
    for buf in v {
        res += min_instructions(buf);
        // println!("res={res}");
    }

    res
}

fn buf_for_part_2(buf: &str) -> Vec<char> {
    let buf = buf_to_vec_vec_char(buf);
    let mut joined_buf = Vec::new();
    for mut b in buf {
        joined_buf.append(&mut b);
    }
    joined_buf
}

fn main() {
    let buf = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
    println!("Result={}", total_instructions(buf));

    let buf = include_str!("input4.txt");
    println!("Result for part 1={}", total_instructions(buf));

    let buf = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
    println!("Result={}", min_instructions(buf_for_part_2(buf)));

    let buf = include_str!("input4.txt");
    println!("Result for part 2={}", min_instructions(buf_for_part_2(buf)));
}