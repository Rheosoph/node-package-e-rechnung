use super::*;

static LOOKUP_CURRENCY_CODE_SPEC: NodeSpec = NodeSpec {
    name: "lookup_currency_code",
    friendly_name: "Lookup Currency Code",
    description: "Looks up common ISO 4217 currency codes used by invoices.",
    category: "E-Rechnung/Utilities",
    pins: LOOKUP_CODE_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    LookupCurrencyCodeNode,
    LOOKUP_CURRENCY_CODE_SPEC,
    run_lookup_code
);
