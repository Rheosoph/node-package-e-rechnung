use super::*;

static VALIDATE_XRECHNUNG_SPEC: NodeSpec = NodeSpec {
    name: "validate_xrechnung",
    friendly_name: "Validate XRechnung",
    description:
        "Validates normalized invoice data against XRechnung-oriented business requirements.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_RULES_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateXrechnungNode,
    VALIDATE_XRECHNUNG_SPEC,
    run_validate_rules
);
