//! Runtime-checked thread affinity wrapper for `!Send` values.

use std::mem::ManuallyDrop;
use std::thread;

/// Wraps a `!Send` value that must only be accessed or dropped on the thread
/// that created it.
///
/// This enables running thread-local work (such as feeding `html5ever`/`xml5ever`
/// parsers, which contain `NonAtomic` reference-counted state) inside scopes whose
/// type signature requires `Send` (such as PyO3's `py.detach`), while enforcing
/// creator-thread affinity at runtime.
pub struct ThreadBound<T> {
    thread_id: thread::ThreadId,
    value: ManuallyDrop<T>,
}

// SAFETY: Every access to `value` verifies `thread::current().id() == self.thread_id`,
// and `Drop` only runs `T::drop` on `self.thread_id`.
unsafe impl<T> Send for ThreadBound<T> {}
// SAFETY: No `&T` is exposed from `&ThreadBound<T>`, and `&mut T` / `T`
// accesses verify `thread::current().id() == self.thread_id`, so `T` can never
// be accessed concurrently or from another thread.
unsafe impl<T> Sync for ThreadBound<T> {}

impl<T> ThreadBound<T> {
    /// Binds `value` to the current thread.
    #[inline]
    pub fn new(value: T) -> Self {
        Self { thread_id: thread::current().id(), value: ManuallyDrop::new(value) }
    }

    #[inline]
    fn assert_thread(&self) {
        assert_eq!(
            thread::current().id(),
            self.thread_id,
            "thread-bound value accessed from another thread",
        );
    }

    /// Returns a mutable reference to the inner value if called on the creator thread.
    ///
    /// # Panics
    ///
    /// Panics if called from a thread other than the one that constructed `self`.
    #[inline]
    pub fn get_mut(&mut self) -> &mut T {
        self.assert_thread();
        &mut self.value
    }

    /// Unwraps and returns the inner value if called on the creator thread.
    ///
    /// # Panics
    ///
    /// Panics if called from a thread other than the one that constructed `self`.
    pub fn into_inner(mut self) -> T {
        self.assert_thread();
        // SAFETY: `self` is forgotten immediately after taking `value`, so
        // `Drop` does not run on the moved-out `ManuallyDrop`.
        let value = unsafe { ManuallyDrop::take(&mut self.value) };
        std::mem::forget(self);
        value
    }
}

impl<T> Drop for ThreadBound<T> {
    fn drop(&mut self) {
        if thread::current().id() == self.thread_id {
            // SAFETY: `self.value` is still initialized and we are on the
            // thread that created `T`.
            unsafe { ManuallyDrop::drop(&mut self.value) };
        }
        // If dropped on a foreign thread (e.g., Python GC), intentionally skip
        // dropping `!Send` `T`, matching PyO3's `unsendable` drop behavior.
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::ThreadBound;

    #[test]
    fn allows_creator_thread_access_and_unwrap() {
        let mut bound = ThreadBound::new(Rc::new(41));
        assert_eq!(**bound.get_mut(), 41);
        let rc = bound.into_inner();
        assert_eq!(*rc, 41);
    }

    #[test]
    fn rejects_foreign_thread_access_and_skips_foreign_drop() {
        let mut bound = ThreadBound::new(Rc::new(7));
        let handle = std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = bound.get_mut();
            }));
            assert!(result.is_err());
        });
        handle.join().unwrap();
    }
}
