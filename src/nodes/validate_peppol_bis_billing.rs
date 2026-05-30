use super::*;

static VALIDATE_PEPPOL_SPEC: NodeSpec = NodeSpec {
    name: "validate_peppol_bis_billing",
    friendly_name: "Validate Peppol BIS Billing",
    description: "Validates normalized invoice data against Peppol BIS Billing readiness checks.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_RULES_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(ValidatePeppolNode, VALIDATE_PEPPOL_SPEC, run_validate_rules);
