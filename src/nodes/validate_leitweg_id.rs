use super::*;

static VALIDATE_LEITWEG_ID_SPEC: NodeSpec = NodeSpec {
    name: "validate_leitweg_id",
    friendly_name: "Validate Leitweg-ID",
    description: "Validates the basic shape of a German public-sector Leitweg-ID.",
    category: "E-Rechnung/Utilities",
    pins: IDENTIFIER_VALIDATION_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateLeitwegIdNode,
    VALIDATE_LEITWEG_ID_SPEC,
    run_validate_identifier
);
