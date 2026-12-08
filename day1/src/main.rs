use std::fs::read_to_string;

fn tally(arr: &mut [usize], max_value: usize) -> Vec<usize> {
    let mut count = vec![0; max_value + 1];

    // Count the occurrences of each value
    for &num in arr.iter() {
        count[num] += 1;
    }
    count
}

fn main() {
    // PART 1
    // Theres probably a better way to do this, this seems dumb
    // Rust always returns things as results, which is why you end up unwrapping (this is not prod behaviour because it can panic if its illegal)
    let input = read_to_string("src/input").unwrap();

    // convert the string to numbers as a Vec (re: List<int>)
    let mut numbers: Vec<usize> = input.lines().map(|line| line.parse().unwrap()).collect();
    let max = *numbers.iter().max().unwrap();
    // count occurrences
    let counts = tally(&mut numbers, max);

    // get top 3 counts
    let mut by_freq: Vec<(usize, usize)> = counts.iter().copied().enumerate().collect();
    by_freq.sort_by(|a, b| b.1.cmp(&a.1));
    let top3 = &by_freq[..3];
    // multiply val of top 3
    println!("{}", top3[0].0 * top3[1].0 * top3[2].0);
    // END PART 1

    // PART 2
    // For some ungodly reason, the sequence has 1000 records... so dumb, so i gotta drop any 0 answers
    by_freq.retain(|&(_, count)| count > 0);
    // lol forgot how to slice
    let bot3 = &by_freq[by_freq.len() - 3..];
    // woo i know how to do this now
    println!("{}", bot3[0].0 * bot3[1].0 * bot3[2].0);
    // END PART 2
}
