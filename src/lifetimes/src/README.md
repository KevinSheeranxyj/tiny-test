### Arc<dyn Trait + Send + Sync>
本质上：
>>一个thread safe, 可共享拥有的, 支持runtime多态的抽象对象


### Mutex<T>
意思是：
>>不管是读还是写，同一时刻都只能由一个线程拿到锁

### RwLock<T>
意思是：
>>可以同时有多个读，或者一个写
>>但读和写不能同时发生

也就是"读写分离锁", refer to cache inquiry demo