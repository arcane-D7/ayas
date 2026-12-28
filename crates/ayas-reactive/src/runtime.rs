//! Compatibility runtime operations delegated to `ayas-fiber`.
use std::rc::Rc;

pub(crate) type NodeId = usize;
pub(crate) fn alloc_source(cell: Rc<dyn std::any::Any>) -> NodeId {
    ayas_fiber::bridge::alloc_source_any(cell)
}
pub(crate) fn alloc_memo(cell: Rc<dyn std::any::Any>) -> NodeId {
    ayas_fiber::bridge::alloc_memo_any(cell)
}
pub(crate) fn source_cell(id: NodeId) -> Rc<dyn std::any::Any> {
    ayas_fiber::bridge::source_cell(id)
}
pub(crate) fn memo_cell(id: NodeId) -> Rc<dyn std::any::Any> {
    ayas_fiber::bridge::memo_cell(id)
}
pub(crate) fn take_memo_dirty(id: NodeId) -> bool {
    ayas_fiber::bridge::take_memo_dirty(id)
}
pub(crate) fn track(id: NodeId) {
    ayas_fiber::bridge::track(id);
}
pub(crate) fn evaluate_observer<R>(id: NodeId, f: impl FnOnce() -> R) -> R {
    ayas_fiber::bridge::evaluate_observer(id, f)
}
pub(crate) fn notify(id: NodeId) {
    ayas_fiber::bridge::notify(id);
}
pub(crate) fn dispose_node(id: NodeId) {
    ayas_fiber::bridge::dispose_node(id);
}
/// Suspends dependency tracking while `f` runs.
pub fn untrack<R>(f: impl FnOnce() -> R) -> R {
    ayas_fiber::bridge::untrack(f)
}
/// Groups writes so effects run once when the outermost batch ends.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    ayas_fiber::bridge::batch(f)
}
