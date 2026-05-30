use super::*;

static MAP_SUPPLIER_MASTER_DATA_SPEC: NodeSpec = NodeSpec {
    name: "map_supplier_master_data",
    friendly_name: "Map Supplier Master Data",
    description: "Maps the seller party to an external supplier master-data record shape.",
    category: "E-Rechnung/Mapping",
    pins: MASTER_DATA_MAPPING_PINS,
    permissions: PERM_NONE,
    score_profile: ScoreProfile::Pure,
    long_running: false,
};

catalog_node!(
    MapSupplierMasterDataNode,
    MAP_SUPPLIER_MASTER_DATA_SPEC,
    run_map_master_data
);
