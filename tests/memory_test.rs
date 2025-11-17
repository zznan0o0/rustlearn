#[cfg(test)]
mod memory_test {
    #[test]
    fn memory_test_basic() {
        //基本类型都是copy类型不会被消耗
        //数组和元组如果成员是基本类型则不会被消耗
        let a = 1;
        let b = a ;
        println!("a:{}", a);
        println!("b:{}", b);
        //string 不是基本类型会被消耗
        //string 不能是copy类型实现原因数据放在堆、非简单廉价复制
        //如果string是copy类型则离开作用域未导致c、d双重释放内存
        let c = String::from("hello");
        let d = c;
        //不想消耗应该使用clone
        let e = d.clone();
        //后续不能使用c因为c已经被消耗
        // println!("c:{}", c); //value borrowed here after move
        println!("d:{}", d);
        println!("e:{}", e);
    }
    #[test]
    fn memory_test_basic_ref(){
        let a : String = String::from("hello");
        //b引用a（借用），b用几次都不会消耗
        let b = &a;
        println!("b:{}", b);
        println!("b2:{}", b);
        println!("a:{}", a);
        //println!只是借用，不会消耗
        println!("a:{}", a);
        //被借用的变量不能被消耗
        //let c = a; cannot move out of `a` because it is borrowed

        println!("b3:{}", b);
        //作用域结束回收a、b
    }
    #[test]
    fn memory_test_basic_ref_mut(){ 
        let mut a : String = String::from("hello");
        let b = &mut a;
        println!("b:{}", b);
        *b = String::from("world");
        println!("b:{}", b);//world
        //借用期间无法被使用a
        println!("a:{}", a);//world
        //把下面注释了相当于上上面过后b是最后一次使用已经释放b便可用a了
        // println!("b:{}", b);
    }
    #[test]
    fn memory_test_basic_ref_mut_fn(){
        //基本类型都是copy类型不会被消耗，所以用String测试
        let mut a: String = String::from("a");
        let b: String = String::from("b");
        let c: String = String::from("c");
        let d: String = String::from("d");
        let mut e : &str = &d;
        addad_str(&mut a, &b, c,  &mut e);

        println!("a:{}", a);
        println!("b:{}", b);
        // println!("c:{}", c); c非引用会被消耗被消耗
        println!("d:{}", d);
        println!("e:{}", e);

    }
    fn addad_str(a : &mut String, b : &str, c : String, d :&mut &str){
        //栈上放指针
        //堆上放内容
        //修改a操作指针不变，堆内容变化（地址是否变化取决内存大小是否变化）
        // *a = String::from("123"); 可以用*重新赋值
        a.push_str(b);
        //b是不可变引用不能被修改只能使用
        //c是非引用函数作用域结束会被消耗
        //d是可变引用(可以修改修改指针指向的指针地址c的说法)
        //&mut &str 是俩层引用，&str是一层他指向最终内容地址，&mut指向&str,d就是&mut这一层
        //当你修改d时是从&mut指向&str1换成了&mut指向&str2
        /*
            let s = "hello";
            let r2: &mut &str = &mut r1;    // &mut &str
            let r3: &mut &mut &str = &mut r2; // &mut &mut &str
            let r4: &mut &mut &mut &str = &mut r3; // 继续...
         */
        *d = "d1";
        println!("a:{}", a);
        println!("b:{}", b);
        println!("c:{}", c);
        println!("d:{}", d);
    }

    #[test]
    fn memory_test_address() {
        let mut s = String::with_capacity(10); // 预分配容量 10
        s.push_str("hello"); // len=5, cap=10

        println!("Before push:");
        println!("Stack addr: {:p}", &s);
        println!("Heap ptr:   {:p}", s.as_ptr());
        println!("Len: {}, Cap: {}", s.len(), s.capacity());

        // 再追加 " world!"（7 字节），总长 = 5+7=12 > 10 → 会扩容！
        s.push_str(" world!");

        println!("\nAfter push:");
        println!("Stack addr: {:p}", &s);      // ✅ 不变
        println!("Heap ptr:   {:p}", s.as_ptr()); // ❗ 很可能变了
        println!("Len: {}, Cap: {}", s.len(), s.capacity());
    }

    #[test]
    fn memory_test_basic2(){
        //基本类型一般就不用&和mut了他是零成本复制
        //不用& mut维护基本类型的代码简洁性
        //除非要修改引用指向的变量类似特殊理由操作
        let a = 1;
        pl(a);
        println!("{}", a);

    }

    fn pl(a : i32){
        println!("{}", a);
    }

}