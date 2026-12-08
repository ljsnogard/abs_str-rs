# abs_str

Provide traits to encapsulate all kinds of string implementations from any
third-party crates.

## Build

The default build works on stable. `String::insert` / `remove` / `split_off` /
`retain` rely on the nightly `allocator_ext` traits (`AllocatorNightly` /
`AllocatorClone`) and are gated behind the `nightly` feature:

```bash
cargo build                    # stable
cargo build --features nightly # nightly, enables the extra methods
```

# Why

Sometimes you have to mix all kinds of different `str`s in your code, but you
need a generalized interface and a contract of common behaviours. 