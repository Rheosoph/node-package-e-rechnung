use super::*;

static MAP_BUYER_MASTER_DATA_SPEC: NodeSpec = NodeSpec {
    name: "map_buyer_master_data",
    friendly_name: "Map Buyer Master Data",
    description: "Maps the buyer party to an external customer or buyer master-data record shape.",
    category: "E-Rechnung/Mapping",
    pins: MASTER_DATA_MAPPING_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    MapBuyerMasterDataNode,
    MAP_BUYER_MASTER_DATA_SPEC,
    run_map_master_data
);
