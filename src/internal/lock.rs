/// Shorthand for `std::sync::Arc<parking_lot::Mutex<T>>`
pub type ArcMutex<T> = std::sync::Arc<parking_lot::Mutex<T>>;

/// Shorthand for `std::sync::Arc::new(parking_lot::Mutex::new(val))`
#[inline(always)]
pub fn new_arc_mutex<T>(val: T) -> ArcMutex<T> {
    std::sync::Arc::new(parking_lot::Mutex::new(val))
}

/// Locks two mutexes in pointer-address order to avoid AB/BA deadlocks.
///
/// Callers must ensure `a` and `b` do not point to the same mutex (otherwise locking
/// twice on the same thread would deadlock).
#[inline]
pub fn lock_ordered<'a, T>(
    a: &'a parking_lot::Mutex<T>,
    b: &'a parking_lot::Mutex<T>,
) -> (parking_lot::MutexGuard<'a, T>, parking_lot::MutexGuard<'a, T>) {
    if std::ptr::from_ref(a) < std::ptr::from_ref(b) {
        (a.lock(), b.lock())
    } else {
        let right = b.lock();
        let left = a.lock();
        (left, right)
    }
}
