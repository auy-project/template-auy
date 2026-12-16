//! Paridade de bytes é automática; paridade de DOM permanece manual.

use template_auy::prelude::*;

#[test]
fn bytes_and_dom_are_distinct() {
    let equal = compare_bytes("<p>x</p>", "<p>x</p>");
    assert_eq!(equal.outcome(), ParityOutcome::Equal);
    assert_eq!(equal.mode(), ParityMode::Bytes);

    let different = compare_bytes("<p>x</p>", "<p>y</p>");
    assert_eq!(different.outcome(), ParityOutcome::Different);

    let dom = compare_dom();
    assert_eq!(dom.mode(), ParityMode::Dom);
    assert_eq!(dom.outcome(), ParityOutcome::Manual);
}
