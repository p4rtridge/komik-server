use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::Visibility;

#[derive(Default)]
struct Attributes {
    omit_axum: bool,
}

impl Parse for Attributes {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut attributes = Self::default();
        let punctuated = Punctuated::<syn::Ident, syn::Token![,]>::parse_terminated(input)?;

        for ident in punctuated {
            if ident == "omit_axum" {
                attributes.omit_axum = true;
            } else {
                return Err(syn::Error::new(
                    ident.span(),
                    format!("Unknown attribute: {ident}"),
                ));
            }
        }

        Ok(attributes)
    }
}

pub fn expand(attrs: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    let attributes = syn::parse2::<Attributes>(attrs)?;
    let mut parsed_struct = syn::parse2::<syn::ItemStruct>(input)?;
    let attrs = parsed_struct.attrs.clone();

    let struct_name = parsed_struct.ident.clone();
    let inner_struct_name = format_ident!("{struct_name}Inner");

    let axum_from_ref_impls = if attributes.omit_axum {
        TokenStream::new()
    } else {
        expand_axum_from_ref(&parsed_struct)
    };

    parsed_struct.ident = inner_struct_name.clone();
    parsed_struct.vis = Visibility::Public(syn::Token![pub](parsed_struct.span()));

    let output = quote! {
        #parsed_struct

        #[derive(Clone)]
        #(#attrs)*
        pub struct #struct_name(::komik_derive::triomphe::Arc<#inner_struct_name>);

        #axum_from_ref_impls

        impl ::core::ops::Deref for #struct_name {
            type Target = #inner_struct_name;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl From<#inner_struct_name> for #struct_name {
            fn from(inner: #inner_struct_name) -> Self {
                Self(::komik_derive::triomphe::Arc::new(inner))
            }
        }
    };

    Ok(output)
}

pub fn expand_axum_from_ref(parsed_struct: &syn::ItemStruct) -> TokenStream {
    let struct_name = &parsed_struct.ident;

    let impls: Vec<TokenStream> = parsed_struct
        .fields
        .iter()
        .filter_map(|field| {
            let field_name = field.ident.as_ref()?;
            let field_ty = &field.ty;

            Some(quote! {
                impl axum::extract::FromRef<#struct_name> for #field_ty {
                    fn from_ref(input: &#struct_name) -> Self {
                        input.#field_name.clone()
                    }
                }
            })
        })
        .collect();

    quote! {
        #(#impls)*
    }
}
