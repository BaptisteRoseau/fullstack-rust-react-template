use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

use crate::parse::ModelInfo;
use crate::{gen_create, gen_delete, gen_patch, gen_read};

/// Expands `#[derive(Crud)]` on one row struct: its CRUD methods and its patch struct.
pub fn expand(input: &DeriveInput) -> TokenStream {
    let model = ModelInfo::from_derive_input(input);

    let struct_ident = &model.struct_ident;

    let create_fn = gen_create::generate(&model);
    let read_fns = gen_read::generate(&model);
    let delete_fn = gen_delete::generate(&model);
    let (patch_struct_and_impl, patch_methods_on_model) = gen_patch::generate(&model);

    quote! {
        impl #struct_ident {
            #create_fn
            #read_fns
            #delete_fn
            #patch_methods_on_model
        }

        #patch_struct_and_impl
    }
}
