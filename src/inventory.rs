use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Product {
    pub name: String,
    pub price: f64,
    pub stock: u32,
}

pub struct Inventory {
    products: HashMap<String, Product>,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            products: HashMap::new(),
        }
    }

    pub fn add_product(&mut self, name: &str, price: f64, stock: u32) -> bool {
        if self.products.contains_key(name) {
            return false;
        }
        self.products.insert(
            name.to_string(),
            Product {
                name: name.to_string(),
                price,
                stock,
            },
        );
        true
    }

    pub fn sell(&mut self, name: &str, quantity: u32) -> Result<f64, String> {
        let product = self
            .products
            .get_mut(name)
            .ok_or_else(|| format!("Product '{}' not found", name))?;

        if product.stock < quantity {
            return Err(format!(
                "Insufficient stock: {} available, {} requested",
                product.stock, quantity
            ));
        }

        product.stock -= quantity;
        let total = product.price * quantity as f64;
        Ok(total)
    }

    pub fn restock(&mut self, name: &str, quantity: u32) -> Result<(), String> {
        let product = self
            .products
            .get_mut(name)
            .ok_or_else(|| format!("Product '{}' not found", name))?;

        product.stock += quantity;
        Ok(())
    }

    pub fn list_products(&self) -> Vec<&Product> {
        let mut products: Vec<&Product> = self.products.values().collect();
        products.sort_by(|a, b| a.name.cmp(&b.name));
        products
    }

    pub fn total_value(&self) -> f64 {
        self.products
            .values()
            .map(|p| p.price * p.stock as f64)
            .sum()
    }

    pub fn find_by_name(&self, name: &str) -> Option<&Product> {
        self.products.get(name)
    }

    pub fn remove_product(&mut self, name: &str) -> bool {
        self.products.remove(name).is_some()
    }

    pub fn product_count(&self) -> usize {
        self.products.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_sell() {
        let mut inv = Inventory::new();
        inv.add_product("Widget", 9.99, 100);

        let total = inv.sell("Widget", 5).unwrap();
        assert!((total - 49.95).abs() < 0.01);
        assert_eq!(inv.find_by_name("Widget").unwrap().stock, 95);
    }

    #[test]
    fn test_insufficient_stock() {
        let mut inv = Inventory::new();
        inv.add_product("Rare Item", 999.99, 1);
        assert!(inv.sell("Rare Item", 5).is_err());
    }

    #[test]
    fn test_total_value() {
        let mut inv = Inventory::new();
        inv.add_product("A", 10.0, 5);
        inv.add_product("B", 20.0, 3);
        assert!((inv.total_value() - 110.0).abs() < 0.01);
    }
}
