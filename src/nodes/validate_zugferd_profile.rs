use super::*;

static VALIDATE_ZUGFERD_SPEC: NodeSpec = NodeSpec {
    name: "validate_zugferd_profile",
    friendly_name: "Validate ZUGFeRD Profile",
    description: "Validates normalized invoice data against ZUGFeRD/Factur-X profile requirements.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_RULES_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateZugferdNode,
    VALIDATE_ZUGFERD_SPEC,
    run_validate_rules
);
