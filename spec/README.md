# Vendored Resend OpenAPI spec

`resend.yaml` is a pinned copy of:

<https://github.com/resend/resend-openapi/blob/main/resend.yaml>

The upstream commit is recorded in [`UPSTREAM_COMMIT`](UPSTREAM_COMMIT). It is checked in so
local contract checks and CI do not depend on `main` changing or GitHub being reachable.

This file is used as an HTTP contract for tools such as Prism. It is not generated from this
crate and does not describe the Rust API.

## Update it

Use the Nu script:

```nu
nu ./scripts/update-openapi.nu
```

This resolves the current `resend-openapi` `main` commit and updates both `resend.yaml` and
`UPSTREAM_COMMIT`. To pin an explicit commit instead:

```nu
nu ./scripts/update-openapi.nu <40-character-commit-sha>
```

Review the diff before committing. The upstream spec targets the Node SDK and can lag or differ
from the live API, so treat reported mismatches as review signals rather than automatic proof of
a crate bug.

## Validation proxy

Start Prism as a validating proxy in one terminal:

```nu
nu ./scripts/prism-proxy.nu
```

In another terminal, set `RESEND_API_KEY` in your environment for a dedicated test account.
These tests make live requests and can create and delete real resources.

Point the SDK at the proxy and run the tests:

```nu
$env.RESEND_BASE_URL = "http://127.0.0.1:4010"
cargo test
```

Prism forwards requests to the real API, so stateful create/get/list tests still work. It validates
both requests and responses against the pinned spec, but only logs violations; it does not reject
or replace traffic (though it may add diagnostic response headers such as `sl-violations`). A
logged violation does not make the test fail: tests still fail if the SDK rejects a response or an
assertion fails.

Run the live/stateful suite this way manually or on a schedule. Do not run destructive tests in
CI without a dedicated test account.
