use super::*;

static MATCH_DELIVERY_NOTE_SPEC: NodeSpec = NodeSpec {
    name: "match_delivery_note",
    friendly_name: "Match Delivery Note",
    description: "Matches invoice data against a delivery-note reference file or reference id.",
    category: "E-Rechnung/Mapping",
    pins: MATCH_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    MatchDeliveryNoteNode,
    MATCH_DELIVERY_NOTE_SPEC,
    run_basic_match
);
