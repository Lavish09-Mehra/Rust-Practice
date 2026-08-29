fn login(username: &str, password: &str) -> Result<String, String>{
    if username == "Lavish" && password == "1234"{
        Ok(String::from("You can enter Boss.."))
    }else{
        Err(String::from("Oops..Wrong Password"))
    }
}
fn main(){
    let user = login("Lavish", "1234");

    match user{
        Ok(user) => println!("Good.. {:?}", user),
        Err(err) => println!("Nope..{:?}", err)
    }
}