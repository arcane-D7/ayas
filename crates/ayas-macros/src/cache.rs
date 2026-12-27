//! `#[cache]` expansion for serializable synchronous functions.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{FnArg, ItemFn, Lit, LitStr, Meta, Pat, Token};

struct Options {
    ttl: u64,
    key: Option<LitStr>,
    tags: Vec<LitStr>,
}

/// Expands a synchronous function into a process-local cached wrapper.
#[allow(clippy::cognitive_complexity)]
pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let options = parse_options(attr)?;
    let function: ItemFn = syn::parse2(item)?;
    let args = validate(&function)?;
    let name = &function.sig.ident;
    let impl_name = format_ident!("__ayas_cache_impl_{}", name);
    let vis = &function.vis;
    let attrs = &function.attrs;
    let inputs = &function.sig.inputs;
    let output = &function.sig.output;
    let block = &function.block;
    let fixed_key = options.key.is_some();
    let key = if let Some(key) = options.key {
        quote!(#key.to_string())
    } else {
        let function_name = name.to_string();
        quote!(::std::format!("{}:{}", #function_name, __ayas_args_json))
    };
    let args_json = if fixed_key {
        TokenStream::new()
    } else {
        let arg_refs = args.iter().map(|arg| quote!(&#arg));
        quote! {
            let __ayas_args_json = ::serde_json::to_string(&(#(#arg_refs,)*))
                .unwrap_or_else(|_| ::std::string::String::from("null"));
        }
    };
    let arg_names = args.iter();
    let tags = options.tags;
    let ttl = options.ttl;
    Ok(quote! {
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(dead_code)]
        fn #impl_name(#inputs) #output #block
        #[cfg(not(target_arch = "wasm32"))]
        #(#attrs)*
        #vis fn #name(#inputs) #output {
            #args_json
            let __ayas_key = #key;
            if let Some(__ayas_cached) = ::ayas::cache::global().get(&__ayas_key) {
                if let Ok(__ayas_value) = ::serde_json::from_str(&__ayas_cached) { return __ayas_value; }
            }
            let __ayas_value = #impl_name(#(#arg_names),*);
            if let Ok(__ayas_json) = ::serde_json::to_string(&__ayas_value) {
                let __ayas_tags: &[&str] = &[#(#tags),*];
                ::ayas::cache::global().insert(&__ayas_key, __ayas_json,
                    Some(::std::time::Duration::from_secs(#ttl)), __ayas_tags);
            }
            __ayas_value
        }
    })
}

fn parse_options(attr: TokenStream) -> syn::Result<Options> {
    let metas = Punctuated::<Meta, Token![,]>::parse_terminated.parse2(attr)?;
    let mut options = Options {
        ttl: 60,
        key: None,
        tags: Vec::new(),
    };
    for meta in metas {
        apply_option(meta, &mut options)?;
    }
    Ok(options)
}

fn apply_option(meta: Meta, options: &mut Options) -> syn::Result<()> {
    match meta {
        Meta::NameValue(value) if value.path.is_ident("ttl") => {
            options.ttl = parse_ttl(value.value)?
        }
        Meta::NameValue(value) if value.path.is_ident("key") => {
            options.key = Some(parse_key(value.value)?)
        }
        Meta::NameValue(value) if value.path.is_ident("tags") => {
            options.tags = parse_tag_expr(value.value)?
        }
        Meta::List(list) if list.path.is_ident("tags") => {
            options.tags = Punctuated::<LitStr, Token![,]>::parse_terminated
                .parse2(list.tokens)?
                .into_iter()
                .collect();
        }
        other => return Err(syn::Error::new_spanned(other, "unknown #[cache] option")),
    }
    Ok(())
}

fn parse_ttl(value: syn::Expr) -> syn::Result<u64> {
    let syn::Expr::Lit(expr) = value else {
        return Err(syn::Error::new_spanned(value, "ttl must be an integer"));
    };
    let Lit::Int(integer) = expr.lit else {
        return Err(syn::Error::new_spanned(expr, "ttl must be an integer"));
    };
    integer.base10_parse()
}

fn parse_key(value: syn::Expr) -> syn::Result<LitStr> {
    let syn::Expr::Lit(expr) = value else {
        return Err(syn::Error::new_spanned(
            value,
            "key must be a string literal",
        ));
    };
    let Lit::Str(key) = expr.lit else {
        return Err(syn::Error::new_spanned(
            expr,
            "key must be a string literal",
        ));
    };
    Ok(key)
}

fn parse_tag_expr(value: syn::Expr) -> syn::Result<Vec<LitStr>> {
    let syn::Expr::Array(array) = value else {
        return Err(syn::Error::new_spanned(
            value,
            "tags must be an array of strings",
        ));
    };
    array
        .elems
        .into_iter()
        .map(|expr| match expr {
            syn::Expr::Lit(literal) => match literal.lit {
                Lit::Str(tag) => Ok(tag),
                other => Err(syn::Error::new_spanned(
                    other,
                    "tags must contain string literals",
                )),
            },
            other => Err(syn::Error::new_spanned(
                other,
                "tags must contain string literals",
            )),
        })
        .collect()
}

fn validate(function: &ItemFn) -> syn::Result<Vec<syn::Ident>> {
    if function.sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "#[cache] functions cannot be async",
        ));
    }
    if !function.sig.generics.params.is_empty() || function.sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &function.sig,
            "#[cache] functions cannot have generics",
        ));
    }
    function
        .sig
        .inputs
        .iter()
        .map(|input| match input {
            FnArg::Typed(argument) => match argument.pat.as_ref() {
                Pat::Ident(ident)
                    if ident.by_ref.is_none()
                        && ident.subpat.is_none()
                        && ident.mutability.is_none() =>
                {
                    Ok(ident.ident.clone())
                }
                pattern => Err(syn::Error::new_spanned(
                    pattern,
                    "#[cache] parameters must be plain identifiers",
                )),
            },
            FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
                receiver,
                "#[cache] functions cannot take self",
            )),
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    #[test]
    fn rejects_async_and_unknown_options() {
        assert!(expand("bad = 1".parse().unwrap(), "fn f() {}".parse().unwrap()).is_err());
        assert!(expand(TokenStream::new(), "async fn f() {}".parse().unwrap()).is_err());
    }
    #[test]
    fn emits_cached_wrapper() {
        let output = expand(
            "ttl = 30, tags = [\"x\"]".parse().unwrap(),
            "pub fn f(x: u32) -> u32 { x }".parse().unwrap(),
        )
        .unwrap();
        assert!(output.to_string().contains("__ayas_cache_impl_f"));
    }
}
