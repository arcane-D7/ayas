//! Parser for the `rsx!` macro: elements, attributes, children and fragments.

use proc_macro2::Span;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::token::Brace;
use syn::{Expr, Ident, LitStr, Token, braced};

use crate::validate;

/// The parsed `rsx!` tree.
pub struct RsxRoot {
    pub nodes: Vec<RsxNode>,
}

/// One child of an `rsx!` tree.
pub enum RsxNode {
    /// An HTML element.
    Element(RsxElement),
    /// A string literal rendered as a text node.
    Text(LitStr),
    /// A braced Rust expression.
    Expr(Expr),
    /// A `<>...</>` fragment.
    Fragment(Vec<RsxNode>),
}

/// A parsed element with its attributes and children.
pub struct RsxElement {
    pub tag: String,
    pub attrs: Vec<RsxAttr>,
    pub children: Vec<RsxNode>,
}

/// An attribute of an element or a spread.
pub enum RsxAttr {
    /// `name`, `name="literal"` or `name={expr}`.
    Named {
        name: String,
        span: Span,
        value: RsxAttrValue,
    },
    /// `{..expr}` spreading an iterator of attributes.
    Spread { expr: Expr },
}

/// The value form of a named attribute.
pub enum RsxAttrValue {
    /// Boolean attribute without a value (`disabled`).
    Empty,
    /// String literal value (`class="btn"`).
    LitStr(LitStr),
    /// Braced expression (`onclick={...}`, `class={...}`).
    Expr(Expr),
}

impl Parse for RsxRoot {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut nodes = Vec::new();
        while !input.is_empty() {
            if peek_closing(input) {
                return Err(input.error("unexpected closing tag"));
            }
            nodes.push(parse_node(input)?);
        }
        Ok(Self { nodes })
    }
}

fn validate_suspense_attrs(attrs: &[RsxAttr]) -> syn::Result<()> {
    let mut fallback = false;
    for attr in attrs {
        let RsxAttr::Named { name, span, value } = attr else {
            return Err(syn::Error::new(
                Span::call_site(),
                "`Suspense` does not accept spread attributes",
            ));
        };
        if name != "fallback" {
            return Err(syn::Error::new(
                *span,
                "`Suspense` only accepts the `fallback` attribute",
            ));
        }
        if fallback {
            return Err(syn::Error::new(
                *span,
                "duplicate `fallback` attribute on `<Suspense>`",
            ));
        }
        if !matches!(value, RsxAttrValue::Expr(_)) {
            return Err(syn::Error::new(
                *span,
                "`Suspense` requires `fallback={expression}`",
            ));
        }
        fallback = true;
    }
    if !fallback {
        return Err(syn::Error::new(
            Span::call_site(),
            "`Suspense` requires a `fallback={expression}` attribute",
        ));
    }
    Ok(())
}

/// Parses a full `rsx!` token stream.
pub fn parse_root(tokens: proc_macro2::TokenStream) -> syn::Result<RsxRoot> {
    syn::parse2::<RsxRoot>(tokens)
}

fn parse_node(input: ParseStream) -> syn::Result<RsxNode> {
    if input.peek(Token![<]) {
        input.parse::<Token![<]>()?;
        if input.peek(Token![>]) {
            input.parse::<Token![>]>()?;
            return parse_fragment_body(input);
        }
        return parse_element(input);
    }
    if input.peek(Brace) {
        return Ok(RsxNode::Expr(parse_braced_expr(input)?));
    }
    if input.peek(LitStr) {
        return Ok(RsxNode::Text(input.parse::<LitStr>()?));
    }
    Err(input.error("expected a child element, a string literal or a `{expression}`"))
}

fn parse_fragment_body(input: ParseStream) -> syn::Result<RsxNode> {
    let mut children = Vec::new();
    loop {
        if input.is_empty() {
            return Err(syn::Error::new(
                Span::call_site(),
                "missing closing tag `</>` for fragment",
            ));
        }
        if peek_closing(input) {
            input.parse::<Token![<]>()?;
            input.parse::<Token![/]>()?;
            if !input.peek(Token![>]) {
                return Err(input.error("fragments close with `</>`"));
            }
            input.parse::<Token![>]>()?;
            return Ok(RsxNode::Fragment(children));
        }
        children.push(parse_node(input)?);
    }
}

fn parse_element(input: ParseStream) -> syn::Result<RsxNode> {
    let tag_ident: Ident = input.call(IdentExt::parse_any)?;
    let tag = tag_ident.to_string();
    let tag_span = tag_ident.span();
    let is_suspense = tag == "Suspense";
    let def = if is_suspense {
        None
    } else {
        Some(validate::validate_element(&tag, tag_span)?)
    };

    let (attrs, self_closing) = parse_attributes(input)?;
    if is_suspense {
        validate_suspense_attrs(&attrs)?;
    } else if let Some(def) = def {
        validate::validate_attrs(def, &attrs)?;
    }

    let children = if self_closing {
        Vec::new()
    } else if let Some(definition) = def.filter(|definition| definition.void) {
        reject_void_closing_tag(input, &tag, definition.name)?;
        Vec::new()
    } else {
        parse_children(input, &tag, tag_span)?
    };
    Ok(RsxNode::Element(RsxElement {
        tag,
        attrs,
        children,
    }))
}

