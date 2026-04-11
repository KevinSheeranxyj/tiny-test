use std::sync::Arc;

trait PaymentGateway:Send + Sync {
    fn pay(&self, amount: u64) -> bool;
}


struct StripeGateway;
struct MockGateway;


impl PaymentGateway for StripeGateway {
    fn pay(&self, amount: u64) -> bool {
        println!("stripe pay {}", amount);
        true
    }
}

impl PaymentGateway for MockGateway {
    fn pay(&self, amount: u64) -> bool {
        println!("mock pay {}", amount);
        true
    }
} 

struct OrderService {
    gateway: Arc<dyn PaymentGateway>,
}

impl OrderService {
    fn new(gateway: Arc<dyn PaymentGateway> ) -> Self {
        Self {gateway}
    }

    fn checkout(&self, amount: u64) -> Result<(), String> {
        if amount == 0 {
            return Err("amount must be greater than 0".to_string());
        }
        if self.gateway.pay(amount) {
            println!("success");
            Ok(())
        } else {
            Err("payment failed".to_string())
        }
    }
}

pub fn main() {
    let stripe = Arc::new(StripeGateway);
    let service = OrderService::new(stripe);
    service.checkout(1299);
}