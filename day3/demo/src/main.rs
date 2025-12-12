use hello_drive::Hello;
pub trait Hello{
    fn display(&self);
}

#[derive(Hello)]
struct Name{
    name:String,
    age:i32,
}

fn main(){
    let s=Name{
        name:String::from("messi"),
        age:9,
    };
    s.display();
}