fn parse_attributes(input: ParseStream) -> syn::Result<(Vec<RsxAttr>, bool)> {
    let mut attrs = Vec::new();
    loop {
        if input.peek(Token![>]) {
            input.parse::<Token![>]>()?;
            return Ok((attrs, false));
        }
        if input.peek(Token![/]) {
            input.parse::<Token![/]>()?;
            input.parse::<Token![>]>()?;
            return Ok((attrs, true));
        }
        if input.is_empty() {
            return Err(input.error("unterminated element tag: expected `>` or `/>`"));
        }
        attrs.push(parse_attribute(input)?);
    }
}

fn parse_attribute(input: ParseStream) -> syn::Result<RsxAttr> {
    if input.peek(Brace) {
        let content;
        braced!(content in input);
        if !content.peek(Token![..]) {
            return Err(content.error("expected `..expr` inside an attribute spread"));
        }
        content.parse::<Token![..]>()?;
        let expr: Expr = content.parse()?;
        if !content.is_empty() {
            return Err(content.error("expected a single expression after `..`"));
        }
        return Ok(RsxAttr::Spread { expr });
    }
    let (name, span) = parse_attr_name(input)?;
    if input.peek(Token![=]) {
        input.parse::<Token![=]>()?;
        let value = if input.peek(Brace) {
            RsxAttrValue::Expr(parse_braced_expr(input)?)
        } else if input.peek(LitStr) {
            RsxAttrValue::LitStr(input.parse::<LitStr>()?)
        } else {
            return Err(
                input.error("expected a string literal or a `{expression}` attribute value")
            );
        };
        return Ok(RsxAttr::Named { name, span, value });
    }
    Ok(RsxAttr::Named {
        name,
        span,
        value: RsxAttrValue::Empty,
    })
}

fn parse_attr_name(input: ParseStream) -> syn::Result<(String, Span)> {
    let first: Ident = input.call(IdentExt::parse_any)?;
    let span = first.span();
    let mut name = first.to_string();
    while input.peek(Token![-]) {
        input.parse::<Token![-]>()?;
        let part: Ident = input.call(IdentExt::parse_any)?;
        name.push('-');
        name.push_str(&part.to_string());
    }
    Ok((name, span))
}

fn parse_braced_expr(input: ParseStream) -> syn::Result<Expr> {
    let content;
    braced!(content in input);
    let expr: Expr = content.parse()?;
    if !content.is_empty() {
        return Err(content.error("expected a single expression inside `{...}`"));
    }
    Ok(expr)
}

fn parse_children(input: ParseStream, tag: &str, tag_span: Span) -> syn::Result<Vec<RsxNode>> {
    let mut children = Vec::new();
    loop {
        if input.is_empty() {
            return Err(syn::Error::new(
                tag_span,
                format!("missing closing tag `</{tag}>`"),
            ));
        }
        if peek_closing(input) {
            input.parse::<Token![<]>()?;
            input.parse::<Token![/]>()?;
            let close: Ident = input.call(IdentExt::parse_any)?;
            let close_span = close.span();
            input.parse::<Token![>]>()?;
            if close != tag {
                return Err(syn::Error::new(
                    close_span,
                    format!("closing tag `</{close}>` does not match open tag `<{tag}>`"),
                ));
            }
            return Ok(children);
        }
        children.push(parse_node(input)?);
    }
}

/// Rejects `<br></br>` style closing tags on void elements with a clear message.
fn reject_void_closing_tag(input: ParseStream, tag: &str, name: &str) -> syn::Result<()> {
    if !input.peek(Token![<]) {
        return Ok(());
    }
    let fork = input.fork();
    if fork.parse::<Token![<]>().is_err() || !fork.peek(Token![/]) {
        return Ok(());
    }
    fork.parse::<Token![/]>()?;
    let close: Ident = match fork.call(IdentExt::parse_any) {
        Ok(close) => close,
        Err(_) => return Ok(()),
    };
    if close == tag {
        return Err(syn::Error::new(
            close.span(),
            format!("void element `<{name}>` cannot have a closing tag or children"),
        ));
    }
    Ok(())
}

/// True when the next tokens are `</` (a closing tag).
fn peek_closing(input: ParseStream) -> bool {
    let fork = input.fork();
    fork.peek(Token![<]) && fork.parse::<Token![<]>().is_ok() && fork.peek(Token![/])
}
