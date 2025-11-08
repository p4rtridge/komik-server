mod service;
mod state;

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

#[proc_macro_attribute]
pub fn komik_state(
    attrs: proc_macro::TokenStream,
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    match state::expand(attrs.into(), input.into()) {
        Ok(out) => out.into(),
        Err(e) => e.to_compile_error().into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{service, state};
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
                    #[derive(Debug, PartialEq, Eq)]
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
                    #[doc = r" A doc comment."]
                    #[allow(non_snake_case)]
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
            let result = service::expand(case.attrs, case.input).unwrap();

            assert_eq!(
                result.to_string(),
                case.expected.to_string(),
                "Test case failed: {}",
                case.name
            );
        }
    }

    #[allow(clippy::too_many_lines)]
    #[test]
    fn komik_state() {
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
                    struct MyState {
                        db: DbPool,
                    }
                },
                expected: quote! {
                    pub struct MyStateInner {
                        db: DbPool,
                    }

                    #[derive(Clone)]
                    pub struct MyState(::komik_derive::triomphe::Arc<MyStateInner>);

                    impl axum::extract::FromRef<MyState> for DbPool {
                        fn from_ref(input: &MyState) -> Self {
                            input.db.clone()
                        }
                    }

                    impl ::core::ops::Deref for MyState {
                        type Target = MyStateInner;

                        fn deref(&self) -> &Self::Target {
                            &self.0
                        }
                    }

                    impl From<MyStateInner> for MyState {
                        fn from(inner: MyStateInner) -> Self {
                            Self(::komik_derive::triomphe::Arc::new(inner))
                        }
                    }
                },
            },
            TestCase {
                name: "public struct with multiple fields",
                attrs: quote! {},
                input: quote! {
                    pub struct AppState {
                        repo: Repo,
                        cache: Cache,
                    }
                },
                expected: quote! {
                    pub struct AppStateInner {
                        repo: Repo,
                        cache: Cache,
                    }

                    #[derive(Clone)]
                    pub struct AppState(::komik_derive::triomphe::Arc<AppStateInner>);

                    impl axum::extract::FromRef<AppState> for Repo {
                        fn from_ref(input: &AppState) -> Self {
                            input.repo.clone()
                        }
                    }

                    impl axum::extract::FromRef<AppState> for Cache {
                        fn from_ref(input: &AppState) -> Self {
                            input.cache.clone()
                        }
                    }

                    impl ::core::ops::Deref for AppState {
                        type Target = AppStateInner;

                        fn deref(&self) -> &Self::Target {
                            &self.0
                        }
                    }

                    impl From<AppStateInner> for AppState {
                        fn from(inner: AppStateInner) -> Self {
                            Self(::komik_derive::triomphe::Arc::new(inner))
                        }
                    }
                },
            },
            TestCase {
                name: "struct with derives and attributes",
                attrs: quote! {},
                input: quote! {
                    #[derive(Debug, Clone)]
                    #[allow(dead_code)]
                    struct MyFancyState {
                        api: ApiClient,
                    }
                },
                expected: quote! {
                    #[derive(Debug, Clone)]
                    #[allow(dead_code)]
                    pub struct MyFancyStateInner {
                        api: ApiClient,
                    }

                    #[derive(Clone)]
                    #[derive(Debug, Clone)]
                    #[allow(dead_code)]
                    pub struct MyFancyState(::komik_derive::triomphe::Arc<MyFancyStateInner>);

                    impl axum::extract::FromRef<MyFancyState> for ApiClient {
                        fn from_ref(input: &MyFancyState) -> Self {
                            input.api.clone()
                        }
                    }

                    impl ::core::ops::Deref for MyFancyState {
                        type Target = MyFancyStateInner;

                        fn deref(&self) -> &Self::Target {
                            &self.0
                        }
                    }

                    impl From<MyFancyStateInner> for MyFancyState {
                        fn from(inner: MyFancyStateInner) -> Self {
                            Self(::komik_derive::triomphe::Arc::new(inner))
                        }
                    }
                },
            },
            TestCase {
                name: "struct with doc comments",
                attrs: quote! {},
                input: quote! {
                    /// A shared application state.
                    pub struct MyDocState {
                        storage: Storage,
                    }
                },
                expected: quote! {
                    #[doc = r" A shared application state."]
                    pub struct MyDocStateInner {
                        storage: Storage,
                    }

                    #[derive(Clone)]
                    #[doc = r" A shared application state."]
                    pub struct MyDocState(::komik_derive::triomphe::Arc<MyDocStateInner>);

                    impl axum::extract::FromRef<MyDocState> for Storage {
                        fn from_ref(input: &MyDocState) -> Self {
                            input.storage.clone()
                        }
                    }

                    impl ::core::ops::Deref for MyDocState {
                        type Target = MyDocStateInner;

                        fn deref(&self) -> &Self::Target {
                            &self.0
                        }
                    }

                    impl From<MyDocStateInner> for MyDocState {
                        fn from(inner: MyDocStateInner) -> Self {
                            Self(::komik_derive::triomphe::Arc::new(inner))
                        }
                    }
                },
            },
        ];

        for case in tests {
            let result = state::expand(case.attrs, case.input).unwrap();

            assert_eq!(
                result.to_string(),
                case.expected.to_string(),
                "Test case failed: {}",
                case.name
            );
        }
    }
}
