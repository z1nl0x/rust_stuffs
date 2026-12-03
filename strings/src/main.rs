// fn main() {
//     let mut s = String::from("hello");

//     s.push_str(", world!");

//     println!("{s}");
// }

fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1);

    println!("The length of '{s1}' is {len}.");
}

fn calculate_length(s: &String) -> usize {
    s.len()
}
