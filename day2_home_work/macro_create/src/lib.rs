use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input,LitStr,LitInt,Token};
use syn::parse::{Parse,ParseStream};

struct MessageInput{
    msg:LitStr,
    val:LitInt,
}

impl Parse for MessageInput{
    fn parse(input:ParseStream)->syn::Result<Self>{
        let msg:LitStr=input.parse().expect("err");
        input.parse::<Token![,]>()?;
        let val:LitInt=input.parse()?;
        Ok(MessageInput {msg,val})
    }

}

#[proc_macro]
pub fn macro_generate(input:TokenStream)->TokenStream{
    let MessageInput{msg,val}=parse_macro_input!(input as MessageInput);
    let msg_value=msg.value();
    let count_value:usize=val.base10_parse().unwrap();
    let expand=quote!{
        fn repeat(){
            for _ in 0..#count_value{
                println!("{}",#msg_value);
            }
        }
    };
    expand.into()


}