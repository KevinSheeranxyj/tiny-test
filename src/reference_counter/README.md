

### 多线程 + 抽象接口 + runtime替换
用：
```
Arc<dyn Trait + Send + Sync>
```



### Arc<dyn Trait + Send + Sync>
表示：
```
- 用Arc共享拥有
- 里面装了是某个实现了trait的object
- 这个对象可以跨thread传递(send)
- 也可以被多个thread共享引用访问(sync)
```

换句话说：
> 这是一个可跨线程共享的trait object