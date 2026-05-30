use super::*;

static NORMALIZE_TAX_CATEGORY_SPEC: NodeSpec = NodeSpec {
    name: "normalize_tax_category",
    friendly_name: "Normalize Tax Category",
    description: "Normalizes common tax category labels to EN16931 tax category codes.",
    category: "E-Rechnung/Utilities",
    pins: NORMALIZE_TAX_CATEGORY_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    NormalizeTaxCategoryNode,
    NORMALIZE_TAX_CATEGORY_SPEC,
    run_normalize_tax_category
);
