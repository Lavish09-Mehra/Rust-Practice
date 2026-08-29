
#[derive(Debug)]

struct Product {
    product_name: String,
    price: f64,
    quantity: u32,
}

impl Product {

    // Create a new product
    fn new(product_name: String, price: f64, quantity: u32) -> Product {
        Product {
            product_name,
            price,
            quantity,
        }
    }

    // Calculate total value of current stock
    fn total_price(&self) -> f64 {
        self.price * self.quantity as f64
    }

    // Add more items to stock
    fn add_stock(&mut self, amount: u32) {
        self.quantity += amount;
    }

    // Remove items from stock
    fn remove_stock(&mut self, amount: u32) {
        if amount <= self.quantity {
            self.quantity -= amount;
        } else {
            println!("Not enough stock!");
        }
    }
}

fn main() {

    let mut cart = Product::new(
        String::from("Mouse"),
        19.99,
        2,
    );

    println!("Product: {}", cart.product_name);
    println!("Price: {}", cart.price);
    println!("Quantity: {}", cart.quantity);

    // Total price
    println!("Total value: {}", cart.total_price());

    // Add 5 items
    cart.add_stock(5);

    println!("\nAfter adding 5:");
    println!("Quantity: {}", cart.quantity);

    // Remove 3 items
    cart.remove_stock(3);

    println!("\nAfter removing 3:");
    println!("Quantity: {}", cart.quantity);

    // Try removing too many
    cart.remove_stock(10);

    println!("\nFinal quantity: {}", cart.quantity);
}

