use std::fs;

fn main() {
    let input = fs::read_to_string("src/inputs/day01.txt").expect("Input file not found");

    let body: Vec<&str> = input.lines().collect();
    // println!("{:?}", body);

    let mut left_num: Vec<i64> = Vec::new();
    let mut right_num: Vec<i64> = Vec::new();

    for line in body {
        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() != 2 {
            eprintln!("uexpected line of format : {}", line);
            continue;
        }

        let left: i64 = parts[0]
            .parse()
            .expect("error while parsing the str to left num ");
        let right: i64 = parts[1]
            .parse()
            .expect("error while parsing the str to right num ");

        left_num.push(left);
        right_num.push(right);
    }

    left_num.sort();
    right_num.sort();

    //     println!(
    //         " ====================================================================
    // left array :{:?}
    // ==================================================================================",
    //         left_num
    //     );
    //     println!(
    //         "=============================================================================
    // right array :{:?}
    // ==========================================================================================",
    //         right_num
    //     );

    let mut difference: Vec<i64> = Vec::new();

    let mut total = 0;

    for i in 0..left_num.len() {
        let diff = (left_num[i] - right_num[i]).abs();
        difference.push(diff);

        total += diff;
    }
    // println!("differences :{:?}", difference);
    println!("sum of differences : {}", total);
}
