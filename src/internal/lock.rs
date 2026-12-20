/// Shorthand for `std::sync::Arc<parking_lot::Mutex<T>>`
pub type ArcMutex<T> = std::sync::Arc<parking_lot::Mutex<T>>;

/// Shorthand for `std::sync::Arc::new(parking_lot::Mutex::new(val))`
#[inline(always)]
pub fn new_arc_mutex<T>(val: T) -> ArcMutex<T> {
    std::sync::Arc::new(parking_lot::Mutex::new(val))
}
