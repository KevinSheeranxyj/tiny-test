
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    let mut handles = vec![];
    for n in 0..3 {
        let data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            let mut d = data.lock().unwrap();
            d.push(n);
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }

}
