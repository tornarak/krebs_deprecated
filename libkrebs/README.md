# libkrebs

A Cheat-Engine-esque framework for safely scanning and editing other processes' memory.

Libkrebs comes with a Windows interface and Visual C++ signatures, but the general scanning interface is platform-agnostic.

For an example of Libkrebs being used to scan an actual process, check out the [C++ Integration Test](https://github.com/krebs-dev/libkrebs_cpp_integration_test).

# Patterns

The core of libkrebs is creating, and then scanning for, *scan patterns* (also sometimes known as signatures). A scan pattern is simply a vector of bytes combined with an optional parallel "mask vector" that determines whether certain bytes should be ignored.

The simplest scan pattern is the `BytePattern`:

```rust
let bytes = vec![0x01, 0x02, 0x03, 0x04];
let pattern : BytePattern = scan_pattern!(vec![0x01, 0x02, 0x03, 0x04]);
assert!(pattern.matches(&bytes));
```

Libkrebs includes two other kinds of patterns: the `WordPattern` and the `Simd32Pattern`. These offer additional speed, at the cost of constrained length and content.

All patterns can be matched against byte slices:

```rust
const MEM_TEST : [u8; 0xC] = [
	0x01, 0x02, 0x03, 0x04,	
	0xFF, 0x00, 0xFF, 0xFF, 
	0xFF, 0xFF, 0xFF, 0xFF,	
];

// `scan_buffer` returns a vector of ScanMatch structs
assert_eq!(pattern.scan_buffer(&MEM_TEST[..]).len(), 1);

// Matches on the first 4 bytes
assert!(pattern.matches(&MEM_TEST[..4]));
```

Patterns can have masks applied to only search for certain bytes:

```rust
let cool_bytes = vec![0x01, 0xFF, 0x03, 0xFF];
// ignore the second and fourth byte
// the mask is an option, because a pattern can have no mask
let mask = Some(vec![true, false, true, false]);
// `str_mask!` creates a mask from a string; '?' means "ignore"
assert_eq!(mask, str_mask!("X?X?"));
let masked_pattern = BytePattern::with_mask(pattern, str_mask);
assert!(masked_pattern.matches(&cool_bytes));
```

There are many ways to construct a pattern.

```rust
// Assuming little-endian integer encoding
let pattern_as_int : u32 = 0x04030201;
assert_eq!(pattern, primitive_pattern!(pattern_as_int));

// [0x04, 0x03, 0x02, 0x01, 0x01, 0x02, 0x03, 0x04]
let glued_together = primitive_pattern!(0x01020304) + primitive_pattern!(0x04030201);
```
