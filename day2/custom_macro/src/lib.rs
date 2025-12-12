use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input,LitStr};

#[proc_macro]
pub fn custom_macro(input:TokenStream)->TokenStream{
    let name=parse_macro_input!(input as LitStr);
    

    let name_value=name.value();

    let expand=quote!{
        fn greet(){
            println!("{}",#name_value);
        }
    };

    expand.into()




}