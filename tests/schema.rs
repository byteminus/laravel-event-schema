use std::num::NonZeroU16;

use laravel::Application;
use laravel_event_schema::{Envelope, EventSchema, SchemaError};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct OrderPlaced {
    order_id: u64,
}

impl EventSchema for OrderPlaced {
    const NAME: &'static str = "order.placed";
    const VERSION: NonZeroU16 = NonZeroU16::new(1).unwrap();
}

#[test]
fn round_trips_typed_metadata_and_payload() {
    let envelope = Envelope::new(OrderPlaced { order_id: 42 }).unwrap();
    let encoded = serde_json::to_vec(&envelope).unwrap();

    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&encoded).unwrap(),
        json!({"type":"order.placed", "version":1, "payload":{"order_id":42}})
    );
    assert_eq!(
        Envelope::<OrderPlaced>::from_json(&encoded).unwrap(),
        envelope
    );
}

#[test]
fn distinguishes_identity_and_payload_failures() {
    assert!(matches!(
        Envelope::<OrderPlaced>::from_json(
            br#"{"type":"order.cancelled","version":1,"payload":{}}"#
        ),
        Err(SchemaError::UnexpectedName { .. })
    ));
    assert!(matches!(
        Envelope::<OrderPlaced>::from_json(br#"{"type":"order.placed","version":2,"payload":{}}"#),
        Err(SchemaError::UnsupportedVersion { actual: 2, .. })
    ));
    assert!(matches!(
        Envelope::<OrderPlaced>::from_json(br#"{"type":"order.placed","version":1,"payload":{}}"#),
        Err(SchemaError::Payload(_))
    ));
    assert!(matches!(
        Envelope::<OrderPlaced>::from_json(br#"{}"#),
        Err(SchemaError::Envelope(_))
    ));
}

#[test]
fn rejects_an_invalid_declared_name() {
    #[derive(Debug)]
    struct Invalid;

    impl EventSchema for Invalid {
        const NAME: &'static str = "Orders..placed";
        const VERSION: NonZeroU16 = NonZeroU16::MIN;
    }

    assert!(matches!(
        Envelope::new(Invalid),
        Err(SchemaError::InvalidName("Orders..placed"))
    ));
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .create()
}

#[laravel::test(app = create)]
async fn dispatches_the_validated_envelope(_app: Application) {
    let events = laravel::event::fake();
    Envelope::new(OrderPlaced { order_id: 42 })
        .unwrap()
        .dispatch()
        .await
        .unwrap();
    events.assert_dispatched_where::<Envelope<OrderPlaced>>(|event| event.payload().order_id == 42);
}
