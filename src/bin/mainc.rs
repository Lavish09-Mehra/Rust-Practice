#[derive(Debug)]
enum OrderStatus {
    Pending,
    Shipped,
    Delay,
    Cancelled,
}
#[derive(Debug)]
struct Products {
    id: u32,
    product_name: String,
    price: f64,
    quantity: u32,
    status: OrderStatus,
}
impl Products {
    fn total_price(&self) -> f64 {
        self.price * self.quantity as f64
    }
}

fn main() {
    let product = Products {
        id: 1,
        product_name: String::from("Laptop"),
        price: 129.99,
        quantity: 7,
        status: OrderStatus::Delay,
    };

    let total = product.total_price();
    println!("Total Price: {:?}", total);
}