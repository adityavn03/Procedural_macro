use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input,DeriveInput};

#[proc_macro_derive(Hello)]
pub fn derive_hello(input:TokenStream)->TokenStream{
    let ast=parse_macro_input!(input as DeriveInput);

    let name=ast.ident;

    let expend=quote!{
        impl Hello for #name{
            fn display(&self){
                println!("it from the derive macros {} {}",self.name,self.age);
            }
        }
    };
    expend.into()
}