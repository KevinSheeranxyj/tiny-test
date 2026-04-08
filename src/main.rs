struct Parent<'p> {
    age: u8,
    child: Option<&'p Child>,
}

struct Child {
    age: u8,
}

fn oldest_child<'f>(child1: &'f Child, child2: &'f Child, child3: &'f Child) -> &'f Child {
    if child1.age > child2.age {
        child1
    } else if child2.age > child3.age {
        child2
    } else {
        child3
    }
}

fn main() {
        // let child = Child {age: 10};
        // let parent = Parent {
        //     age: 12,
        //     child: Some(&child),
        // };


    /// ---- lifetime does not live long enough
    // let mut parent = Parent {
    //     age: 34,
    //     child: None,
    // };
    // // inner scope
    // {
    //     let child = Child {age: 10};
    //     parent.child = Some(&child);
    // }

    // println!("Child's age: {} years", parent.child.unwrap().age);


    println!("==========");
    let mut child1 = &Child {
       age: 12 
    };
    let mut child2 = &Child {
        age: 44
    };
    let mut child3 = &Child {
        age: 43
    };
   let oldest_child = oldest_child(child1, child2, child3);
    println!("oldest_child: {}", oldest_child.age);
}