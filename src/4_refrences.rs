// refrences
fn main() {
    let mut a: u32 = 7;
    let b = &mut a; // b is taking refrence of a

    *b = *b + 1; // * = derefrencing

    println!(",b={}", b); // a will update and b is same as a

    //dangling refrence
    let refrence_to_nothing = refrence(); // now this got refrence to nothing js like dangling pointers
    println!("{}", refrence_to_nothing);
}

fn refrence() -> &String {
    let s: String = String::from("tera kuch nhi hoga ");
    return &s; //since s will be droped because its lifetime scope will end
}
