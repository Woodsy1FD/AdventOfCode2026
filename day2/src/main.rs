use std::fs::read_to_string;

fn iterator(program: String, encoding: &str) -> usize {
    let mut cursor = program.char_indices();
    cursor.next();

    let mut last: usize = 0;

    for instruction in encoding.chars() {
        let (ind, _) = cursor
            .find(|&(_, c)| c == instruction)
            .expect("ran off the end");
        last = ind;
    }
    last
}

fn build_prog(encoding: &str) -> String {
    let program = "roygbv".repeat(encoding.len());
    program
}

fn idiomatic(encoding: &str) -> usize {
    let mut prog = "roygbv".chars().cycle().enumerate().skip(1);

    let mut last: usize = 0;

    for instruction in encoding.chars() {
        let (ind, _) = prog
            .find(|&(_, c)| c == instruction)
            .expect("ran off the end");
        last = ind;
    }
    last
}

fn main() {
    let input = read_to_string("src/input").unwrap();
    //let input = read_to_string("src/test1").unwrap();
    let encoding = input.trim();
    // store the chars in a set of some description, and use the traversal as some kind of count of index of?
    // only have to traverse forwards, and in doing so, we can get index of the arrival.

    // need to be able to see the next token, where tokens are one of r, o, y, g, b, v
    // basically a traverse is like input.Next(o).
    // and we read indexOf on the final encoding.
    // a traverse is something like 'vvvvv'
    let program: String = build_prog(encoding);

    let mut ans = iterator(program, encoding);
    // expect 3969 as dist

    println!("{}", ans);

    ans = idiomatic(encoding);

    println!("{}", ans);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        const ENCODING: &str = "ror";
        assert_eq!(iterator(build_prog(ENCODING), &ENCODING), 12);
    }

    #[test]
    fn test2() {
        const ENCODING: &str = "roygbv";
        assert_eq!(iterator(build_prog(ENCODING), &ENCODING), 11);
    }

    #[test]
    fn test3() {
        const ENCODING: &str = "vbgyor";
        assert_eq!(iterator(build_prog(ENCODING), &ENCODING), 30);
    }

    #[test]
    fn test4() {
        const ENCODING: &str = "ror";
        assert_eq!(idiomatic(&ENCODING), 12);
    }

    #[test]
    fn test5() {
        const ENCODING: &str = "roygbv";
        assert_eq!(idiomatic(&ENCODING), 11);
    }

    #[test]
    fn test6() {
        const ENCODING: &str = "vbgyor";
        assert_eq!(idiomatic(&ENCODING), 30);
    }
}
