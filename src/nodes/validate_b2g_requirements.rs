use super::*;

static VALIDATE_B2G_SPEC: NodeSpec = NodeSpec {
    name: "validate_b2g_requirements",
    friendly_name: "Validate B2G Requirements",
    description: "Checks public-sector routing fields such as buyer reference and Leitweg-ID.",
    category: "E-Rechnung/Validate",
    pins: VALIDATE_B2G_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(ValidateB2GNode, VALIDATE_B2G_SPEC, run_validate_b2g);
