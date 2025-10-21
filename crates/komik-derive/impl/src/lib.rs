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
    use proc_macro2::TokenStream;
    use quote::quote;

    #[allow(clippy::too_many_lines)]
    #[test]
    fn komik_service() {
        struct TestCase {
            name: &'static str,
            attrs: TokenStream,
            input: TokenStream,
            expected: TokenStream,
        }

        let tests = vec![
            TestCase {
                name: "simple struct",
                attrs: quote! {},
                input: quote! {
                    struct MyStruct {
                        field: String,
                    }
                },
                expected: quote! {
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
                        pub fn builder() -> _MyStructInnerBuilder {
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
                },
            },
            TestCase {
                name: "public struct",
                attrs: quote! {},
                input: quote! {
                    pub struct PubStruct {
                        id: u32,
                        name: String,
                    }
                },
                expected: quote! {
                    #[derive(::komik_derive::typed_builder::TypedBuilder)]
                    #[builder(build_method(into = PubStruct))]
                    #[builder(crate_module_path = ::komik_derive::typed_builder)]
                    #[allow(non_camel_case_types)]
                    #[doc(hidden)]
                    pub struct _PubStructInner {
                        id: u32,
                        name: String,
                    }

                    #[derive(Clone)]
                    pub struct PubStruct {
                        inner: ::komik_derive::triomphe::Arc<_PubStructInner>,
                    }

                    impl PubStruct {
                        pub fn builder() -> _PubStructInnerBuilder {
                            _PubStructInner::builder()
                        }
                    }

                    impl ::core::ops::Deref for PubStruct {
                        type Target = _PubStructInner;

                        fn deref(&self) -> &Self::Target {
                            &self.inner
                        }
                    }

                    impl From<_PubStructInner> for PubStruct {
                        fn from(inner: _PubStructInner) -> Self {
                            Self {
                                inner: ::komik_derive::triomphe::Arc::new(inner),
                            }
                        }
                    }
                },
            },
            TestCase {
                name: "struct with derives",
                attrs: quote! {},
                input: quote! {
                    #[derive(Debug, PartialEq, Eq)]
                    struct MyStructWithDerives {
                        field: String,
                    }
                },
                expected: quote! {
                    #[derive(::komik_derive::typed_builder::TypedBuilder)]
                    #[builder(build_method(into = MyStructWithDerives))]
                    #[builder(crate_module_path = ::komik_derive::typed_builder)]
                    #[allow(non_camel_case_types)]
                    #[doc(hidden)]
                    #[derive(Debug, PartialEq, Eq)]
                    pub struct _MyStructWithDerivesInner {
                        field: String,
                    }

                    #[derive(Clone)]
                    pub struct MyStructWithDerives {
                        inner: ::komik_derive::triomphe::Arc<_MyStructWithDerivesInner>,
                    }

                    impl MyStructWithDerives {
                        pub fn builder() -> _MyStructWithDerivesInnerBuilder {
                            _MyStructWithDerivesInner::builder()
                        }
                    }

                    impl ::core::ops::Deref for MyStructWithDerives {
                        type Target = _MyStructWithDerivesInner;
                        fn deref(&self) -> &Self::Target {
                            &self.inner
                        }
                    }

                    impl From<_MyStructWithDerivesInner> for MyStructWithDerives {
                        fn from(inner: _MyStructWithDerivesInner) -> Self {
                            Self {
                                inner: ::komik_derive::triomphe::Arc::new(inner),
                            }
                        }
                    }
                },
            },
            TestCase {
                name: "struct with docs and attrs",
                attrs: quote! {},
                input: quote! {
                    /// A doc comment.
                    #[allow(non_snake_case)]
                    pub struct MyStructWithDocs {
                        field: u64,
                    }
                },
                expected: quote! {
                    #[derive(::komik_derive::typed_builder::TypedBuilder)]
                    #[builder(build_method(into = MyStructWithDocs))]
                    #[builder(crate_module_path = ::komik_derive::typed_builder)]
                    #[allow(non_camel_case_types)]
                    #[doc(hidden)]
                    #[doc = r" A doc comment."]
                    #[allow(non_snake_case)]
                    pub struct _MyStructWithDocsInner {
                        field: u64,
                    }

                    #[derive(Clone)]
                    pub struct MyStructWithDocs {
                        inner: ::komik_derive::triomphe::Arc<_MyStructWithDocsInner>,
                    }

                    impl MyStructWithDocs {
                        pub fn builder() -> _MyStructWithDocsInnerBuilder {
                            _MyStructWithDocsInner::builder()
                        }
                    }

                    impl ::core::ops::Deref for MyStructWithDocs {
                        type Target = _MyStructWithDocsInner;
                        fn deref(&self) -> &Self::Target {
                            &self.inner
                        }
                    }

                    impl From<_MyStructWithDocsInner> for MyStructWithDocs {
                        fn from(inner: _MyStructWithDocsInner) -> Self {
                            Self {
                                inner: ::komik_derive::triomphe::Arc::new(inner),
                            }
                        }
                    }
                },
            },
        ];

        for case in tests {
            let result = expand(case.attrs, case.input).unwrap();

            assert_eq!(
                result.to_string(),
                case.expected.to_string(),
                "Test case failed: {}",
                case.name
            );
        }
    }
}
