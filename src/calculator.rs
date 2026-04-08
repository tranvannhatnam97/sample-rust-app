pub struct Calculator {
    stack: Vec<f64>,
    history: Vec<String>,
}

impl Calculator {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            history: Vec::new(),
        }
    }

    pub fn push(&mut self, value: f64) {
        self.stack.push(value);
    }

    pub fn add(&mut self) -> f64 {
        let (a, b) = self.pop_two();
        let result = a + b;
        self.history.push(format!("{} + {} = {}", a, b, result));
        self.stack.push(result);
        result
    }

    pub fn subtract(&mut self) -> f64 {
        let (a, b) = self.pop_two();
        let result = a - b;
        self.history.push(format!("{} - {} = {}", a, b, result));
        self.stack.push(result);
        result
    }

    pub fn multiply(&mut self) -> f64 {
        let (a, b) = self.pop_two();
        let result = a * b;
        self.history.push(format!("{} * {} = {}", a, b, result));
        self.stack.push(result);
        result
    }

    pub fn divide(&mut self) -> f64 {
        let (a, b) = self.pop_two();
        if b == 0.0 {
            self.history.push(format!("{} / {} = ERROR", a, b));
            self.stack.push(f64::NAN);
            return f64::NAN;
        }
        let result = a / b;
        self.history.push(format!("{} / {} = {}", a, b, result));
        self.stack.push(result);
        result
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    pub fn clear(&mut self) {
        self.stack.clear();
        self.history.clear();
    }

    pub fn peek(&self) -> Option<f64> {
        self.stack.last().copied()
    }

    fn pop_two(&mut self) -> (f64, f64) {
        let b = self.stack.pop().unwrap_or(0.0);
        let a = self.stack.pop().unwrap_or(0.0);
        (a, b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_operations() {
        let mut calc = Calculator::new();
        calc.push(10.0);
        calc.push(5.0);
        assert_eq!(calc.add(), 15.0);

        calc.push(3.0);
        assert_eq!(calc.subtract(), 12.0);
    }

    #[test]
    fn test_divide_by_zero() {
        let mut calc = Calculator::new();
        calc.push(10.0);
        calc.push(0.0);
        assert!(calc.divide().is_nan());
    }

    #[test]
    fn test_history() {
        let mut calc = Calculator::new();
        calc.push(2.0);
        calc.push(3.0);
        calc.add();
        assert_eq!(calc.history().len(), 1);
    }
}
