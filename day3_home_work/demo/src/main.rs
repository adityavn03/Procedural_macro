use macro_impl::Hello;

pub trait Hello{
    fn display(&self);
}
#[derive(Hello)]
struct Student{
    name:String,
    age:i32,
}

fn main(){
    let s=Student{
        name:String::from("messi"),
        age:9,
    };
    s.display();
}
