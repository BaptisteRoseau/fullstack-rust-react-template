mod derive;
mod gen_create;
mod gen_delete;
mod gen_patch;
mod gen_read;
mod parse;
mod table_name;
mod type_mapping;

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(Crud)]
pub fn derive_crud(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    derive::expand(&input).into()
}
