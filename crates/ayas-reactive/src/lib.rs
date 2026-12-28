//! Fine-grained reactive primitives for Ayas.
//!
//! The crate provides `Copy` signals, lazy memos, effects and owner scopes on a
//! thread-local `ayas-fiber` default runtime.
//!
//! ```
//! use ayas_reactive::{Owner, memo, signal};
//!
//! let owner = Owner::new();
//! owner.with(|| {
//!     let count = signal(1);
//!     let doubled = memo(move || count.get() * 2);
//!     assert_eq!(doubled.get(), 2);
//!     count.set(5);
//!     assert_eq!(doubled.get(), 10);
//! });
//! owner.dispose();
//! ```

#![forbid(unsafe_code)]

mod effect;
mod memo;
mod owner;
mod runtime;
mod signal;

pub use effect::{Effect, effect};
pub use memo::{Memo, memo};
pub use owner::Owner;
pub use runtime::{batch, untrack};
pub use signal::{Signal, signal};
