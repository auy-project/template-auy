use super::*;
use crate::ast::{AssetKey, SpanCoord};
use alloc::string::ToString;

#[test]
fn asset_position_maps_to_closed_metadata() {
    for (position, expected) in [
        (AssetPosition::Head, "AssetPosition :: Head"),
        (AssetPosition::BodyEnd, "AssetPosition :: BodyEnd"),
    ] {
        let asset = Asset {
            key: AssetKey::new("app.js"),
            pos: position,
            span: SpanCoord::new(1, 1),
        };
        let tokens = asset_meta(&asset).to_string();
        assert!(tokens.contains(expected), "{tokens}");
        assert!(!tokens.contains("\"head\""), "{tokens}");
        assert!(!tokens.contains("\"body_end\""), "{tokens}");
    }
}
