use super::*;

static VALIDATE_EN16931_SPEC: NodeSpec = NodeSpec {
    name: "validate_en16931",
    friendly_name: "Validate EN16931",
    description:
        "Validates normalized invoice data against EN16931-level required business fields.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_RULES_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidateEn16931Node,
    VALIDATE_EN16931_SPEC,
    run_validate_rules
);
