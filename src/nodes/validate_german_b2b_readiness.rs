use super::*;

static VALIDATE_GERMAN_B2B_SPEC: NodeSpec = NodeSpec {
    name: "validate_german_b2b_readiness",
    friendly_name: "Validate German B2B Readiness",
    description: "Checks German B2B receiving and outbound readiness fields for an E-Rechnung.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_GERMAN_B2B_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateGermanB2BNode,
    VALIDATE_GERMAN_B2B_SPEC,
    run_validate_german_b2b
);
