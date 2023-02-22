fn main(){
    println!("{}", hello())
}

fn hello() -> &'static str{
    return "Hello, World!"
}

#[test]
fn test_hello (){
    let str = hello();
    assert_eq!(str, "Hello, World!")
}