use super::*;

static RENDER_PAYMENT_SUMMARY_SPEC: NodeSpec = NodeSpec {
    name: "render_payment_summary",
    friendly_name: "Render Payment Summary",
    description: "Extracts payment-relevant fields for review and payment workflows.",
    category: "E-Rechnung/Review",
    pins: PAYMENT_SUMMARY_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    RenderPaymentSummaryNode,
    RENDER_PAYMENT_SUMMARY_SPEC,
    run_payment_summary
);
