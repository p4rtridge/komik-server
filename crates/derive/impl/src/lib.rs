mod service;

#[proc_macro_attribute]
pub fn komik_service(
    attrs: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    match service::expand(attrs.into(), input.into()) {
        Ok(out) => out.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::service::expand;
    use quote::quote;

    #[test]
    fn komik_service() {
        let attrs = quote! {};
        let input = quote! {
            struct MyStruct {
                field: String,
            }
        };

        let expected = quote! {
            #[derive(::komik_derive::typed_builder::TypedBuilder)]
            #[builder(build_method(into = MyStruct))]
            #[builder(crate_module_path = ::komik_derive::typed_builder)]
            #[allow(non_camel_case_types)]
            #[doc(hidden)]
            pub struct _MyStructInner {
                field: String,
            }

            #[derive(Clone)]
            pub struct MyStruct {
                inner: ::komik_derive::triomphe::Arc<_MyStructInner>,
            }

            impl MyStruct {
                pub fn builder() -> _MyStructInnerBuilder<> {
                    _MyStructInner::builder()
                }
            }

            impl ::core::ops::Deref for MyStruct {
                type Target = _MyStructInner;

                fn deref(&self) -> &Self::Target {
                    &self.inner
                }
            }

            impl From<_MyStructInner> for MyStruct {
                fn from(inner: _MyStructInner) -> Self {
                    Self {
                        inner: ::komik_derive::triomphe::Arc::new(inner),
                    }
                }
            }
        };

        let result = expand(attrs, input).unwrap();

        assert_eq!(result.to_string(), expected.to_string());
    }
}
