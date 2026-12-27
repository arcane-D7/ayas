//! `#[server]` expansion: server endpoint handler, host wrapper and wasm client stub.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, GenericArgument, Ident, ItemFn, Pat, PathArguments, ReturnType, Type};

struct Parts {
    name: Ident,
    route: String,
    attrs: TokenStream,
    vis: TokenStream,
    inputs: TokenStream,
    output: TokenStream,
    block: TokenStream,
    ok_type: TokenStream,
    params: Vec<(Ident, TokenStream)>,
}

pub fn expand(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(syn::Error::new_spanned(
            attr,
            "#[server] takes no arguments in M1",
        ));
    }
    let func: ItemFn = syn::parse2(item)?;
    validate(&func)?;
    let name = func.sig.ident.clone();
    let attrs = &func.attrs;
    let vis = &func.vis;
    let inputs = &func.sig.inputs;
    let output = &func.sig.output;
    let block = &func.block;
    let parts = Parts {
        route: format!("/__ayas/fn/{}", name.to_string().to_ascii_lowercase()),
        name,
        attrs: quote!(#(#attrs)*),
        vis: quote!(#vis),
        inputs: quote!(#inputs),
        output: quote!(#output),
        block: quote!(#block),
        ok_type: result_ok_type(output)?,
        params: params(&func)?,
    };
    let impl_fn = expand_impl(&parts);
    let wrapper_fn = expand_wrapper(&parts);
    let response_fn = expand_response(&parts);
    let handler_fn = expand_handler(&parts);
    let client_fn = expand_client(&parts);
    Ok(quote! {
        #impl_fn
        #wrapper_fn
        #response_fn
        #handler_fn
        #client_fn
    })
}

fn expand_impl(parts: &Parts) -> TokenStream {
    let impl_name = format_ident!("__ayas_server_impl_{}", parts.name);
    let attrs = &parts.attrs;
    let inputs = &parts.inputs;
    let output = &parts.output;
    let block = &parts.block;
    quote! {
        #attrs
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(dead_code)]
        fn #impl_name(#inputs) #output #block
    }
}

fn expand_wrapper(parts: &Parts) -> TokenStream {
    let impl_name = format_ident!("__ayas_server_impl_{}", parts.name);
    let name = &parts.name;
    let vis = &parts.vis;
    let inputs = &parts.inputs;
    let output = &parts.output;
    let arg_names: Vec<&Ident> = parts.params.iter().map(|(ident, _)| ident).collect();
    quote! {
        #[cfg(not(target_arch = "wasm32"))]
        #vis fn #name(#inputs) #output {
            #impl_name(#(#arg_names),*)
        }
    }
}

fn expand_response(parts: &Parts) -> TokenStream {
    let response_name = format_ident!("__ayas_server_response_{}", parts.name);
    quote! {
        #[cfg(not(target_arch = "wasm32"))]
        #[allow(dead_code)]
        fn #response_name(
            __status: ::ayas::http::StatusCode,
            __body: ::std::string::String,
        ) -> ::ayas::http::Response<::ayas::Body> {
            let mut __response = ::ayas::http::Response::new(::ayas::Body::from(__body));
            *__response.status_mut() = __status;
            __response.headers_mut().insert(
                "content-type",
                ::ayas::http::HeaderValue::from_static("application/json"),
            );
            __response
        }
    }
}

fn expand_handler(parts: &Parts) -> TokenStream {
    let handler_name = format_ident!("__ayas_server_handler_{}", parts.name);
    let impl_name = format_ident!("__ayas_server_impl_{}", parts.name);
    let response_name = format_ident!("__ayas_server_response_{}", parts.name);
    let error_body_name = format_ident!("__ayas_error_body_{}", parts.name);
    let field_names: Vec<&Ident> = parts.params.iter().map(|(ident, _)| ident).collect();
    let field_types: Vec<&TokenStream> = parts.params.iter().map(|(_, ty)| ty).collect();
    quote! {
        #[cfg(not(target_arch = "wasm32"))]
        #[doc(hidden)]
        pub fn #handler_name(
            __ayas_ctx: &::ayas::RequestContext,
        ) -> ::std::result::Result<::ayas::http::Response<::ayas::Body>, ::ayas::ServerError> {
            #[derive(::serde::Deserialize)]
            struct __AyasArgs {
                #(#field_names: #field_types,)*
            }
            let __ayas_args: __AyasArgs = match ::serde_json::from_slice(__ayas_ctx.body_bytes()) {
                ::std::result::Result::Ok(args) => args,
                ::std::result::Result::Err(err) => {
                    let __message = ::std::format!("invalid arguments: {err}");
                    let __body = #error_body_name(__message);
                    return ::std::result::Result::Ok(#response_name(
                        ::ayas::http::StatusCode::BAD_REQUEST,
                        __body,
                    ));
                }
            };
            match #impl_name(#(__ayas_args.#field_names),*) {
                ::std::result::Result::Ok(value) => match ::serde_json::to_string(&value) {
                    ::std::result::Result::Ok(__body) => ::std::result::Result::Ok(
                        #response_name(::ayas::http::StatusCode::OK, __body),
                    ),
                    ::std::result::Result::Err(err) => {
                        let __message = ::std::format!("failed to encode response: {err}");
                        let __body = #error_body_name(__message);
                        ::std::result::Result::Ok(#response_name(
                            ::ayas::http::StatusCode::INTERNAL_SERVER_ERROR,
                            __body,
                        ))
                    }
                },
                ::std::result::Result::Err(err) => {
                    let __body = #error_body_name(err.message().to_owned());
                    ::std::result::Result::Ok(#response_name(err.status(), __body))
                }
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        fn #error_body_name(__message: ::std::string::String) -> ::std::string::String {
            ::serde_json::to_string(&::serde_json::json!({ "error": __message }))
                .unwrap_or_else(|_| ::std::string::String::from("{\"error\":\"internal\"}"))
        }
    }
}

