mod auth;
mod calculator;
mod inventory;

fn main() {
    // Auth demo
    let mut auth = auth::AuthService::new("s3cret_key");
    auth.register("nam", "password123");
    auth.register("admin", "admin456");

    match auth.login("nam", "password123") {
        Some(token) => println!("Login OK, token: {}", token),
        None => println!("Login failed"),
    }

    // Calculator demo
    let mut calc = calculator::Calculator::new();
    calc.push(10.0);
    calc.push(3.0);
    println!("10 + 3 = {}", calc.add());
    println!("10 - 3 = {}", calc.subtract());
    println!("10 * 3 = {}", calc.multiply());
    println!("10 / 3 = {:.2}", calc.divide());
    println!("History: {:?}", calc.history());

    // Inventory demo
    let mut inv = inventory::Inventory::new();
    inv.add_product("Laptop", 999.99, 10);
    inv.add_product("Mouse", 29.99, 50);
    inv.add_product("Keyboard", 79.99, 30);

    inv.sell("Laptop", 2).unwrap();
    inv.restock("Mouse", 20).unwrap();

    println!("\nInventory:");
    for product in inv.list_products() {
        println!("  {} - ${:.2} (stock: {})", product.name, product.price, product.stock);
    }
    println!("Total value: ${:.2}", inv.total_value());
}
