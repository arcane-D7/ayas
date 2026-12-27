//! Code generation from the parsed `rsx!` tree to `ayas-core` builder calls.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Expr, LitStr};

use crate::parser::{RsxAttr, RsxAttrValue, RsxElement, RsxNode, RsxRoot};
use crate::validate::is_event;

/// Expands a parsed tree into a `Node` expression.
pub fn expand(root: &RsxRoot) -> syn::Result<TokenStream> {
    let runtime = runtime_path();
    let mut nodes = Vec::new();
    for node in &root.nodes {
        nodes.push(node_tokens(node, &runtime)?);
    }
    if nodes.is_empty() {
        return Ok(quote!(#runtime::Node::fragment(::std::vec::Vec::new())));
    }
    if nodes.len() == 1
        && let Some(node) = nodes.pop()
    {
        return Ok(node);
    }
    Ok(quote!(#runtime::Node::fragment(::std::vec![ #(#nodes),* ])))
}

pub(crate) fn runtime_path() -> TokenStream {
    for name in ["ayas", "ayas-core"] {
        if let Ok(found) = proc_macro_crate::crate_name(name) {
            return match found {
                // The facade is used as `::ayas` even inside itself (doctests and
                // `extern crate self as ayas`), where proc-macro-crate reports Itself.
                proc_macro_crate::FoundCrate::Itself if name == "ayas" => quote!(::ayas),
                proc_macro_crate::FoundCrate::Itself => quote!(crate),
                proc_macro_crate::FoundCrate::Name(found_name) => {
                    let ident = format_ident!("{}", found_name.replace('-', "_"));
                    quote!(::#ident)
                }
            };
        }
    }
    quote!(::ayas_core)
}

fn node_tokens(node: &RsxNode, runtime: &TokenStream) -> syn::Result<TokenStream> {
    Ok(match node {
        RsxNode::Text(lit) => quote!(#runtime::Node::text(#lit)),
        RsxNode::Expr(expr) => expr_tokens(expr, runtime),
        RsxNode::Fragment(children) => {
            let children = children
                .iter()
                .map(|child| node_tokens(child, runtime))
                .collect::<syn::Result<Vec<_>>>()?;
            quote!(#runtime::Node::fragment(::std::vec![ #(#children),* ]))
        }
        RsxNode::Element(element) => element_tokens(element, runtime)?,
    })
}

fn expr_tokens(expr: &Expr, runtime: &TokenStream) -> TokenStream {
    if matches!(expr, Expr::Closure(_)) {
        quote!({
            let __ayas_slot = #expr;
            #runtime::Node::dynamic(move || #runtime::IntoNode::into_node(__ayas_slot()))
        })
    } else {
        quote!(#runtime::IntoNode::into_node(#expr))
    }
}

fn element_tokens(element: &RsxElement, runtime: &TokenStream) -> syn::Result<TokenStream> {
    if element.tag == "Suspense" {
        return suspense_tokens(element, runtime);
    }
    let tag = &element.tag;
    let mut chain = quote!(#runtime::Node::element(#tag));
    let mut class_done = false;
    for attr in &element.attrs {
        if let RsxAttr::Named { name, value, .. } = attr
            && name == "key"
        {
            chain = match value {
                RsxAttrValue::LitStr(lit) => quote!(#chain.key(#lit)),
                RsxAttrValue::Expr(expr) => quote!(#chain.key((#expr).to_string())),
                RsxAttrValue::Empty => chain,
            };
            continue;
        }
        if let RsxAttr::Named { name, .. } = attr
            && name == "class"
        {
            if !class_done {
                class_done = true;
                let parts = element
                    .attrs
                    .iter()
                    .filter(|candidate| matches!(candidate, RsxAttr::Named { name, .. } if name == "class"))
                    .collect::<Vec<_>>();
                let class = class_tokens(&parts, runtime)?;
                chain = quote!(#chain.attr(#class));
            }
            continue;
        }
        chain = attr_tokens(chain, attr, runtime)?;
    }
    for child in &element.children {
        let child = node_tokens(child, runtime)?;
        chain = quote!(#chain.child(#child));
    }
    Ok(quote!(#chain.build()))
}

fn suspense_tokens(element: &RsxElement, runtime: &TokenStream) -> syn::Result<TokenStream> {
    let fallback = element
        .attrs
        .iter()
        .find_map(|attr| match attr {
            RsxAttr::Named {
                name,
                value: RsxAttrValue::Expr(expr),
                ..
            } if name == "fallback" => Some(expr),
            _ => None,
        })
        .ok_or_else(|| {
            syn::Error::new(
                proc_macro2::Span::call_site(),
                "`Suspense` requires `fallback={expression}`",
            )
        })?;
    let children = element
        .children
        .iter()
        .map(|child| node_tokens(child, runtime))
        .collect::<syn::Result<Vec<_>>>()?;
    let child_node = match children.as_slice() {
        [child] => quote!(#child),
        _ => quote!(#runtime::Node::fragment(::std::vec![ #(#children),* ])),
    };
    Ok(quote!(#runtime::Node::suspense(#fallback, move || #child_node)))
}

fn attr_tokens(
    chain: TokenStream,
    attr: &RsxAttr,
    runtime: &TokenStream,
) -> syn::Result<TokenStream> {
    match attr {
        RsxAttr::Spread { expr } => Ok(quote!(#chain.attr_list(#expr))),
        RsxAttr::Named { name, span, value } => {
            if is_event(name) {
                let RsxAttrValue::Expr(expr) = value else {
                    return Err(syn::Error::new(
                        *span,
                        format!("event attribute `{name}` needs a closure"),
                    ));
                };
                return Ok(quote!(#chain.listener(#name, #expr)));
            }
            match value {
                RsxAttrValue::Empty => Ok(quote!(#chain.bool_attr(#name))),
                RsxAttrValue::LitStr(lit) => Ok(quote!(#chain.attr_text(#name, #lit))),
                RsxAttrValue::Expr(expr) if matches!(expr, Expr::Closure(_)) => Ok(quote!({
                    let __ayas_attr_fn = #expr;
                    #chain.attr(#runtime::Attr::dynamic(
                        #name,
                        move || #runtime::IntoOptionalAttrText::into_optional_attr_text(__ayas_attr_fn()),
                    ))
                })),
                RsxAttrValue::Expr(expr) => Ok(quote!(
                    #chain.optional_attr(#runtime::Attr::from_value(#name, #expr))
                )),
            }
        }
    }
}

enum ClassPart<'a> {
    Lit(&'a LitStr),
    Closure(&'a Expr),
    Plain(&'a Expr),
}

fn class_tokens(parts: &[&RsxAttr], runtime: &TokenStream) -> syn::Result<TokenStream> {
    let collected = collect_class_parts(parts);
    if collected.is_empty() {
        return Ok(quote!(#runtime::Attr::text("class", "")));
    }
    if let Some(text) = literal_class(&collected) {
        return Ok(quote!(#runtime::Attr::text("class", #text)));
    }
    Ok(class_builder_tokens(&collected, runtime))
}

fn collect_class_parts<'a>(attrs: &'a [&RsxAttr]) -> Vec<ClassPart<'a>> {
    let mut collected = Vec::new();
    for attr in attrs {
        let RsxAttr::Named { value, .. } = attr else {
            continue;
        };
        match value {
            RsxAttrValue::Empty => {}
            RsxAttrValue::LitStr(lit) => collected.push(ClassPart::Lit(lit)),
            RsxAttrValue::Expr(expr) if matches!(expr, Expr::Closure(_)) => {
                collected.push(ClassPart::Closure(expr));
            }
            RsxAttrValue::Expr(expr) => collected.push(ClassPart::Plain(expr)),
        }
    }
    collected
}

fn literal_class(parts: &[ClassPart<'_>]) -> Option<String> {
    let mut joined = Vec::new();
    for part in parts {
        match part {
            ClassPart::Lit(lit) => joined.push(lit.value()),
            _ => return None,
        }
    }
    Some(joined.join(" "))
}

struct ClassCode {
    bindings: Vec<TokenStream>,
    pushes: Vec<TokenStream>,
    dynamic: bool,
}

fn class_code(parts: &[ClassPart<'_>], runtime: &TokenStream) -> ClassCode {
    let mut code = ClassCode {
        bindings: Vec::new(),
        pushes: Vec::new(),
        dynamic: false,
    };
    let mut closure_index = 0usize;
    let mut plain_index = 0usize;
    for part in parts {
        match part {
            ClassPart::Lit(lit) => code
                .pushes
                .push(quote!(__ayas_parts.push(#lit.to_owned());)),
            ClassPart::Closure(expr) => {
                code.dynamic = true;
                let name = format_ident!("__ayas_class_c{closure_index}");
                code.bindings.push(quote!(let #name = #expr;));
                code.pushes.push(quote!(
                    __ayas_parts.push(
                        #runtime::IntoOptionalAttrText::into_optional_attr_text(#name())
                            .unwrap_or_default()
                    );
                ));
                closure_index += 1;
            }
            ClassPart::Plain(expr) => {
                let name = format_ident!("__ayas_class_p{plain_index}");
                code.bindings.push(quote!(let #name = (#expr).to_string();));
                code.pushes.push(quote!(__ayas_parts.push(#name.clone());));
                plain_index += 1;
            }
        }
    }
    code
}

fn class_builder_tokens(parts: &[ClassPart<'_>], runtime: &TokenStream) -> TokenStream {
    let code = class_code(parts, runtime);
    let bindings = code.bindings;
    let pushes = code.pushes;
    let init = quote!(
        let mut __ayas_parts: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
    );
    let join = quote!(
        let __ayas_joined = __ayas_parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<::std::vec::Vec<_>>()
            .join(" ");
    );
    if code.dynamic {
        quote!({
            #(#bindings)*
            #runtime::Attr::dynamic("class", move || {
                #init
                #(#pushes)*
                #join
                ::std::option::Option::Some(__ayas_joined)
            })
        })
    } else {
        quote!({
            #(#bindings)*
            #init
            #(#pushes)*
            #join
            #runtime::Attr::text("class", __ayas_joined)
        })
    }
}
