use super::*;

static VALIDATE_PEPPOL_ID_SPEC: NodeSpec = NodeSpec {
    name: "validate_peppol_participant_id",
    friendly_name: "Validate Peppol Participant ID",
    description: "Validates the basic shape of a Peppol participant identifier.",
    category: "E-Rechnung/Utilities",
    pins: IDENTIFIER_VALIDATION_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    ValidatePeppolIdNode,
    VALIDATE_PEPPOL_ID_SPEC,
    run_validate_identifier
);
