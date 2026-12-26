fn main() {
    //basics
    println!("basics ...");
    
    {
        let  x:f32 = 32.0; //float - 32 bits
        let  y:i32 = 32; //signed int 32 bits 
        println!("{}", x);
        println!("{}", y);
        //strings
        let  z:&str = "hiii bro " ;// fixed string length
        let  a:String = String::from("muhehehe"); // variable lenght string
        println!("{}", z);
        println!("{}", a);
        // tupples
        let b:(i32,&str) = (23,"fahh");
        let b_0 = b.0; // to get value at zeroth index
        let  b_1 = b.1; // to get value at zeroth index
        //destructuring 
        let (b_d1 ,b_d2)=b;
        println!("{}", b_0);
        println!("{}", b_1);
        println!("{}", b_d1);
        println!("{}", b_d2);
    }
    // functions
        {
            println!("\n");
            println!("\n");
        }
    println!("functions ...");
    {
        let a:u8=30;
        let b:u8=50;
        let res = add(a,b);
        println!("{}", res);
    }
    

        {
            println!("\n");
            println!("\n");
        }
    //ownerships
            
    {
        //r1- there is a varible for a value called its owner 
        //r2- and there is a one owner at a time 
        //r3- when owner goes out of the scope the value drops
        let S:String=String::from("HLOW");
        let s2:String = s1; // now the ownership of hlow is trransfered from S to S2
        // it means S dosn't exist now only s2 exists
        // println!("{}",S)  --> this will through error
        println!("{}",s2);
        
        
    }

}

fn add(a:u8,b:u8)->u8{
    return a+b;
    
}
