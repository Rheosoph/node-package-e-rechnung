use super::*;

static LOOKUP_COUNTRY_CODE_SPEC: NodeSpec = NodeSpec {
    name: "lookup_country_code",
    friendly_name: "Lookup Country Code",
    description: "Looks up common ISO 3166-1 alpha-2 country codes used by parties.",
    category: "E-Rechnung/Utilities",
    pins: LOOKUP_CODE_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    LookupCountryCodeNode,
    LOOKUP_COUNTRY_CODE_SPEC,
    run_lookup_code
);
