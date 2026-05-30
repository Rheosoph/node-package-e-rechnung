use flow_like_e_rechnung_nodes as _;
use flow_like_wasm_sdk::*;

/// Auto-discovers all `#[register_node]` nodes via `inventory`.
/// Nodes whose `get_node()` panics (e.g. RigPromptNode calling a WASM host
/// function) are silently skipped.
fn all_template_nodes() -> Vec<NodeDefinition> {
    inventory::iter::<WasmNodeEntry>
        .into_iter()
        .filter_map(|entry| std::panic::catch_unwind(entry.get_node).ok())
        .collect()
}

#[test]
fn lint_catalog_contains_expected_e_rechnung_nodes() {
    let nodes = all_template_nodes();
    let names: std::collections::HashSet<&str> =
        nodes.iter().map(|node| node.name.as_str()).collect();

    assert!(nodes.len() >= 60, "expected the full E-Rechnung catalog");
    assert!(names.contains("auto_extract_invoice"));
    assert!(names.contains("read_e_rechnung_file"));
    assert!(names.contains("write_xrechnung_ubl"));
    assert!(names.contains("write_zugferd_facturx"));
    assert!(names.contains("validate_xrechnung"));
    assert!(names.contains("archive_original_invoice"));
}

#[test]
fn lint_no_duplicate_input_output_pin_names() {
    for node in all_template_nodes() {
        let input_names: std::collections::HashSet<&str> = node
            .pins
            .iter()
            .filter(|p| p.pin_type == PinType::Input)
            .map(|p| p.name.as_str())
            .collect();

        for pin in node.pins.iter().filter(|p| p.pin_type == PinType::Output) {
            assert!(
                !input_names.contains(pin.name.as_str()),
                "[{}] Input and output pin share the name \"{}\"",
                node.name,
                pin.name
            );
        }
    }
}

#[test]
fn lint_impure_nodes_have_both_exec_sides() {
    for node in all_template_nodes() {
        let has_input_exec = node
            .pins
            .iter()
            .any(|p| p.pin_type == PinType::Input && p.data_type == VariableType::Execution);
        let has_output_exec = node
            .pins
            .iter()
            .any(|p| p.pin_type == PinType::Output && p.data_type == VariableType::Execution);

        if has_input_exec || has_output_exec {
            assert!(
                has_input_exec && has_output_exec,
                "[{}] Impure node must have both input and output exec pins",
                node.name
            );
        }
    }
}

#[test]
fn lint_struct_pins_have_schema() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            if pin.data_type == VariableType::Struct {
                assert!(
                    pin.schema.as_ref().map_or(false, |s| !s.trim().is_empty()),
                    "[{}] Struct pin \"{}\" ({:?}) has no schema",
                    node.name,
                    pin.name,
                    pin.pin_type
                );
            }
        }
    }
}

#[test]
fn lint_no_root_array_schemas() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            if let Some(schema_str) = &pin.schema {
                let schema: serde_json::Value =
                    serde_json::from_str(schema_str).expect("schema must be valid JSON");
                assert_ne!(
                    schema.get("type").and_then(|t| t.as_str()),
                    Some("array"),
                    "[{}] Pin \"{}\" has a root-level array schema — use ValueType::Array",
                    node.name,
                    pin.name
                );
            }
        }
    }
}

#[test]
fn lint_every_node_has_description_and_category() {
    for node in all_template_nodes() {
        assert!(
            !node.description.trim().is_empty(),
            "[{}] Missing description",
            node.name
        );
        assert!(
            !node.category.trim().is_empty(),
            "[{}] Missing category",
            node.name
        );
    }
}

#[test]
fn lint_no_generic_pins() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            assert_ne!(
                pin.data_type,
                VariableType::Generic,
                "[{}] Pin \"{}\" uses Generic type — use a specific type",
                node.name,
                pin.name
            );
        }
    }
}

#[test]
fn lint_no_pathbuf_pins() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            assert_ne!(
                pin.data_type,
                VariableType::PathBuf,
                "[{}] Pin \"{}\" uses PathBuf type — use FlowPath (Struct) instead",
                node.name,
                pin.name
            );
        }
    }
}

#[test]
fn lint_no_byte_pins() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            assert_ne!(
                pin.data_type,
                VariableType::Byte,
                "[{}] Pin \"{}\" uses Byte type — file and PDF data must be FlowPath handles",
                node.name,
                pin.name
            );
        }
    }
}

#[test]
fn lint_file_and_pdf_pins_are_flow_path_structs() {
    for node in all_template_nodes() {
        for pin in &node.pins {
            let name = pin.name.to_ascii_lowercase();
            let is_file_like = name.contains("file")
                || name.contains("pdf")
                || name.contains("directory")
                || name == "files";
            if !is_file_like {
                continue;
            }

            assert_eq!(
                pin.data_type,
                VariableType::Struct,
                "[{}] File/PDF pin \"{}\" must be a FlowPath Struct",
                node.name,
                pin.name
            );

            let schema_str = pin.schema.as_ref().unwrap_or_else(|| {
                panic!(
                    "[{}] File/PDF pin \"{}\" has no schema",
                    node.name, pin.name
                )
            });
            let schema: serde_json::Value =
                serde_json::from_str(schema_str).expect("schema must be valid JSON");
            let props = schema.get("properties").unwrap_or_else(|| {
                panic!(
                    "[{}] File/PDF pin \"{}\" schema has no properties",
                    node.name, pin.name
                )
            });
            assert!(
                props.get("path").is_some() && props.get("store_ref").is_some(),
                "[{}] File/PDF pin \"{}\" must use FlowPath schema",
                node.name,
                pin.name
            );
        }
    }
}
