//! Compile-time metadata prototypes for Matrix-GAF.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

/// Adds a type name constant without coupling generated code to a runtime crate.
#[proc_macro_derive(GafType)]
pub fn derive_gaf_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let properties = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields
                .named
                .iter()
                .map(|field| {
                    let field_name = field.ident.as_ref().expect("named field");
                    let field_type = &field.ty;
                    quote!((stringify!(#field_name), stringify!(#field_type)))
                })
                .collect::<Vec<_>>(),
            Fields::Unnamed(fields) => fields
                .unnamed
                .iter()
                .enumerate()
                .map(|(index, field)| {
                    let field_index = syn::Index::from(index);
                    let field_type = &field.ty;
                    quote!((stringify!(#field_index), stringify!(#field_type)))
                })
                .collect(),
            Fields::Unit => Vec::new(),
        },
        _ => {
            return syn::Error::new_spanned(name, "GafType can only be derived for structs")
                .to_compile_error()
                .into();
        }
    };

    quote! {
        impl #impl_generics #name #type_generics #where_clause {
            /// The Rust type name captured by the Matrix-GAF derive macro.
            pub const GAF_TYPE_NAME: &'static str = stringify!(#name);

            /// Static field-name and field-type metadata generated for this type.
            pub const GAF_PROPERTIES: &'static [(&'static str, &'static str)] = &[
                #(#properties),*
            ];
        }
    }
    .into()
}
