//ownerships adv

fn main() {
    let s1: String = get_sui(); // in this the ownership of suiiiii is transfered to s1 from S
    let s2: String = String::from("muhehe"); // s2 got ownership of muhehe
    let s3: String = s2; //now ownership of muhehe is transfered to s3
    // now we can't use s2 because it has been droped
    let s4: String = recive_string(s3); // now s4 will borrow the ownership of muhehe and s3 will be droped
    // now we can't  use s3 because it has been droped

    //to avoid ownership issue
    // we passes the clone of the string in the  function so origiinal owner never drops
    let s5: String = recive_string(s4.clone()); // now s4 never drops

    // at the end only s4 and s1 ,s5 is usable everything else droped since the ownership tranfered
    println!("{}", s1);
    println!("{}", s4);
    println!("{}", s5);
}

fn get_sui() -> String {
    let s: String = String::from("suiiiii"); // S got ownership of suiiiii
    return s;
}

fn recive_string(s: String) -> String {
    // s will borrow the ownership of whater sting is passed
    return s;
}
