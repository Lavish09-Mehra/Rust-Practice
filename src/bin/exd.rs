struct User {
    username: String,
}

fn get_user(id: u32) -> Result<User, String> {
    if id == 1 {
       Ok(User {
    username: String::from("Lavish"),
})
    } else {
        Err(String::from("Enter a Valid name"))
    }
}

fn get_username(id: u32) -> Result<String, String> {

    let user = get_user(id)?;

    Ok(user.username)
}

fn main() {

    let result = get_username(1);

    match result {
        Ok(username) => println!("Username: {}", username),
        Err(error) => println!("Error: {}", error),
    }
}