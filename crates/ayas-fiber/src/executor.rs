//! Owner-thread executors for local runtime tasks.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Schedules local tasks on the thread that owns the runtime.
///
/// Tasks may capture `!Send` runtime state. Implementations must not transfer them
/// to another thread. Deferred implementations should override
/// [`Executor::is_immediate`].
pub trait Executor {
    /// Schedules a task on this executor's owner thread.
    fn schedule(&self, task: Box<dyn FnOnce()>);

    /// Reports whether scheduled tasks run synchronously.
    fn is_immediate(&self) -> bool {
        false
    }
}

/// Executor that runs every task synchronously.
#[derive(Clone, Copy, Debug, Default)]
pub struct ImmediateExecutor;

impl Executor for ImmediateExecutor {
    fn schedule(&self, task: Box<dyn FnOnce()>) {
        task();
    }

    fn is_immediate(&self) -> bool {
        true
    }
}

type Task = Box<dyn FnOnce()>;

/// FIFO executor for deterministic owner-thread draining.
#[derive(Clone, Default)]
pub struct QueueExecutor {
    queue: Rc<RefCell<VecDeque<Task>>>,
}

impl QueueExecutor {
    /// Creates an empty task queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs queued work, including tasks added by running tasks, and returns its count.
    pub fn run_pending(&self) -> usize {
        let mut count = 0;
        loop {
            let snapshot = self.queue.borrow_mut().drain(..).collect::<Vec<_>>();
            if snapshot.is_empty() {
                return count;
            }
            for task in snapshot {
                task();
                count += 1;
            }
        }
    }

    /// Returns whether no tasks are waiting.
    pub fn is_empty(&self) -> bool {
        self.queue.borrow().is_empty()
    }
}

impl Executor for QueueExecutor {
    fn schedule(&self, task: Box<dyn FnOnce()>) {
        self.queue.borrow_mut().push_back(task);
    }
}
