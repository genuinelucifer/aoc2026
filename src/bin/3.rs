use std::println;

const NODE : char = '#';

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

fn num_squares(buf: &str) -> i32 {
    let matrix = buf_to_vec_vec_char(buf);
    let M = matrix.len();
    let N = matrix[0].len();

    let mut res = 0;
    for i in 0..M {
        for j in 0..N {
            // squares with top left corner at (i, j)
            if matrix[i][j] != NODE {
                continue;
            }

            let mut k = i + 1;
            let mut l = j + 1;
            while k < M && l < N {
                // square with bottom right corner at (k, l)
                if matrix[k][l] == NODE && matrix[i][l] == NODE && matrix[k][j] == NODE {
                    res += 1;
                }

                k += 1;
                l += 1;
            }
        }
    }
    res
}

fn num_parallelograms(buf: &str) -> i32 {
    let matrix = buf_to_vec_vec_char(buf);
    let M = matrix.len();
    let N = matrix[0].len();
    let O = M.min(N);

    let mut res = 0;
    for i in 0..M {
        for j in 0..N {
            // squares with top left corner at (i, j)
            if matrix[i][j] != NODE {
                continue;
            }

            for side_length in 1..=O {
                for skew in 0..side_length {
                    let right = side_length - skew;
                    let down = skew;

                    // Parallelograms of points at manhatten distance side_length
                    let p1r = i + down;
                    let p1c = j + right;

                    let p2r = p1r + right;
                    let p2c = p1c - down;

                    let p3r = p2r - down;
                    if p2c < right {
                        break;
                    }
                    let p3c = p2c - right;

                    if p1r < M && p2r <M && p3r < M && p1c<N && p2c<N && p3c<N {
                        if matrix[p1r][p1c] == NODE && matrix[p2r][p2c] == NODE && matrix[p3r][p3c] == NODE {
                            res += 1;
                        }
                    }
                }
            }
        }
    }
    res
}

fn main() {
    let buf = "#...#\n.....\n.....\n.....\n#...#";
    println!("Result = {}", num_squares(buf));
    let buf = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
    println!("Result = {}", num_squares(buf));
    let buf = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
    println!("Result = {}", num_squares(buf));
    let buf = "#####\n#####\n#####\n#####\n#####";
    println!("Result = {}", num_squares(buf));

    let buf = include_str!("input3.txt");
    println!("Result for part 1 = {}", num_squares(buf));


    let buf = "..#..\n.....\n#...#\n.....\n..#..";
    println!("Result = {}", num_parallelograms(buf));
    let buf = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";
    println!("Result = {}", num_parallelograms(buf));
    let buf = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
    println!("Result = {}", num_parallelograms(buf));
    let buf = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
    println!("Result = {}", num_parallelograms(buf));
    let buf = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
    println!("Result = {}", num_parallelograms(buf));

    let buf = include_str!("input3.txt");
    println!("Result for part 2 = {}", num_parallelograms(buf));
}


// . . . . . . . . .
// . . . . . . . . . 
// . . . # . . . # .
// . . . . . . . . .
// . . . . . . . . .
// . . . . . . . . .
// . . . # . . . # .
// . . . . . . . . .
// . . . . . . . . .

// . . . . . . . . .
// . . . . . . . . . 
// . . . # . . . . .
// . . . . . . # . .
// . . . . . . . . .
// . . # . . . . . .
// . . . . . # . . .
// . . . . . . . . .
// . . . . . . . . .

// . . . . . . . . .
// . . . . . . . . . 
// . . . # . . . . .
// . . . . . . . . .
// . # . . . # . . .
// . . . . . . . . .
// . . . # . . . . .
// . . . . . . . . .
// . . . . . . . . .

// . . . . . . . . .
// . . . . . . . . . 
// . . . # . . . . .
// # . . . . . . . .
// . . . . . . . . .
// . . . . # . . . .
// . # . . . . . . .
// . . . . . . . . .
// . . . . . . . . .