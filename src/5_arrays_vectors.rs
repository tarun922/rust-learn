// arrays and vectors
fn main() {
    //arrays
    let arr: [u8; 5] = [1, 2, 3, 4, 5];
    println!("{:?}", arr);
    //vector
    //let mut v: Vec<u8> = Vec::new();  --syntax one
    let mut v = vec![1, 2, 3]; //-- syntax  two
    v.push(1);
    v.push(2);
    v.push(3);
    println!("{:?}", v);
}
