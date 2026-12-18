//! Some macros for easily dealing with patterns and permissions.

/* Pattern Creation Macros */

/// Creates a pattern consisting of `n` null bytes.
#[macro_export]
macro_rules! null_bytes {
    ($n : expr) => {
        $crate::pattern_scan::BytePattern::new(vec![0x00; ($n)], None)
    };
}

/// Creates a pattern consisting of `n` bytes that are all ignored.
#[macro_export]
macro_rules! ignore_bytes {
    ($n : expr) => {
        $crate::pattern_scan::BytePattern::new(vec![0x00; ($n)], Some(vec![false; ($n)]))
    };
}

/// Creates a pattern from the given byte vector (and optional mask)
#[macro_export]
macro_rules! scan_pattern {
    ($n : expr) => {
        $crate::pattern_scan::BytePattern::new(($n), None)
    };
    ($n : expr, $m : expr) => {
        $crate::pattern_scan::BytePattern::new(($n), Some($m))
    };
}

/// Creates a pattern from the given primitive,
/// "primitive" being anything that implements [`Copy`].
#[macro_export]
macro_rules! primitive_pattern {
    ($n : expr) => {
        $crate::pattern_scan::BytePattern::new($crate::util::to_bytes($n), None)
    };
    ($n : expr, $m : expr) => {
        $crate::pattern_scan::BytePattern::new($crate::util::to_bytes($n), Some($m))
    };
}

/// Creates a pattern from the given string (and optional mask)
#[macro_export]
macro_rules! str_pattern {
    ($n : expr) => {
        $crate::pattern_scan::BytePattern::new(($n as &str).bytes().collect(), None)
    };
    ($n : expr, $m : expr) => {
        $crate::pattern_scan::BytePattern::new(($n as &str).bytes().collect(), Some($m))
    };
}

/// Creates a mask from the string.
///
/// All characters other than `'?'` become `true`.
#[macro_export]
macro_rules! str_mask {
    ($s : expr) => {
        Some((($s) as &str).bytes().map(|c| c != b'?').collect())
    };
}

/// Creates a mask from the slice.
///
/// All non-zero values become `true`.
#[macro_export]
macro_rules! bytes_mask {
    ($b : expr) => {
        Some((($b) as &[u8]).iter().map(|b| *b != 0x00).collect())
    };
}

/* Address Range */
/// Syntactic sugar for [`AddressRange::new`](crate::mem_reader::AddressRange::new).
#[macro_export]
macro_rules! addr_range {
    ($s : expr, $e : expr) => {
        $crate::mem::AddressRange::new($s, $e)
    };
}

/* Try or String */
/// Similar to the `?`operator, but converts the error to `String` if there is one.
#[macro_export]
macro_rules! try_or_string {
    ($r : expr) => {
        match $r {
            Ok(ok_val) => ok_val,
            Err(err_msg) => return Err(err_msg.to_string()),
        }
    };
}
