# serde support

Enable the `serde` feature to serialize and deserialize the public types.

```toml
[dependencies]
sinf = { version = "0.1", features = ["serde"] }
serde_json = "1"
```

```rust
use sinf::system::System;

if let Ok(mut sys) = System::new_all() {
    sys.refresh_all();
    println!("{}", serde_json::to_string(&sys).unwrap());
}
```

Most public types implement `Serialize` and `Deserialize`. Types that cannot
be reconstructed from data (opaque platform handles) are serialized through
their public representation.

Note: the `serde` feature was previously exposed as a crate-level document
snippet; it is now documented here.
