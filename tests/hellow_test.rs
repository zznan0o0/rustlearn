//cargo test hellow # 执行一整个模块
#[cfg(test)]
mod hellow_test{
    //cargo test hellow_test_print1 -- --nocapture
    #[test]
    fn hellow_test_print1(){
        println!("hellow world");
    }
    //cargo test hellow_test_print2 -- --nocapture
    #[test]
    fn hellow_test_print2(){
        println!("hellow world2");
    }
}