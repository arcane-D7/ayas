//! Procedural macros for Ayas: `rsx!` and `rsx_file!`.
//!
//! ```
//! use ayas_macros::rsx;
//!
//! let node = rsx! {
//!     <button class="btn" onclick={|_| {}}>"Click"</button>
//! };
//! assert!(format!("{node:?}").contains("<button"));
//! ```

#![forbid(unsafe_code)]

mod cache;
mod codegen;
mod controller;
mod island;
mod parser;
mod server;
mod validate;

use proc_macro::TokenStream;

/// Caches synchronous function results using serialized arguments as the default key.
///
/// Arguments and return values must implement `serde::Serialize` and
/// `serde::de::DeserializeOwned`, respectively. The cache is process-local.
#[proc_macro_attribute]
pub fn cache(attr: TokenStream, item: TokenStream) -> TokenStream {
    cache::expand(attr.into(), item.into())
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Marks an inherent implementation as HTTP controller handlers and generates a router registrar.
#[proc_macro_attribute]
pub fn controller(attr: TokenStream, item: TokenStream) -> TokenStream {
    controller::expand(attr.into(), item.into())
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Marks a component as an island: SSR emits an `<ayas-island>` wrapper with its props
/// as JSON and hydration markers, and a wasm32 hydration entry is generated.
#[proc_macro_attribute]
pub fn island(attr: TokenStream, item: TokenStream) -> TokenStream {
    island::expand(attr.into(), item.into())
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Marks a function as a server function: generates the `POST /__ayas/fn/<name>` handler
/// on the server and a JSON fetch client stub on wasm32.
#[proc_macro_attribute]
pub fn server(attr: TokenStream, item: TokenStream) -> TokenStream {
    server::expand(attr.into(), item.into())
        .unwrap_or_else(|err| err.to_compile_error())
        .into()
}

/// Expands JSX-like view syntax into an `ayas_core::Node` tree.
///
/// Elements, attributes, ARIA attributes and event names are validated against the
/// `ayas-elements` schema at compile time.
#[proc_macro]
pub fn rsx(input: TokenStream) -> TokenStream {
    expand(proc_macro2::TokenStream::from(input)).into()
}

/// Parses an `.rsx` file (relative to `CARGO_MANIFEST_DIR`) with the `rsx!` parser.
#[proc_macro]
pub fn rsx_file(input: TokenStream) -> TokenStream {
    let result = expand_file(proc_macro2::TokenStream::from(input));
    match result {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

fn expand_file(tokens: proc_macro2::TokenStream) -> syn::Result<proc_macro2::TokenStream> {
    let path: syn::LitStr = syn::parse2(tokens)?;
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").map_err(|err| {
        syn::Error::new(path.span(), format!("CARGO_MANIFEST_DIR is not set: {err}"))
    })?;
    let file = std::path::Path::new(&manifest_dir).join(path.value());
    let source = std::fs::read_to_string(&file).map_err(|err| {
        syn::Error::new(
            path.span(),
            format!("failed to read {}: {err}", file.display()),
        )
    })?;
    let parsed = syn::parse_str::<parser::RsxRoot>(&source)
        .map_err(|err| syn::Error::new(path.span(), format!("{err}")))?;
    codegen::expand(&parsed)
}

fn expand(tokens: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    match parser::parse_root(tokens) {
        Ok(root) => match codegen::expand(&root) {
            Ok(tokens) => tokens,
            Err(err) => err.to_compile_error(),
        },
        Err(err) => err.to_compile_error(),
    }
}
