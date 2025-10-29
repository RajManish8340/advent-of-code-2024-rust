use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let client = Client::new();

    let response = client
        .get("https://adventofcode.com/2024/day/1/input")
        .header("Cookie", "_ga=GA1.2.2087468424.1760863256; session=53616c7465645f5f87e020e7a0e162ede089b4ff8281aaa08cdce8f3807ba6b5ae29c688e546f7f8255e37f558835b445c17a5d8a691d6e24f2f05f2ea2702fb; _gid=GA1.2.695645053.1761679336; _ga_MHSNPJKWC7=GS2.2.s1761679336$o4$g1$t1761679340$j56$l0$h0"
        )
        .send()
        .await?;

    let text = response.text().await?;
    let body: Vec<&str> = text.lines().collect();
    println!("{:?}", body);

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

    println!(
        " ====================================================================
            left array :{:?}
==================================================================================",
        left_num
    );
    println!(
        "=============================================================================
right array :{:?}
==========================================================================================",
        right_num
    );

    let mut difference: Vec<i64> = Vec::new();

    let mut total = 0;

    for i in 0..left_num.len() {
        let diff = (left_num[i] - right_num[i]).abs();
        difference.push(diff);

        total += diff;
    }
    println!("differences :{:?}", difference);
    println!("sum of differences : {}", total);

    Ok(())
}
