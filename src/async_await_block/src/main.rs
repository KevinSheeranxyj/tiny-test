use std::task::Waker;

//
// ========== TimerFuture ==========
// 一个最小的“定时器 future”：
// - 第一次 poll 时，如果时间还没到，返回 Pending
// - 后台线程 sleep 到点后，调用 waker.wake()
// - executor 再次 poll 时，返回 Ready
//

struct TimeFuture {
    shared_data: Arc<Mutex<SharedState>>,
}

struct SharedState {
    completed: bool,
    waker: Option<Waker>,
}


impl TimerFuture {
    fn new(duration: Duration) -> Self {
        let shared_data = Arc::new(Mutex::new(SharedState {
            completed: false,
            wake: None,
        }));

    let thread_shared_state = Arc::clone(&shared_data);

    thread::spawn(move || {
        thread::sleep(duration);

        let mut state = thread_shared_state.lock().unwrap();
        state.completed = true;

        //  时间到了，通知 executor：这个 future 可以继续 poll 了
        if let Some(waker) = state.wake.take() {
            wake.wake();
        }
    });
    Self {
        shared_data
    }
}
}


struct Executor {

}

struct Spawner {

}

impl Spawner {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        let future = Box::pin(future);
    }
}

impl Executor {
   fn execute() {

   } 
}


fn new_executor_and_spawner() -> (Executor, Spawner) {



}



fn main() {
    let (executor, spawner) = new_executor_and_spawner();
    spawner.spawn();
}
