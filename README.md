# Laravel Event Schema

Share versioned JSON event contracts and dispatch validated envelopes through Laravel Rust's event system. Each payload type declares a stable name and a nonzero version. The decoder checks both before decoding the typed payload.

Requires Laravel Rust 0.2 and Rust 1.99 or later.

```sh
cargo add laravel-event-schema --git https://github.com/byteminus/laravel-event-schema --tag v1.0.0
cargo add serde --features derive
```

```rust
use std::num::NonZeroU16;

use laravel_event_schema::{Envelope, EventSchema};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct OrderPlaced {
    order_id: u64,
}

impl EventSchema for OrderPlaced {
    const NAME: &'static str = "order.placed";
    const VERSION: NonZeroU16 = NonZeroU16::MIN;
}

async fn import_event(bytes: &[u8]) -> laravel::Result<()> {
    Envelope::<OrderPlaced>::from_json(bytes)?.dispatch().await
}
```

The wire format has three fields.

```json
{"type":"order.placed","version":1,"payload":{"order_id":42}}
```

Register a Laravel listener with `Event<Envelope<OrderPlaced>>` and read the typed body with `event.payload()`. Dispatch inside the application context. This crate defines the envelope contract. The caller chooses how to authenticate, store, and transport events.

Use a separate payload type for each incompatible version when consumers must handle more than one version at the same time. The schema version is explicit and independent of the crate's Cargo version.

Run `cargo run --example encode` to see the JSON contract. Run `cargo test --all-targets` to verify the codec and native dispatch.

MIT
