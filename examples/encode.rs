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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event = Envelope::new(OrderPlaced { order_id: 42 })?;
    let json = serde_json::to_string(&event)?;
    let decoded = Envelope::<OrderPlaced>::from_json(json.as_bytes())?;
    assert_eq!(decoded.into_payload().order_id, 42);
    println!("{json}");
    Ok(())
}
