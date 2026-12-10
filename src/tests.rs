use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Behind, Regulations, State};
use xcore::settings::Applies;

use crate::Eidas;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(&Regulations::default().with(Box::new(Eidas)).expect("held"));
}

#[test]
fn each_location_on_its_side_is_a_gap_until_a_seal_can_be_declared() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Eidas);
    let sealed = &probed
        .requirement("Advanced seals on what is sent")
        .expect("asked")
        .finding;
    assert_eq!(sealed.state(), State::Gap);
    assert_eq!(sealed.behind(), [Behind::location(Applies::Send, "out")]);
    let validated = &probed
        .requirement("Signatures and seals validated on receipt")
        .expect("asked")
        .finding;
    assert_eq!(
        validated.behind(),
        [Behind::location(Applies::Receive, "in")]
    );
}

#[test]
fn a_node_without_locations_seals_and_validates_nothing() {
    let composed = Composed::of("");
    let probed = composed.probed_with(&Eidas);
    assert_eq!(probed.tally().not_applicable, 2);
    let sealed = &probed
        .requirement("Advanced seals on what is sent")
        .expect("asked")
        .finding;
    assert!(
        sealed.says().contains("no Send Location"),
        "{}",
        sealed.says()
    );
}
