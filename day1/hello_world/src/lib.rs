use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn hello_macro(_input:TokenStream)->TokenStream{
    let generate=quote!{
        fn display(){
            println!("it is from the display");
        }

        fn proper(){
            println!("it is from the proper");
        }
    };
    generate.into()
}