use std::io;

fn check_age(age: u32) -> Result<String, String>{
    if age < 18{
        Err(String::from("You Must be 18+ to enter.."))
    }else {
        Ok(String::from("You can enter.."))
    }
}

fn main(){

    let mut age = String::new();
    println!("Enter Your age: ");
    io::stdin()
    .read_line(&mut age)
    .expect("Enter valid age");

    let res: u32 = age.trim().parse().expect("Not Valid..");
    let result = check_age(res);
    println!("You are: {:?}", res);
    println!("{:?}", result);

}