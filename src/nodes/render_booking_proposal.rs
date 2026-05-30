use super::*;

static RENDER_BOOKING_PROPOSAL_SPEC: NodeSpec = NodeSpec {
    name: "render_booking_proposal",
    friendly_name: "Render Booking Proposal",
    description: "Creates a booking proposal from normalized invoice data.",
    category: "E-Rechnung/Review",
    pins: BOOKING_PROPOSAL_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    RenderBookingProposalNode,
    RENDER_BOOKING_PROPOSAL_SPEC,
    run_booking_proposal
);
