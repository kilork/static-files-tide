# static-files-tide

[Tide](https://docs.rs/tide/0.16/tide/) endpoint integration for embedding and serving [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) resources.

## Features

- Embeds static files in the executable with `static-files`.
- Implements [`tide::Endpoint`](https://docs.rs/tide/0.16/tide/trait.Endpoint.html) for direct route registration.
- ETag/conditional request handling, `GET`/`HEAD`, index resolution, and SPA fallback.
- Explicit compatibility features for `static-files` 0.2 and 0.3.

## Installation

```toml
[dependencies]
tide = "0.16"
static-files = "0.3.3"
static-files-tide = "0.16"

[build-dependencies]
static-files = "0.3.3"
```

Legacy `static-files` 0.2 build:

```toml
static-files-tide = { version = "0.16", default-features = false, features = ["static-files-02"] }
```

## Quick start

Add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Register the endpoint in `src/main.rs`:

```rust, ignore
use static_files_tide::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[async_std::main]
async fn main() -> tide::Result<()> {
    let files = ResourceFiles::new("/", generate()).resolve_not_found_to_root();
    let mut app = tide::new();
    app.at("/").get(files.clone());
    app.at("/*path").get(files);
    app.listen("127.0.0.1:8080").await?;
    Ok(())
}
```

Registering both `/` and `/*path` serves the root entry and nested assets through the same embedded resource map.

## Runnable example

The complete demo is in [`examples/demo`](https://github.com/kilork/static-files-tide/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

It listens on `http://127.0.0.1:8080` and supports `BIND` overrides:

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # SPA fallback
curl -i -X POST http://127.0.0.1:8080/       # 405 Method Not Allowed
```

## Configuration

- `ResourceFiles::new(path, generate())` mounts at the given URL prefix.
- `.do_not_resolve_defaults()` disables directory-to-`index.html` resolution.
- `.resolve_not_found_to("app.html")` or `.resolve_not_found_to_root()` adds SPA fallback behavior.
- Responses carry `Content-Type` and `ETag`; `If-None-Match` yields `304`, failing `If-Match` yields `412`.
- Unsupported HTTP methods return `405` with `Allow: GET, HEAD`.

## Version compatibility

- Crate version tracks the [`tide`](https://docs.rs/tide/0.16/tide/) line (`0.16.x` for [`tide`](https://docs.rs/tide/0.16/tide/) `0.16.x`).
- Default feature: `static-files-03`; optional legacy feature: `static-files-02`.
- New incompatible `static-files` lines are additive features; changing the default or removing one is a breaking crate version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).
