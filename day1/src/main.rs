use std::collections::HashMap;
use std::fs::read_to_string;

// improved to use a hashmap, so i dont get random allocations of 0
fn tally(arr: &mut [usize]) -> HashMap<usize, usize> {
    let mut count = HashMap::new();

    // Count the occurrences of each value
    // like foreach, but the & pattern derefs as it loops, so num is usize not &usize
    for &num in arr.iter() {
        // *dereferences, and or_insert is fancy af
        // entry().or_insert() ≈ TryGetValue + set in one step; returns &mut to the slot
        *count.entry(num).or_insert(0) += 1;
    }
    count
}

fn main() {
    // PART 1
    // Theres probably a better way to do this, this seems dumb
    // things that can fail return Result (≈ exceptions), things that might be missing return Option (≈ nullable)
    // unwrap ≈ .Value on a nullable: get the value or crash. Not prod behaviour; see the ? operator
    let input = read_to_string("src/input").unwrap();

    // convert the string to numbers as a Vec (re: List<int>)
    // let mut: immutable by default, the opposite of C#
    // map + collect ≈ Select + ToList; lazy like LINQ, and collect builds whatever type is annotated
    let mut numbers: Vec<usize> = input.lines().map(|line| line.parse().unwrap()).collect();
    // count occurrences
    let counts = tally(&mut numbers);

    // get top 3 counts
    // closure ≈ lambda; a HashMap item is (&K, &V), its KeyValuePair. (a, b) is a tuple, [a, b] an array
    let mut by_freq: Vec<(usize, usize)> = counts.iter().map(|a| (*a.0, *a.1)).collect();
    // ≈ List.Sort(Comparison<T>), in place; b before a makes it descending
    by_freq.sort_by(|a, b| b.1.cmp(&a.1));
    // ≈ C# 8 ranges, and the result is a borrowed view like Span<T>. No ^3, hence len() - 3 below
    let top3 = &by_freq[..3];
    // multiply val of top 3
    println!("{}", top3[0].0 * top3[1].0 * top3[2].0);
    // END PART 1

    // PART 2
    // lol forgot how to slice
    let bot3 = &by_freq[by_freq.len() - 3..];
    // woo i know how to do this now
    println!("{}", bot3[0].0 * bot3[1].0 * bot3[2].0);
    // END PART 2
}
