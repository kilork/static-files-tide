# static-files-tide

Tide endpoint for embedding `static-files` resources.

## Usage

```toml
[dependencies]
tide = "0.16"
static-files = "0.3.1"
static-files-tide = "0.16"

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use static_files_tide::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

let mut app = tide::new();
app.at("/").get(ResourceFiles::new("/", generate()));
```

## Version compatibility

- Crate version tracks the `tide` line (`0.16.x` for `tide` `0.16.x`).
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Adding a new `static-files` compatibility line is an additive feature; changing the default or removing a line is a breaking version change.
- Supports `do_not_resolve_defaults()`, `resolve_not_found_to(...)`, and `resolve_not_found_to_root()`.
