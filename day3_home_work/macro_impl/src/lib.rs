use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input,DeriveInput};


#[proc_macro_derive(Hello)]

pub fn derve_macro(input:TokenStream)->TokenStream{
    let parsed_input=parse_macro_input!(input as DeriveInput);
    let name=parsed_input.ident;
    
    let fields=match parsed_input.data{
        syn::Data::Struct(ref s)=>&s.fields,
        _=>panic!("Hello can be only derived for struct"),
    };

    let field_name:Vec<_>=fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();
    let expand=quote!{
        impl Hello for #name{
            fn display(&self){
                println!("{} {{",stringify!(#name));

                #(
                    println!("{} :  {:?}", stringify!(#field_name),self.#field_name);
                )*
                println!("}}");

            }
        }
    };
    expand.into()
}
