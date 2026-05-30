use super::*;

static MATCH_PURCHASE_ORDER_SPEC: NodeSpec = NodeSpec {
    name: "match_purchase_order",
    friendly_name: "Match Purchase Order",
    description: "Matches invoice data against a purchase-order reference file or reference id.",
    category: "E-Rechnung/Mapping",
    pins: MATCH_PINS,
    permissions: PERM_STORAGE_READ,
    score_profile: ScoreProfile::StorageRead,
    long_running: false,
};

catalog_node!(
    MatchPurchaseOrderNode,
    MATCH_PURCHASE_ORDER_SPEC,
    run_basic_match
);
