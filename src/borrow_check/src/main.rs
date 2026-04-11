struct Cache<T> {
    data: Option<T>,
    loader: Box<dyn Fn(), T>,
}

impl<T> Cache<T> {
    fn get(&mut self) -> &T {
        if self.data.is_none() {
            self.data = Some((self.loader));
        }
        self.data.as_ref().unwrap();
    }
}

fn main() {
    println!("Hello, world!");
}
