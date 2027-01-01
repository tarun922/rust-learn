//itretor

fn main() {
    println!("# itretor ");
    let v: Vec<i32> = vec![1, 2, 3, 4];
    for item in v.iter() {
        //here we js giving refrence of the items
        println!("{}", item);
    }
    for item in v.into_iter() {
        // here we giving ownership of the items
        println!("{}", item);
    }
}

/*
 *
 * continue bhai ab dekh bhai ye drawing karne pe bhot lag kar rha hai and canvas ko left right move karane me bhot dikkat aarhi hai bhai drawing   engine ko aur better ka bhai smooth hona chaiye heaviey tasks pe bhi chahe to dsa ke concepts bhi use kar sakta hai
 */
