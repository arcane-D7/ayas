//! Controller attribute expansion for synchronous HTTP handlers.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, FnArg, ImplItem, ItemImpl, LitStr, Meta};

const METHODS: [(&str, &str); 7] = [
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("patch", "PATCH"),
    ("delete", "DELETE"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
];

/// Expand `#[controller]` on an inherent implementation.
pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let prefix: LitStr = syn::parse2(attr)?;
    let prefix_value = prefix.value();
    if !prefix_value.starts_with('/') || (prefix_value.len() > 1 && prefix_value.ends_with('/')) {
        return Err(syn::Error::new(
            prefix.span(),
            "controller prefix must start with '/' and must not end with '/' unless it is '/'",
        ));
    }
    let mut implementation: ItemImpl = syn::parse2(item)?;
    validate_impl(&implementation)?;
    let self_ty = &implementation.self_ty;
    let self_ty = quote!(#self_ty);
    let routes = collect_routes(&mut implementation, &prefix_value, &self_ty)?;
    Ok(quote! {
        #implementation
        #[doc(hidden)]
        pub fn __ayas_controller_register(router: ::ayas::Router) -> ::ayas::Router {
            router #(#routes)*
        }
    })
}

fn collect_routes(
    implementation: &mut ItemImpl,
    prefix: &str,
    self_ty: &TokenStream,
) -> syn::Result<Vec<TokenStream>> {
    let mut routes = Vec::new();
    for member in &mut implementation.items {
        let ImplItem::Fn(method) = member else {
            continue;
        };
        let attributes = std::mem::take(&mut method.attrs);
        let (retained, method_routes) = collect_method_routes(attributes, method, prefix, self_ty)?;
        method.attrs = retained;
        routes.extend(method_routes);
    }
    Ok(routes)
}

fn collect_method_routes(
    attributes: Vec<Attribute>,
    method: &mut syn::ImplItemFn,
    prefix: &str,
    self_ty: &TokenStream,
) -> syn::Result<(Vec<Attribute>, Vec<TokenStream>)> {
    let mut retained = Vec::new();
    let mut routes = Vec::new();
    for attribute in attributes {
        if let Some((verb, path)) = parse_method_attribute(&attribute)? {
            validate_method(method)?;
            let method_name = &method.sig.ident;
            let joined = join_path(prefix, &path);
            routes.push(quote! {
                                .route(::ayas::http::Method::#verb, #joined, |ctx| #self_ty::#method_name(ctx))
            });
        } else {
            retained.push(attribute);
        }
    }
    Ok((retained, routes))
}

fn validate_method(method: &syn::ImplItemFn) -> syn::Result<()> {
    if method.sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            &method.sig,
            "#[controller] methods must be synchronous in M2",
        ));
    }
    if method
        .sig
        .inputs
        .iter()
        .any(|arg| matches!(arg, FnArg::Receiver(_)))
    {
        return Err(syn::Error::new_spanned(
            &method.sig,
            "#[controller] methods must not have a self receiver",
        ));
    }
    if !method.sig.generics.params.is_empty() || method.sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &method.sig.generics,
            "#[controller] methods must not be generic",
        ));
    }
    Ok(())
}

fn validate_impl(implementation: &ItemImpl) -> syn::Result<()> {
    if implementation.trait_.is_some() {
        return Err(syn::Error::new_spanned(
            implementation,
            "#[controller] requires an inherent impl, not a trait impl",
        ));
    }
    if !implementation.generics.params.is_empty() || implementation.generics.where_clause.is_some()
    {
        return Err(syn::Error::new_spanned(
            &implementation.generics,
            "#[controller] does not support generic impls",
        ));
    }
    Ok(())
}

fn parse_method_attribute(attribute: &Attribute) -> syn::Result<Option<(syn::Ident, String)>> {
    let Some(name) = attribute.path().get_ident().map(ToString::to_string) else {
        return Ok(None);
    };
    let Some((_, verb)) = METHODS.iter().find(|(method, _)| *method == name) else {
        return Ok(None);
    };
    let path = match &attribute.meta {
        Meta::Path(_) => String::new(),
        Meta::List(list) => {
            let value: LitStr = syn::parse2(list.tokens.clone())?;
            let path = value.value();
            if !path.is_empty() && !path.starts_with('/') {
                return Err(syn::Error::new(
                    value.span(),
                    "controller method path must be empty or start with '/'",
                ));
            }
            path
        }
        Meta::NameValue(_) => {
            return Err(syn::Error::new_spanned(
                attribute,
                "controller method attribute expects a string path",
            ));
        }
    };
    let verb_ident = syn::Ident::new(verb, attribute.path().segments[0].ident.span());
    Ok(Some((verb_ident, path)))
}

fn join_path(prefix: &str, path: &str) -> String {
    if path.is_empty() || path == "/" {
        return prefix.to_owned();
    }
    if prefix == "/" {
        path.to_owned()
    } else {
        format!("{}{}", prefix.trim_end_matches('/'), path)
    }
}
