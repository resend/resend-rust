## resend-rs

[![Build Status][action-badge]][action-url]
[![Crate Docs][docs-badge]][docs-url]
[![Crate Version][crates-badge]][crates-url]

The official [Resend](https://resend.com) client.

Add with:

```sh
cargo add resend-rs
cargo add tokio -F macros,rt-multi-thread
```

[Create an API key](https://resend.com/api-keys) and set `RESEND_API_KEY` in your
[server environment](https://resend.com/docs/create-an-api-key#use-the-api-key-in-your-code)
before starting your app. Keep the key out of source code.

```rust,no_run
use resend_rs::Resend;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("RESEND_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .ok_or("Set RESEND_API_KEY")?;
    let resend = Resend::new(&api_key);

    Ok(())
}
```

Emails are sent via the `Resend` client which provides both a synchronous and
asynchronous send method. The two are mutually exclusive and accessible via the
`blocking` feature. The crate uses [reqwest] and [serde] internally.

### Documentation

Crate documentation is available in [docsrs][docs-url]. Example usage is available in the
[get started guide][get-started] on the Resend website, you can also find examples in the
[API reference][resend-api-ref].

### Features

- `blocking` to enable the blocking client.
- `native-tls` to use system-native TLS. **Enabled by default**.
- `rustls-tls` to use TLS backed by `rustls`.
- `reqwest-middleware` to route requests through a `reqwest_middleware::ClientWithMiddleware`
  (async only).
- WASM support (see [example](https://github.com/resend/resend-rust/tree/main/examples/cf-worker))

### Variables

- `RESEND_API_KEY` is required by `Resend::default()`, which panics if the variable is missing.
- `RESEND_BASE_URL` to override the default base address:
  `https://api.resend.com` (Optional).
- `RESEND_RATE_LIMIT` to set the maximum number of requests per 1.1 seconds. Defaults to `9`
  (Resend allows 10 per second). This can be overridden per client with
  `ConfigBuilder::rate_limit`, including disabling the client-side limiter with `None`. See
  [the docs](https://docs.rs/resend-rs/latest/resend_rs/#rate-limits) for more information.

> <div class="warning">WARNING: Rate limiting, including `ConfigBuilder::rate_limit`, only applies when using the async version (default) of the crate</div>

[action-badge]: https://img.shields.io/github/actions/workflow/status/resend/resend-rust/ci.yml
[action-url]: https://github.com/resend/resend-rust/actions/workflows/ci.yml
[crates-badge]: https://img.shields.io/crates/v/resend-rs
[crates-url]: https://crates.io/crates/resend-rs
[docs-badge]: https://img.shields.io/docsrs/resend-rs
[docs-url]: https://docs.rs/resend-rs
[reqwest]: https://github.com/seanmonstar/reqwest
[serde]: https://github.com/serde-rs/serde
[get-started]: https://resend.com/docs/send-with-rust
[resend-api-ref]: https://resend.com/docs/api-reference/
