use super::*;

static LOOKUP_UNIT_CODE_SPEC: NodeSpec = NodeSpec {
    name: "lookup_unit_code",
    friendly_name: "Lookup Unit Code",
    description: "Looks up common unit codes used in invoice quantities.",
    category: "E-Rechnung/Utilities",
    pins: LOOKUP_CODE_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(LookupUnitCodeNode, LOOKUP_UNIT_CODE_SPEC, run_lookup_code);
