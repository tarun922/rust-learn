// concept of borrowing
fn main() {
    let s1: String = String::from("hiiiiiiii");
    let size: usize = borrow(&s1); // now we are passing a refrence of s1
    println!("the size of {} is {}", s1, size); // now s1 exist
}

fn borrow(s: &String) -> usize {
    //s takes refrence of s means borrow ownership
    return s.len();
}
