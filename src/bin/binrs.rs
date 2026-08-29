fn new(a: f64, b: f64) -> Result<f64, String>{
    if b == 0.0{
        Err(String::from("You can't divide by Zero.."))
    }   else{
        Ok (a / b)
    }
}
fn main(){
    let result = new(12.8, 7.90);
    let res = result.unwrap();
    println!("{:.2?}", res);
}