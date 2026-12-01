/// Returns a Vec<usize, String> of most significant occurances, copies data and is inefficient
/// returned vec is max size(3)
/// O(N)
fn get_most_significant_occurences(path: &str) -> Vec<(usize,String)> {
    let mut data = crate::common::read_file(path).expect("oops");
    let mut t: Vec<(usize, String)> = Vec::new();

    data.sort(); // Asc by default 

    for i in 0..data.len()-1 {
        let itemcount = data.iter().filter(|x| **x == data[i]).count();
        t.push( (itemcount, data[i].to_owned()) );
    }

    t.dedup();
    t.sort();
    t.split_at(t.len()-3).1.into()
}


/// Returns a Vec<usize, String> of least significant occurances, copies data and is inefficient
/// returned vec is max size(3)
/// O(N)
fn get_least_significant_occurences(path: &str) -> Vec<(usize,String)> {
    let mut data = crate::common::read_file(path).expect("oops");
    let mut t: Vec<(usize, String)> = Vec::new();

    data.sort(); // Asc by default 

    for i in 0..data.len()-1 {
        let itemcount = data.iter().filter(|x| **x == data[i]).count();
        t.push( (itemcount, data[i].to_owned()) );
    }

    t.dedup();
    t.sort();
    t.split_at(3).0.into()
}

/// Solves day 1
pub fn solve() {
    let t = crate::day_one::get_most_significant_occurences("data/day_one_input.txt");
    let mul = {
        let b = t[0].1.parse::<i32>().unwrap() *
        t[1].1.parse::<i32>().unwrap() *
        t[2].1.parse::<i32>().unwrap();
        b
    };
    println!("most significant data {:?}", t);
    println!("when multiplied {:?}", mul);
    let p = crate::day_one::get_least_significant_occurences("data/day_one_input.txt");
    let mul = {
        let b = p[0].1.parse::<i32>().unwrap() *
        p[1].1.parse::<i32>().unwrap() *
        p[2].1.parse::<i32>().unwrap();
        b
    };
    println!("least significant data {:?}", p);
    println!("when multiplied {:?}", mul);
}
