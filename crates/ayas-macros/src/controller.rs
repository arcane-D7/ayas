//! Controller attribute expansion for synchronous HTTP handlers.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Attribute, FnArg, ImplItem, ItemImpl, LitStr, Meta, Type};

const METHODS: [(&str, &str); 7] = [
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("patch", "PATCH"),
    ("delete", "DELETE"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
];

#[derive(Default)]
struct OpenApiSpec {
    summary: Option<String>,
    query: Option<Type>,
    body: Option<Type>,
    response: Option<Type>,
}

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
    let self_name = controller_name(&implementation.self_ty);
    let self_ty = &implementation.self_ty;
    let self_ty = quote!(#self_ty);
    let (routes, documents) =
        collect_routes(&mut implementation, &prefix_value, &self_name, &self_ty)?;
    Ok(quote! {
        #implementation
        #[doc(hidden)]
        pub fn __ayas_controller_register(router: ::ayas::Router) -> ::ayas::Router {
            router #(#routes)*
        }
        #[doc(hidden)]
        pub fn __ayas_openapi_routes() -> ::std::vec::Vec<::ayas::openapi::RouteDoc> {
            ::std::vec![#(#documents),*]
        }
    })
}

fn collect_routes(
    implementation: &mut ItemImpl,
    prefix: &str,
    self_name: &str,
    self_ty: &TokenStream,
) -> syn::Result<(Vec<TokenStream>, Vec<TokenStream>)> {
    let mut routes = Vec::new();
    let mut documents = Vec::new();
    for member in &mut implementation.items {
        let ImplItem::Fn(method) = member else {
            continue;
        };
        let attrs = std::mem::take(&mut method.attrs);
        let (retained, method_routes, method_docs) =
            collect_method_routes(attrs, method, prefix, self_name, self_ty)?;
        method.attrs = retained;
        routes.extend(method_routes);
        documents.extend(method_docs);
    }
    Ok((routes, documents))
}

fn collect_method_routes(
    attrs: Vec<Attribute>,
    method: &mut syn::ImplItemFn,
    prefix: &str,
    self_name: &str,
    self_ty: &TokenStream,
) -> syn::Result<(Vec<Attribute>, Vec<TokenStream>, Vec<TokenStream>)> {
    let mut retained = Vec::new();
    let mut routes = Vec::new();
    let mut docs = Vec::new();
    let mut spec = None;
    let mut http_route = None;
    for attribute in attrs {
        if attribute.path().is_ident("openapi") {
            spec = Some(parse_openapi(&attribute)?);
        } else if let Some((verb, method_name)) = parse_method_attribute(&attribute)? {
            validate_method(method)?;
            let joined = join_path(prefix, &method_name);
            let function = &method.sig.ident;
            routes.push(quote! { .route(::ayas::http::Method::#verb, #joined, |ctx| #self_ty::#function(ctx)) });
            if http_route.is_none() {
                http_route = Some((verb.to_string(), joined));
            }
        } else {
            retained.push(attribute);
        }
    }
    if let Some(spec) = spec {
        let Some((verb, path)) = http_route else {
            return Err(syn::Error::new_spanned(
                &method.sig,
                "#[openapi] requires an HTTP method attribute",
            ));
        };
        let operation_id = format!("{self_name}.{}", method.sig.ident);
        let summary = option_string(spec.summary);
        let query = schema_value(spec.query);
        let body = schema_value(spec.body);
        let response = schema_value(spec.response);
        docs.push(quote! { ::ayas::openapi::RouteDoc {
            method: #verb.to_owned(), path: #path.to_owned(), operation_id: #operation_id.to_owned(),
            summary: #summary, query_schema: #query, body_schema: #body, response_schema: #response,
        }});
    }
    Ok((retained, routes, docs))
}

fn parse_openapi(attribute: &Attribute) -> syn::Result<OpenApiSpec> {
    let mut spec = OpenApiSpec::default();
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("summary") {
            spec.summary = Some(meta.value()?.parse::<LitStr>()?.value());
        } else {
            let target = if meta.path.is_ident("query") {
                &mut spec.query
            } else if meta.path.is_ident("body") {
                &mut spec.body
            } else if meta.path.is_ident("response") {
                &mut spec.response
            } else {
                return Err(meta.error("unknown #[openapi] key"));
            };
            *target = Some(meta.value()?.parse::<Type>()?);
        }
        Ok(())
    })?;
    Ok(spec)
}

fn option_string(value: Option<String>) -> TokenStream {
    match value {
        Some(text) => quote!(::std::option::Option::Some(#text.to_owned())),
        None => quote!(::std::option::Option::None),
    }
}

fn schema_value(value: Option<Type>) -> TokenStream {
    match value {
        Some(ty) => quote!(::std::option::Option::Some(
            ::serde_json::to_value(::schemars::schema_for!(#ty))
                .unwrap_or(::serde_json::Value::Null)
        )),
        None => quote!(::std::option::Option::None),
    }
}

fn controller_name(ty: &Type) -> String {
    if let Type::Path(path) = ty {
        path.path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
            .unwrap_or_else(|| "Controller".to_owned())
    } else {
        "Controller".to_owned()
    }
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
