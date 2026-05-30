use super::*;

static VALIDATE_VAT_ID_SPEC: NodeSpec = NodeSpec {
    name: "validate_vat_id",
    friendly_name: "Validate VAT ID",
    description: "Validates and normalizes VAT identifiers without remote lookup.",
    category: "E-Rechnung/Utilities",
    pins: IDENTIFIER_VALIDATION_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateVatIdNode,
    VALIDATE_VAT_ID_SPEC,
    run_validate_identifier
);
