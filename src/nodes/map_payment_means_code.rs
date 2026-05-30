use super::*;

static MAP_PAYMENT_MEANS_SPEC: NodeSpec = NodeSpec {
    name: "map_payment_means_code",
    friendly_name: "Map Payment Means Code",
    description: "Maps common payment method labels to UNCL 4461 payment means codes.",
    category: "E-Rechnung/Utilities",
    pins: PAYMENT_MEANS_MAPPING_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    MapPaymentMeansCodeNode,
    MAP_PAYMENT_MEANS_SPEC,
    run_map_payment_means
);
