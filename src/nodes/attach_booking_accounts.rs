use super::*;

static ATTACH_BOOKING_ACCOUNTS_SPEC: NodeSpec = NodeSpec {
    name: "attach_booking_accounts",
    friendly_name: "Attach Cost Centers / GL Accounts",
    description: "Adds cost center and general ledger account references to invoice lines.",
    category: "E-Rechnung/Mapping",
    pins: ATTACH_BOOKING_ACCOUNTS_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    AttachBookingAccountsNode,
    ATTACH_BOOKING_ACCOUNTS_SPEC,
    run_attach_booking_accounts
);
