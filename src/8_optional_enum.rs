//optional enum
//
fn main() {
    let i: i32 = 1;
    match sui(i) {
        Some(data) => println!(" the data is {}", data),
        None => println!("Can't find the id "),
    }
    let i2: i32 = 12;
    match sui(i2) {
        Some(data) => println!(" the data is {}", data),
        None => println!("Can't find the id "),
    }
}

fn sui(i: i32) -> Option<i32> {
    if i == 1 {
        return Some(90);
    } else {
        return None;
    }
}
