use std::convert::TryInto;
use std::fmt::Display;

use super::{BytePattern, FromBytes, ScanMatch, ScanPattern, ALIGN_SIZE};
use crate::mem::MemAddress;
use crate::util::{concat_masks, concat_vecs};

use core_simd::u8x32;

/// arch pattern consisting of a single 32-byte SIMD vector.
/// The supplied value must be 32 bytes in length.
///
/// This pattern is ridiculously fast - about 70% faster than [`BytePattern`].
///
/// # Example
///
/// ```
/// #[macro_use]
/// extern crate libkrebs;
/// use libkrebs::pattern_scan::*;
/// use libkrebs::vcpp;
///
/// pub fn main() {
/// 	// Let's make a basic string pattern...
/// 	let byte_pattern : BytePattern = vcpp::string::str_to_pattern("string test");
///
/// 	// With SIMD vectors, our CPU can compare lots of bytes in just one instruction.
/// 	// This means that we can check for an entire string in an instant!
///     // Note that `str_to_pattern` returns a 24-byte pattern.
/// 	// The SIMD pattern constructor automatically adds the dead space at the end.
/// 	let simd_pattern : Simd32Pattern = Simd32Pattern::from(byte_pattern);
/// }
/// ```
///
/// As all comparisons take the same amount of time, the amount of dead space is not important.
/// You can scan for a 4-byte integer with 28 bytes of ignored space and it'll still probably
/// be faster than anything else.
#[derive(Clone)]
pub struct Simd32Pattern {
    value: u8x32,
    mask: Option<u8x32>,
    masked_value: u8x32,

    true_len: usize,
}

impl Simd32Pattern {
    fn with_true_len(p_value: Vec<u8>, mask: Option<Vec<bool>>, true_len: usize) -> Self {
        assert_eq!(p_value.len(), 32, "Value must be 32 bytes");
        if let Some(mask_vec) = &mask {
            assert_eq!(mask_vec.len(), 32, "Mask must be 32 bytes");
        }

        let pattern_array: [u8; 32] = p_value.as_slice().try_into().unwrap();
        let value: u8x32 = u8x32::from_array(pattern_array);

        let mask: Option<u8x32> = mask.clone().map(|v| -> u8x32 {
            u8x32::from_array(
                v.iter()
                    .map(|b| if *b { 0xFF } else { 0x00 })
                    .collect::<Vec<u8>>()
                    .as_slice()
                    .try_into()
                    .unwrap(),
            )
        });

        let masked_value = match mask {
            None => value,
            Some(mask) => value & mask,
        };

        Self {
            value,
            mask,
            masked_value,

            true_len,
        }
    }
}

impl From<&dyn ScanPattern> for Simd32Pattern {
    fn from(other: &dyn ScanPattern) -> Self {
        let len = other.len();
        assert!(
            len <= 32,
            "Expected pattern with <= 32 bytes, got one with {} bytes",
            len
        );

        if len < 32 {
            let padded_val = concat_vecs(other.value(), vec![0x00; 32 - len]);
            let padded_mask = concat_masks(other.mask(), Some(vec![false; 32 - len]), 32);

            Self::with_true_len(padded_val, padded_mask, len)
        } else {
            Self::new(other.value(), other.mask())
        }
    }
}

impl From<BytePattern> for Simd32Pattern {
    fn from(other: BytePattern) -> Self {
        Self::from(&other as &dyn ScanPattern)
    }
}

impl FromBytes for Simd32Pattern {
    fn new(value: Vec<u8>, mask: Option<Vec<bool>>) -> Self {
        Self::with_true_len(value, mask, 32)
    }
}

impl ScanPattern for Simd32Pattern {
    fn len(&self) -> usize {
        32usize
    }

    fn true_len(&self) -> usize {
        self.true_len
    }

    fn value(&self) -> Vec<u8> {
        let out: [u8; 32] = self.value.to_array();

        Vec::from(&out[0..self.true_len()])
    }

    fn mask(&self) -> Option<Vec<bool>> {
        self.mask.map(|mask_simd| {
            let out: [u8; 32] = mask_simd.to_array();

            (&out[0..self.true_len()])
                .iter()
                .map(|n| *n != 0u8)
                .collect()
        })
    }

    fn matches(&self, buf: &[u8]) -> bool {
        debug_assert_eq!(buf.len(), 32, "Slice and pattern have unequal sizes");
        let arr: [u8; 32] = buf.try_into().unwrap();
        let buf_as_simd: u8x32 = u8x32::from_array(arr);

        match self.mask {
            None => self.value == buf_as_simd,
            Some(mask) => self.value == (buf_as_simd & mask),
        }
    }

    fn scan_buffer(&self, base_addr: MemAddress, buf: &[u8]) -> Vec<ScanMatch> {
        let pattern_len = self.len();
        let data_len = self.true_len();
        assert!(buf.len() >= pattern_len, "Pattern is larger than Buffer");

        let mut loader_array: [u8; 32] = [0; 32];
        let mut matches: Vec<ScanMatch> = Vec::new();
        match self.mask {
            Some(mask) => {
                for (word_offset, check_slice) in
                    buf.windows(pattern_len).step_by(ALIGN_SIZE).enumerate()
                {
                    loader_array.copy_from_slice(check_slice);
                    if self.value == (u8x32::from_array(loader_array) & mask) {
                        matches.push(ScanMatch {
                            addr: base_addr + (word_offset * ALIGN_SIZE) as MemAddress,
                            value: Vec::from(&check_slice[0..data_len]),
                        });
                    }
                }
            }
            None => {
                for (word_offset, check_slice) in
                    buf.windows(pattern_len).step_by(ALIGN_SIZE).enumerate()
                {
                    loader_array.copy_from_slice(check_slice);
                    if self.value == u8x32::from_array(loader_array) {
                        matches.push(ScanMatch {
                            addr: base_addr + (word_offset * ALIGN_SIZE) as MemAddress,
                            value: Vec::from(&check_slice[0..data_len]),
                        });
                    }
                }
            }
        }

        matches
    }
}

impl Display for Simd32Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self as &(dyn ScanPattern))
    }
}

impl PartialEq for Simd32Pattern {
    fn eq(&self, other: &Self) -> bool {
        self as &(dyn ScanPattern) == other as &(dyn ScanPattern)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_pattern_value() {
        let pattern = Simd32Pattern::from(scan_pattern!(vec![1, 2, 3, 4]));

        assert_eq!(pattern.value(), vec![1, 2, 3, 4]);
    }

    #[test]
    fn simd_pattern_mask() {
        let pattern = Simd32Pattern::from(scan_pattern!(
            vec![1, 2, 3, 4],
            vec![true, false, true, false]
        ));

        assert_eq!(pattern.mask(), Some(vec![true, false, true, false]));
    }
}