fn expand_client(parts: &Parts) -> TokenStream {
    let name = &parts.name;
    let vis = &parts.vis;
    let inputs = &parts.inputs;
    let output = &parts.output;
    let ok_type = &parts.ok_type;
    let route = &parts.route;
    let field_names: Vec<&Ident> = parts.params.iter().map(|(ident, _)| ident).collect();
    let field_types: Vec<&TokenStream> = parts.params.iter().map(|(_, ty)| ty).collect();
    quote! {
        #[cfg(target_arch = "wasm32")]
        #[allow(unused_variables)]
        #vis async fn #name(#inputs) #output {
            #[derive(::serde::Serialize)]
            struct __AyasArgs {
                #(#field_names: #field_types,)*
            }
            let __ayas_args = __AyasArgs { #(#field_names,)* };
            let __ayas_body = ::serde_json::to_string(&__ayas_args).map_err(|err| {
                ::ayas::ServerError::internal(::std::format!(
                    "failed to encode arguments: {err}"
                ))
            })?;
            let __ayas_text = ::ayas::dom::fetch_text(#route, &__ayas_body).await?;
            let __result: #ok_type = ::serde_json::from_str(&__ayas_text).map_err(|err| {
                ::ayas::ServerError::internal(::std::format!("invalid response: {err}"))
            })?;
            ::std::result::Result::Ok(__result)
        }
    }
}

fn validate(func: &ItemFn) -> syn::Result<()> {
    let sig = &func.sig;
    if sig.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            sig,
            "#[server] functions must be synchronous in M1",
        ));
    }
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            sig,
            "#[server] functions cannot have generics",
        ));
    }
    for input in &sig.inputs {
        match input {
            FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "#[server] functions cannot take self",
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
                        "#[server] parameters must be plain identifiers (no `mut`, `&`, patterns)",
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

fn result_ok_type(output: &ReturnType) -> syn::Result<TokenStream> {
    let message = "#[server] functions must return Result<T, ServerError>";
    let ReturnType::Type(_, ty) = output else {
        return Err(syn::Error::new_spanned(output, message));
    };
    let Type::Path(path) = ty.as_ref() else {
        return Err(syn::Error::new_spanned(ty, message));
    };
    let Some(segment) = path.path.segments.last() else {
        return Err(syn::Error::new_spanned(ty, message));
    };
    if segment.ident != "Result" {
        return Err(syn::Error::new_spanned(ty, message));
    }
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return Err(syn::Error::new_spanned(ty, message));
    };
    let mut types = arguments.args.iter().filter_map(|arg| match arg {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    });
    let Some(first) = types.next() else {
        return Err(syn::Error::new_spanned(ty, message));
    };
    Ok(quote!(#first))
}
