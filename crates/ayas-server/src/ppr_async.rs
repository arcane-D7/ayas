//! Async PPR response streaming and escaped hole error fragments.

use std::convert::Infallible;
use std::time::Duration;

use axum::body::{Body as AxumBody, Bytes};
use http::{Response, StatusCode};
use tokio_stream::StreamExt;
use tokio_stream::wrappers::UnboundedReceiverStream;

use crate::body::Body;
use crate::context::RequestContext;
use crate::error::ServerError;
use crate::ppr::AsyncHole;
use crate::router::PprAsyncHandler;

/// Runs an async PPR handler and streams its shell before concurrently resolved holes.
pub(crate) fn ppr_response_async(
    handler: &PprAsyncHandler,
    context: &RequestContext,
    hmr_url: Option<&str>,
) -> Result<Response<Body>, ServerError> {
    let page = handler(context)?;
    let plan = ayas_render_ssr::render_document_shell_plan(&page.shell);
    if plan.hole_ids.len() != page.holes.len() {
        return Err(ServerError::internal(format!(
            "async PPR hole count mismatch: {} holes for {} placeholders",
            page.holes.len(),
            plan.hole_ids.len()
        )));
    }
    let shell = match hmr_url {
        Some(url) => crate::dev_hmr::inject_hmr_script(&plan.html, url),
        None => plan.html,
    };
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel::<Bytes>();
    for (id, hole) in plan.hole_ids.into_iter().zip(page.holes) {
        spawn_hole(sender.clone(), id, hole, page.timeout);
    }
    drop(sender);
    let stream = tokio_stream::once(Bytes::from(shell))
        .chain(UnboundedReceiverStream::new(receiver))
        .map(Ok::<Bytes, Infallible>);
    let mut response = Response::new(Body::from_axum(AxumBody::from_stream(stream)));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        http::header::CONTENT_TYPE,
        http::HeaderValue::from_static("text/html; charset=utf-8"),
    );
    response.headers_mut().insert(
        http::HeaderName::from_static("x-ayas-ppr"),
        http::HeaderValue::from_static("stream"),
    );
    Ok(response)
}

fn spawn_hole(
    sender: tokio::sync::mpsc::UnboundedSender<Bytes>,
    id: usize,
    hole: AsyncHole,
    timeout: Duration,
) {
    tokio::spawn(async move {
        let chunk = match tokio::time::timeout(timeout, hole.future).await {
            Ok(Ok(html)) => ayas_render_ssr::hole_swap_chunk(id, &html),
            Ok(Err(message)) => ayas_render_ssr::hole_swap_chunk(id, &error_fragment(id, &message)),
            Err(_) => {
                let message = format!("hole timed out after {}s", timeout.as_secs_f64());
                ayas_render_ssr::hole_swap_chunk(id, &error_fragment(id, &message))
            }
        };
        let _ = sender.send(Bytes::from(chunk));
    });
}

fn error_fragment(id: usize, message: &str) -> String {
    format!(
        "<div data-ayas-hole-error=\"{id}\" class=\"ayas-hole-error\">{}</div>",
        escape_html(message)
    )
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
