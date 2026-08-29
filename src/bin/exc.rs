fn calc_opt(a: f64, b: f64, opt: char) -> Result<f64, String> {
    match opt {
        '+' => {
            Ok(a + b)
        }

        '-' => {
            Ok(a - b)
        }

        '*' => {
            Ok(a * b)
        }

        '/' => {
            if b == 0.0 {
                Err(String::from("Cannot divide by zero"))
            } else {
                Ok(a / b)
            }
        }

        _ => {
            Err(String::from("Invalid operator"))
        }
    }
}

fn main() {
    let result = calc_opt(10.0, 5.0, '+');

    match result {
        Ok(value) => println!("Answer: {}", value),
        Err(error) => println!("Error: {}", error),
    }
}