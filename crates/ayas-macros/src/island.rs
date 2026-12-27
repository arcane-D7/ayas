//! `#[island]` expansion: SSR wrapper, props encoding and the wasm hydration entry.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Ident, ItemFn, Pat};

use crate::codegen::runtime_path;

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(syn::Error::new_spanned(
            attr,
            "#[island] takes no arguments in M1",
        ));
    }
    let func: ItemFn = syn::parse2(item)?;
    validate(&func)?;
    let runtime = runtime_path();
    let name = func.sig.ident.clone();
    let name_string = name.to_string();
    let id = name_string.to_ascii_lowercase();
    let hydrate_name = format_ident!("__ayas_hydrate_{}", name);
    let params = params(&func)?;
    let prop_calls = params
        .iter()
        .map(|(ident, _)| quote!(.with(stringify!(#ident), &#ident)));
    let decodes = params.iter().map(|(ident, ty)| {
        quote! {
            let #ident: #ty =
                #runtime::decode_prop(&__ayas_props, stringify!(#ident)).unwrap_or_default();
        }
    });
    let original_block = &func.block;
    let ssr_block = quote! {{
        let __ayas_island_props = #runtime::Props::new() #(#prop_calls)*;
        let __ayas_island_body: #runtime::Node = (|| #original_block)();
        #runtime::island::wrap(
            #id,
            #name_string,
            &__ayas_island_props,
            __ayas_island_body,
        )
    }};
    let attrs = &func.attrs;
    let vis = &func.vis;
    let sig = &func.sig;
    Ok(quote! {
        #(#attrs)* #vis #sig #ssr_block
        #[cfg(target_arch = "wasm32")]
        #[doc(hidden)]
        pub fn #hydrate_name(__ayas_root: ::web_sys::Element) {
            let __ayas_json = __ayas_root.get_attribute("data-ay-props").unwrap_or_default();
            let __ayas_props = #runtime::parse_props(&__ayas_json);
            #(#decodes)*
            let __ayas_node: #runtime::Node = (|| #original_block)();
            ::ayas::dom::hydrate_component(&__ayas_root, __ayas_node);
        }
    })
}

fn validate(func: &ItemFn) -> syn::Result<()> {
    let sig = &func.sig;
    if sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            sig,
            "#[island] functions cannot be async in M1",
        ));
    }
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            sig,
            "#[island] functions cannot have generics",
        ));
    }
    for input in &sig.inputs {
        match input {
            FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "#[island] functions cannot take self",
                ));
            }
            FnArg::Typed(typed) => match typed.pat.as_ref() {
                Pat::Ident(ident)
                    if ident.by_ref.is_none()
                        && ident.subpat.is_none()
                        && ident.mutability.is_none() => {}
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        "#[island] parameters must be plain identifiers (no `mut`, `&`, patterns)",
                    ));
                }
            },
        }
    }
    Ok(())
}

fn params(func: &ItemFn) -> syn::Result<Vec<(Ident, TokenStream)>> {
    let mut out = Vec::new();
    for input in &func.sig.inputs {
        let FnArg::Typed(typed) = input else {
            continue;
        };
        let Pat::Ident(ident) = typed.pat.as_ref() else {
            return Err(syn::Error::new_spanned(&typed.pat, "expected identifier"));
        };
        let ty = &typed.ty;
        out.push((ident.ident.clone(), quote!(#ty)));
    }
    Ok(out)
}
