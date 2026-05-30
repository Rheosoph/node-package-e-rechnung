use super::*;

static VALIDATE_IBAN_BIC_SPEC: NodeSpec = NodeSpec {
    name: "validate_iban_bic",
    friendly_name: "Validate IBAN/BIC",
    description:
        "Validates and normalizes bank account identifiers used in invoice payment information.",
    category: "E-Rechnung/Utilities",
    pins: IDENTIFIER_VALIDATION_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateIbanBicNode,
    VALIDATE_IBAN_BIC_SPEC,
    run_validate_identifier
);
