#[cfg(test)]
mod basic_test{
    #[test]
    fn basic_test_int(){
        //整形溢出debug会报错、打包发布后会被二进制补码包裹（结果可能错误应该依赖）
        //没有指定默认i32、如果有上下文会根据上下文推导
        // 8 位	
        let num_i8 : i8 = 127;
        let num_u8 : u8 = 255;

        // 16 位
        // i16	u16
        let num_i16 : i16 = 32767;
        let num_u16 : u16 = 65535;	
        // 32 位	i32	u32
        let num_i32 : i32 = 2147483647;
        let num_u32 : u32 = 4294967295;

        // 64 位	i64	u64
        let num_i64 : i64 = 9223372036854775807;
        let num_u64 : u64 = 18446744073709551615;
        // 128 位	i128	u128
        let num_i128 : i128 = 170141183460469231731687303715884105727;
        let num_u128 : u128 = 340282366920938463463374607431768211455;
        // arch	isize	usize
        //isize 的大小（字节数）在运行时与当前平台的指针大小相同 32 4字节，64 8字节
        let num_isize : isize = 9223372036854775807;
        let num_usize : usize = 18446744073709551615;

        println!("i8: {}, u8: {}", num_i8, num_u8);
        println!("i16: {}, u16: {}", num_i16, num_u16);
        println!("i32: {}, u32: {}", num_i32, num_u32);
        println!("i64: {}, u64: {}", num_i64, num_u64);
        println!("i128: {}, u128: {}", num_i128, num_u128);
        println!("isize: {}, usize: {}", num_isize, num_usize);


    }
    #[test]
    fn basic_test_float(){ 
        //默认f64
        let num_f32 : f32 = 3.14;
        let num_f64 : f64 = 3.14;

        println!("f32: {}, f64: {}", num_f32, num_f64);
    }
    #[test]
    fn basic_test_bool(){
        let bool_true : bool = true;
        let bool_false= false;
        println!("bool_true: {}, bool_false: {}", bool_true, bool_false);

    }
    #[test]
    fn basic_test_char(){
        /*
         * 小数据放栈 如 char 
         * 大数据放堆 如 String
         * static 或 const 变量 静态存储区
         * 动态大小类型（DST）必须通过指针间接存储（指针在栈，数据在堆或静态区）
         * 类型是 String / Vec / Box / Rc / Arc	结构体在栈，数据在堆
         * 
         */

        //字符（4字节）和字符串
        let char_a : char = 'a';
        //字符串
        let mut s: String = String::from("Hello");
        s.push_str(", world!");
        s.push('!'); // 可以追加 char
        //字符串引用不可变
        let s1: &str = "你好，Rust！";
        let slice: &str = &s[0..5]; // 从 String 切出 &str
        println!("char_a : {}, s: {}, s1: {}, slice: {}", char_a, s, s1, slice)
    }

    #[test]
    fn basic_test_tuple(){
        //元组
        let tup: (i32, f64, char, &str) = (500, 6.4, 'a', "你好");
        let (x, y, z, w) = tup;
        println!("x: {}, y: {}, z: {}, w: {}", x, y, z, w);
        println!("tuple: {:?}", tup);
        println!("0: {}, 1: {}, 2: {}, 3: {}", tup.0, tup.1, tup.2, tup.3);
    }
    #[test]
    fn basic_test_array(){
        //数组长度固定
        let arr: [i32; 5] = [1, 2, 3, 4, 5];
        for i in arr{
            println!("i: {}", i);
        }
        println!("arr: {:?}", arr);
        println!("0: {}", arr[0]);
    }
    #[test]
    fn basic_test_vector(){
        let mut vec = vec![1, 2, 3, 4, 5];
        vec.push(6);
        vec.push(4);
        //for in 会消耗vec
        for i in &mut vec{
            *i += 1;
        }   
        for i in &vec   {
            println!("i: {}", i)
        }
        println!("vec: {:?}", vec);
        println!("vec0: {}", vec[0]);

    }

}

