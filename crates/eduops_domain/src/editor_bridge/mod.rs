//! Fixture-local editor adapter bridge for the M3 baseline.
//!
//! Implements the canonical-node-export direction for `TC-M3-EDITOR-BRIDGE-001`
//! per [Editor Adapter Bridge TC-001 Fixture Source Contract Specification]
//! v0.1.0: parses the closed-key toolkit-neutral fixture editor-state JSON and
//! produces a canonical `BlockDocument` whose `EditorBlock` entries carry stable
//! `block_id` values, deterministic order, and payload data mapped from the
//! fixture-level node shapes.
//!
//! The bridge is dependency-free: it owns a small JSON value parser to avoid
//! adopting an external crate. No editor toolkit runtime, no Tauri runtime, no
//! IME capture, no desktop launch, and no network or credential authority is
//! introduced by this module per bridge specification §2.2.

use std::collections::BTreeSet;

use crate::{
    BLOCK_SCHEMA_VERSION, BlockDocument, BlockDocumentError, BlockDocumentMetadata, BlockPayload,
    ChecklistItem, EditOperation, EditOperationKind, EditorBlock, OwnerScope, PrivacyClass,
    TableAlignment, ValidationState,
};

const EXPECTED_EDITOR_KIND: &str = "fixture-toolkit-neutral";
const EXPECTED_SCHEMA_VERSION: &str = "0.1.0";

/// Parses the closed-key TC-001 fixture editor-state JSON and projects it into
/// a canonical `BlockDocument` per spec §6.
pub fn project_fixture_json(json: &str) -> Result<BlockDocument, BlockDocumentError> {
    let value = parse_json(json)?;
    let envelope = expect_object(value, "M3_EDITOR_BRIDGE_ENVELOPE_NOT_OBJECT")?;

    let allowed_keys: &[&str] = &["document_id", "editor_kind", "nodes", "schema_version"];
    enforce_closed_keys(
        &envelope,
        allowed_keys,
        "M3_EDITOR_BRIDGE_ENVELOPE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_ENVELOPE_MISSING_KEY",
    )?;

    let document_id = take_string(
        &envelope,
        "document_id",
        "M3_EDITOR_BRIDGE_ENVELOPE_DOCUMENT_ID_NOT_STRING",
    )?;
    if document_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_ENVELOPE_DOCUMENT_ID_EMPTY",
        ));
    }

    let editor_kind = take_string(
        &envelope,
        "editor_kind",
        "M3_EDITOR_BRIDGE_ENVELOPE_EDITOR_KIND_NOT_STRING",
    )?;
    if editor_kind != EXPECTED_EDITOR_KIND {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_ENVELOPE_EDITOR_KIND_UNSUPPORTED",
        ));
    }

    let schema_version = take_string(
        &envelope,
        "schema_version",
        "M3_EDITOR_BRIDGE_ENVELOPE_SCHEMA_VERSION_NOT_STRING",
    )?;
    if schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_ENVELOPE_SCHEMA_VERSION_UNSUPPORTED",
        ));
    }

    let nodes_value = envelope
        .into_iter()
        .find(|(k, _)| k == "nodes")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_ENVELOPE_MISSING_KEY"))?;
    let nodes_array = expect_array(nodes_value, "M3_EDITOR_BRIDGE_ENVELOPE_NODES_NOT_ARRAY")?;

    let mut blocks: Vec<EditorBlock> = Vec::with_capacity(nodes_array.len());
    let mut keyed_blocks: Vec<(String, EditorBlock)> = Vec::with_capacity(nodes_array.len());
    let mut seen_block_ids: BTreeSet<String> = BTreeSet::new();
    let mut seen_order_keys: BTreeSet<String> = BTreeSet::new();

    for node_value in nodes_array {
        let node_object = expect_object(node_value, "M3_EDITOR_BRIDGE_NODE_NOT_OBJECT")?;
        let kind = node_object
            .iter()
            .find(|(k, _)| k == "kind")
            .and_then(|(_, v)| match v {
                JsonValue::String(s) => Some(s.clone()),
                _ => None,
            })
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_NODE_KIND_MISSING"))?;

        let block = match kind.as_str() {
            "heading" => project_heading_node(node_object)?,
            "paragraph" => project_paragraph_node(node_object)?,
            "checklist" => project_checklist_node(node_object)?,
            "code" => project_code_node(node_object)?,
            "table" => project_table_node(node_object)?,
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_NODE_KIND_UNSUPPORTED",
                ));
            }
        };

        if !seen_block_ids.insert(block.block_id.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_BLOCK_ID_DUPLICATE",
            ));
        }
        if !seen_order_keys.insert(block.order_key.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_ORDER_KEY_DUPLICATE",
            ));
        }
        keyed_blocks.push((block.order_key.clone(), block));
    }
    keyed_blocks.sort_by(|left, right| left.0.cmp(&right.0));
    blocks.extend(keyed_blocks.into_iter().map(|(_, block)| block));

    Ok(BlockDocument {
        schema_version: BLOCK_SCHEMA_VERSION.to_string(),
        document_id,
        assignment_instance_id: None,
        owner_scope: OwnerScope::Workspace,
        blocks,
        metadata: BlockDocumentMetadata {
            created_by: "fixture-toolkit-neutral-bridge".to_string(),
            updated_at: "1970-01-01T00:00:00Z".to_string(),
            source_commit_sha: None,
            validation_profile: "m3-editor-bridge-fixture-baseline".to_string(),
        },
    })
}

/// Exports a canonical `BlockDocument` into the closed-key toolkit-neutral
/// fixture editor-state JSON shape for `TC-M3-EDITOR-BRIDGE-002`.
pub fn export_block_document_to_fixture_json(
    document: &BlockDocument,
) -> Result<String, BlockDocumentError> {
    let mut keyed_blocks: Vec<(&str, &EditorBlock)> = document
        .blocks
        .iter()
        .map(|block| (block.order_key.as_str(), block))
        .collect();
    keyed_blocks.sort_by(|left, right| left.0.cmp(right.0));

    let mut out = String::new();
    out.push_str("{\n");
    out.push_str("  \"document_id\": ");
    push_json_string(&mut out, &document.document_id);
    out.push_str(",\n");
    out.push_str("  \"editor_kind\": \"fixture-toolkit-neutral\",\n");
    out.push_str("  \"nodes\": [\n");
    for (index, (_, block)) in keyed_blocks.iter().enumerate() {
        push_exported_block(&mut out, block)?;
        if index + 1 != keyed_blocks.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ],\n");
    out.push_str("  \"schema_version\": \"0.1.0\"\n");
    out.push_str("}\n");
    Ok(out)
}

fn push_exported_block(out: &mut String, block: &EditorBlock) -> Result<(), BlockDocumentError> {
    match &block.payload {
        BlockPayload::Heading { text } => {
            let level = heading_level(&block.role)?;
            out.push_str("    {\n");
            push_named_string(out, 6, "block_id", &block.block_id, true);
            push_named_literal(out, 6, "kind", "\"heading\"", true);
            push_named_literal(out, 6, "level", &level.to_string(), true);
            push_named_string(out, 6, "order_key", &block.order_key, true);
            push_named_string(out, 6, "text", text, false);
            out.push_str("\n    }");
        }
        BlockPayload::Paragraph { text } => {
            out.push_str("    {\n");
            push_named_string(out, 6, "block_id", &block.block_id, true);
            push_named_literal(out, 6, "kind", "\"paragraph\"", true);
            push_named_string(out, 6, "order_key", &block.order_key, true);
            push_named_string(out, 6, "text", text, false);
            out.push_str("\n    }");
        }
        BlockPayload::Checklist { items } => {
            out.push_str("    {\n");
            push_named_string(out, 6, "block_id", &block.block_id, true);
            out.push_str("      \"items\": [\n");
            for (index, item) in items.iter().enumerate() {
                out.push_str("        {\n");
                push_named_literal(out, 10, "checked", bool_literal(item.checked), true);
                // TC-002 v0.1 exports canonical fields only; checklist indentation
                // is not persisted by `ChecklistItem`, so the fixture shape is
                // deterministically normalized to top-level items.
                push_named_literal(out, 10, "indent", "0", true);
                push_named_string(out, 10, "order_key", &zero_padded_order_key(index), true);
                push_named_string(out, 10, "text", &item.text, false);
                out.push_str("\n        }");
                if index + 1 != items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("      ],\n");
            push_named_literal(out, 6, "kind", "\"checklist\"", true);
            push_named_string(out, 6, "order_key", &block.order_key, false);
            out.push_str("\n    }");
        }
        BlockPayload::Code { language, source } => {
            if source.contains('\r') {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_EXPORT_CODE_SOURCE_CONTAINS_CR",
                ));
            }
            out.push_str("    {\n");
            push_named_string(out, 6, "block_id", &block.block_id, true);
            push_named_literal(out, 6, "kind", "\"code\"", true);
            push_named_string(
                out,
                6,
                "language",
                language.as_deref().unwrap_or("text"),
                true,
            );
            out.push_str("      \"lines\": [\n");
            let lines: Vec<&str> = source.split('\n').collect();
            for (index, line) in lines.iter().enumerate() {
                out.push_str("        ");
                push_json_string(out, line);
                if index + 1 != lines.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("      ],\n");
            push_named_string(out, 6, "order_key", &block.order_key, false);
            out.push_str("\n    }");
        }
        BlockPayload::Table { headers, rows, .. } => {
            out.push_str("    {\n");
            push_named_string(out, 6, "block_id", &block.block_id, true);
            out.push_str("      \"body_rows\": [\n");
            for (row_index, row) in rows.iter().enumerate() {
                if row.len() != headers.len() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_EXPORT_TABLE_ROW_WIDTH_MISMATCH",
                    ));
                }
                out.push_str("        {\n");
                out.push_str("          \"cells\": [\n");
                for (cell_index, cell) in row.iter().enumerate() {
                    out.push_str("            ");
                    push_json_string(out, cell);
                    if cell_index + 1 != row.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str("          ],\n");
                push_named_string(
                    out,
                    10,
                    "order_key",
                    &zero_padded_order_key(row_index),
                    false,
                );
                out.push_str("\n        }");
                if row_index + 1 != rows.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("      ],\n");
            out.push_str("      \"header_row\": [\n");
            for (index, header) in headers.iter().enumerate() {
                out.push_str("        ");
                push_json_string(out, header);
                if index + 1 != headers.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            out.push_str("      ],\n");
            push_named_literal(out, 6, "kind", "\"table\"", true);
            push_named_string(out, 6, "order_key", &block.order_key, false);
            out.push_str("\n    }");
        }
    }
    Ok(())
}

fn heading_level(role: &str) -> Result<u8, BlockDocumentError> {
    let raw = role
        .strip_prefix("heading-")
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_EXPORT_HEADING_ROLE_INVALID"))?;
    let level = raw
        .parse::<u8>()
        .map_err(|_| BlockDocumentError::new("M3_EDITOR_BRIDGE_EXPORT_HEADING_ROLE_INVALID"))?;
    if !(1..=6).contains(&level) {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_EXPORT_HEADING_ROLE_OUT_OF_RANGE",
        ));
    }
    Ok(level)
}

fn zero_padded_order_key(index: usize) -> String {
    format!("{:04}", index + 1)
}

fn bool_literal(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn push_named_string(out: &mut String, indent: usize, key: &str, value: &str, comma: bool) {
    out.push_str(&" ".repeat(indent));
    push_json_string(out, key);
    out.push_str(": ");
    push_json_string(out, value);
    if comma {
        out.push(',');
    }
    out.push('\n');
}

fn push_named_literal(out: &mut String, indent: usize, key: &str, value: &str, comma: bool) {
    out.push_str(&" ".repeat(indent));
    push_json_string(out, key);
    out.push_str(": ");
    out.push_str(value);
    if comma {
        out.push(',');
    }
    out.push('\n');
}

fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            c if c <= '\u{1F}' => {
                out.push_str("\\u");
                out.push_str(&format!("{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn project_heading_node(node: Vec<(String, JsonValue)>) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &node,
        &["block_id", "kind", "level", "order_key", "text"],
        "M3_EDITOR_BRIDGE_HEADING_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_HEADING_MISSING_KEY",
    )?;
    let block_id = take_string(
        &node,
        "block_id",
        "M3_EDITOR_BRIDGE_HEADING_BLOCK_ID_NOT_STRING",
    )?;
    let order_key = take_string(
        &node,
        "order_key",
        "M3_EDITOR_BRIDGE_HEADING_ORDER_KEY_NOT_STRING",
    )?;
    let text = take_string(&node, "text", "M3_EDITOR_BRIDGE_HEADING_TEXT_NOT_STRING")?;
    let level = take_u64(&node, "level", "M3_EDITOR_BRIDGE_HEADING_LEVEL_NOT_INT")?;
    if !(1..=6).contains(&level) {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_HEADING_LEVEL_OUT_OF_RANGE",
        ));
    }
    Ok(EditorBlock {
        block_id,
        parent_block_id: None,
        order_key,
        role: format!("heading-{}", level),
        payload: BlockPayload::Heading { text },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    })
}

fn project_paragraph_node(
    node: Vec<(String, JsonValue)>,
) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &node,
        &["block_id", "kind", "order_key", "text"],
        "M3_EDITOR_BRIDGE_PARAGRAPH_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_PARAGRAPH_MISSING_KEY",
    )?;
    let block_id = take_string(
        &node,
        "block_id",
        "M3_EDITOR_BRIDGE_PARAGRAPH_BLOCK_ID_NOT_STRING",
    )?;
    let order_key = take_string(
        &node,
        "order_key",
        "M3_EDITOR_BRIDGE_PARAGRAPH_ORDER_KEY_NOT_STRING",
    )?;
    let text = take_string(&node, "text", "M3_EDITOR_BRIDGE_PARAGRAPH_TEXT_NOT_STRING")?;
    Ok(EditorBlock {
        block_id,
        parent_block_id: None,
        order_key,
        role: "paragraph".to_string(),
        payload: BlockPayload::Paragraph { text },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    })
}

fn project_checklist_node(
    node: Vec<(String, JsonValue)>,
) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &node,
        &["block_id", "items", "kind", "order_key"],
        "M3_EDITOR_BRIDGE_CHECKLIST_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_CHECKLIST_MISSING_KEY",
    )?;
    let block_id = take_string(
        &node,
        "block_id",
        "M3_EDITOR_BRIDGE_CHECKLIST_BLOCK_ID_NOT_STRING",
    )?;
    let order_key = take_string(
        &node,
        "order_key",
        "M3_EDITOR_BRIDGE_CHECKLIST_ORDER_KEY_NOT_STRING",
    )?;
    let items_value = node
        .into_iter()
        .find(|(k, _)| k == "items")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_CHECKLIST_MISSING_KEY"))?;
    let items_array = expect_array(items_value, "M3_EDITOR_BRIDGE_CHECKLIST_ITEMS_NOT_ARRAY")?;
    let mut items: Vec<ChecklistItem> = Vec::with_capacity(items_array.len());
    let mut keyed_items: Vec<(String, ChecklistItem)> = Vec::with_capacity(items_array.len());
    let mut seen_item_order_keys: BTreeSet<String> = BTreeSet::new();
    for item_value in items_array {
        let item_object = expect_object(item_value, "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_NOT_OBJECT")?;
        enforce_closed_keys(
            &item_object,
            &["checked", "indent", "order_key", "text"],
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_MISSING_KEY",
        )?;
        let checked = take_bool(
            &item_object,
            "checked",
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_CHECKED_NOT_BOOL",
        )?;
        let indent = take_u64(
            &item_object,
            "indent",
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_INDENT_NOT_INT",
        )?;
        if indent > u8::MAX as u64 {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_INDENT_OUT_OF_RANGE",
            ));
        }
        let item_order_key = take_string(
            &item_object,
            "order_key",
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_ORDER_KEY_NOT_STRING",
        )?;
        let text = take_string(
            &item_object,
            "text",
            "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_TEXT_NOT_STRING",
        )?;
        if !seen_item_order_keys.insert(item_order_key.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_CHECKLIST_ITEM_ORDER_KEY_DUPLICATE",
            ));
        }
        keyed_items.push((item_order_key, ChecklistItem { text, checked }));
    }
    keyed_items.sort_by(|left, right| left.0.cmp(&right.0));
    items.extend(keyed_items.into_iter().map(|(_, item)| item));
    Ok(EditorBlock {
        block_id,
        parent_block_id: None,
        order_key,
        role: "checklist".to_string(),
        payload: BlockPayload::Checklist { items },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    })
}

fn project_code_node(node: Vec<(String, JsonValue)>) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &node,
        &["block_id", "kind", "language", "lines", "order_key"],
        "M3_EDITOR_BRIDGE_CODE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_CODE_MISSING_KEY",
    )?;
    let block_id = take_string(
        &node,
        "block_id",
        "M3_EDITOR_BRIDGE_CODE_BLOCK_ID_NOT_STRING",
    )?;
    let order_key = take_string(
        &node,
        "order_key",
        "M3_EDITOR_BRIDGE_CODE_ORDER_KEY_NOT_STRING",
    )?;
    let language = take_string(
        &node,
        "language",
        "M3_EDITOR_BRIDGE_CODE_LANGUAGE_NOT_STRING",
    )?;
    let lines_value = node
        .into_iter()
        .find(|(k, _)| k == "lines")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_CODE_MISSING_KEY"))?;
    let lines_array = expect_array(lines_value, "M3_EDITOR_BRIDGE_CODE_LINES_NOT_ARRAY")?;
    let mut lines: Vec<String> = Vec::with_capacity(lines_array.len());
    for line_value in lines_array {
        let line = match line_value {
            JsonValue::String(s) => s,
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_CODE_LINE_NOT_STRING",
                ));
            }
        };
        if line.contains('\n') || line.contains('\r') {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_CODE_LINE_CONTAINS_NEWLINE",
            ));
        }
        lines.push(line);
    }
    Ok(EditorBlock {
        block_id,
        parent_block_id: None,
        order_key,
        role: "code".to_string(),
        payload: BlockPayload::Code {
            language: if language.is_empty() {
                None
            } else {
                Some(language)
            },
            source: lines.join("\n"),
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    })
}

fn project_table_node(node: Vec<(String, JsonValue)>) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &node,
        &["block_id", "body_rows", "header_row", "kind", "order_key"],
        "M3_EDITOR_BRIDGE_TABLE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TABLE_MISSING_KEY",
    )?;
    let block_id = take_string(
        &node,
        "block_id",
        "M3_EDITOR_BRIDGE_TABLE_BLOCK_ID_NOT_STRING",
    )?;
    let order_key = take_string(
        &node,
        "order_key",
        "M3_EDITOR_BRIDGE_TABLE_ORDER_KEY_NOT_STRING",
    )?;
    let header_value = node
        .iter()
        .find(|(k, _)| k == "header_row")
        .map(|(_, v)| v.clone())
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TABLE_MISSING_KEY"))?;
    let header_array = expect_array(header_value, "M3_EDITOR_BRIDGE_TABLE_HEADER_NOT_ARRAY")?;
    let mut headers: Vec<String> = Vec::with_capacity(header_array.len());
    for h in header_array {
        match h {
            JsonValue::String(s) => headers.push(s),
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TABLE_HEADER_CELL_NOT_STRING",
                ));
            }
        }
    }
    if headers.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TABLE_HEADER_EMPTY",
        ));
    }
    let alignments: Vec<TableAlignment> = vec![TableAlignment::Left; headers.len()];

    let body_value = node
        .into_iter()
        .find(|(k, _)| k == "body_rows")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TABLE_MISSING_KEY"))?;
    let body_array = expect_array(body_value, "M3_EDITOR_BRIDGE_TABLE_BODY_NOT_ARRAY")?;
    let mut rows: Vec<Vec<String>> = Vec::with_capacity(body_array.len());
    let mut keyed_rows: Vec<(String, Vec<String>)> = Vec::with_capacity(body_array.len());
    let mut seen_row_order_keys: BTreeSet<String> = BTreeSet::new();
    for row_value in body_array {
        let row_object = expect_object(row_value, "M3_EDITOR_BRIDGE_TABLE_ROW_NOT_OBJECT")?;
        enforce_closed_keys(
            &row_object,
            &["cells", "order_key"],
            "M3_EDITOR_BRIDGE_TABLE_ROW_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_TABLE_ROW_MISSING_KEY",
        )?;
        let row_order_key = take_string(
            &row_object,
            "order_key",
            "M3_EDITOR_BRIDGE_TABLE_ROW_ORDER_KEY_NOT_STRING",
        )?;
        let cells_value = row_object
            .into_iter()
            .find(|(k, _)| k == "cells")
            .map(|(_, v)| v)
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TABLE_ROW_MISSING_KEY"))?;
        let cells_array = expect_array(cells_value, "M3_EDITOR_BRIDGE_TABLE_ROW_CELLS_NOT_ARRAY")?;
        if cells_array.len() != headers.len() {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TABLE_ROW_WIDTH_MISMATCH",
            ));
        }
        let mut row_cells: Vec<String> = Vec::with_capacity(cells_array.len());
        for c in cells_array {
            match c {
                JsonValue::String(s) => row_cells.push(s),
                _ => {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TABLE_ROW_CELL_NOT_STRING",
                    ));
                }
            }
        }
        if !seen_row_order_keys.insert(row_order_key.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TABLE_ROW_ORDER_KEY_DUPLICATE",
            ));
        }
        keyed_rows.push((row_order_key, row_cells));
    }
    keyed_rows.sort_by(|left, right| left.0.cmp(&right.0));
    rows.extend(keyed_rows.into_iter().map(|(_, row)| row));

    Ok(EditorBlock {
        block_id,
        parent_block_id: None,
        order_key,
        role: "table".to_string(),
        payload: BlockPayload::Table {
            headers,
            alignments,
            rows,
        },
        privacy_class: PrivacyClass::Course,
        validation_state: ValidationState::Unchecked,
    })
}

/// Derives canonical `EditOperation` candidates from a toolkit-neutral fixture
/// editor-transaction JSON per [Editor Adapter Bridge TC-003 Fixture Source
/// Contract Specification] v0.1.0.
///
/// The derivation is a pure function of the input JSON: no clock read, no
/// random generation, no environment lookup, no filesystem read, no network
/// call, no IPC. The constrained derivation subset admits `insert` / `update`
/// / `delete` only; `move` / `attach_asset` / `validate_block` / `bind_export`
/// are explicitly deferred per spec §5.2 and fail closed with a
/// `M3_EDITOR_BRIDGE_TC003_TRANSACTION_KIND_DEFERRED` rejection.
pub fn derive_journal_operations_from_fixture_json(
    json: &str,
) -> Result<Vec<EditOperation>, BlockDocumentError> {
    let value = parse_json(json)?;
    let envelope = expect_object(value, "M3_EDITOR_BRIDGE_TC003_ENVELOPE_NOT_OBJECT")?;

    enforce_closed_keys(
        &envelope,
        &[
            "actor_id",
            "base_revision_id",
            "document_id",
            "editor_kind",
            "path_scope",
            "schema_version",
            "transactions",
        ],
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_MISSING_KEY",
    )?;

    let actor_id = take_string(
        &envelope,
        "actor_id",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_ACTOR_ID_NOT_STRING",
    )?;
    if actor_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_ENVELOPE_ACTOR_ID_EMPTY",
        ));
    }
    let envelope_base_revision_id = take_string(
        &envelope,
        "base_revision_id",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_BASE_REVISION_ID_NOT_STRING",
    )?;
    let document_id = take_string(
        &envelope,
        "document_id",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_DOCUMENT_ID_NOT_STRING",
    )?;
    if document_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_ENVELOPE_DOCUMENT_ID_EMPTY",
        ));
    }
    let editor_kind = take_string(
        &envelope,
        "editor_kind",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_EDITOR_KIND_NOT_STRING",
    )?;
    if editor_kind != EXPECTED_EDITOR_KIND {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_ENVELOPE_EDITOR_KIND_UNSUPPORTED",
        ));
    }
    let path_scope_text = take_string(
        &envelope,
        "path_scope",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_PATH_SCOPE_NOT_STRING",
    )?;
    let path_scope = parse_tc003_path_scope(&path_scope_text)?;
    let schema_version = take_string(
        &envelope,
        "schema_version",
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_SCHEMA_VERSION_NOT_STRING",
    )?;
    if schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_ENVELOPE_SCHEMA_VERSION_UNSUPPORTED",
        ));
    }

    let transactions_value = envelope
        .into_iter()
        .find(|(k, _)| k == "transactions")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_ENVELOPE_MISSING_KEY"))?;
    let transactions_array = expect_array(
        transactions_value,
        "M3_EDITOR_BRIDGE_TC003_ENVELOPE_TRANSACTIONS_NOT_ARRAY",
    )?;

    let mut derived: Vec<EditOperation> = Vec::with_capacity(transactions_array.len());
    let mut seen_op_ids: BTreeSet<String> = BTreeSet::new();
    let mut current_base_revision = envelope_base_revision_id;

    for (index, transaction_value) in transactions_array.into_iter().enumerate() {
        let transaction = expect_object(
            transaction_value,
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_NOT_OBJECT",
        )?;
        enforce_closed_keys(
            &transaction,
            &[
                "kind",
                "op_id",
                "payload",
                "resulting_revision_id",
                "sequence_index",
                "timestamp",
            ],
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_MISSING_KEY",
        )?;

        let kind = take_string(
            &transaction,
            "kind",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_KIND_NOT_STRING",
        )?;
        let op_id = take_string(
            &transaction,
            "op_id",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_OP_ID_NOT_STRING",
        )?;
        if op_id.is_empty() {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC003_TRANSACTION_OP_ID_EMPTY",
            ));
        }
        if !seen_op_ids.insert(op_id.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC003_TRANSACTION_OP_ID_DUPLICATE",
            ));
        }
        let resulting_revision_id = take_string(
            &transaction,
            "resulting_revision_id",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_RESULTING_REVISION_ID_NOT_STRING",
        )?;
        let sequence_index = take_u64(
            &transaction,
            "sequence_index",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_SEQUENCE_INDEX_NOT_INT",
        )?;
        if sequence_index as usize != index {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC003_TRANSACTION_SEQUENCE_INDEX_GAP_OR_OUT_OF_ORDER",
            ));
        }
        let timestamp = take_string(
            &transaction,
            "timestamp",
            "M3_EDITOR_BRIDGE_TC003_TRANSACTION_TIMESTAMP_NOT_STRING",
        )?;

        let operation_kind = match kind.as_str() {
            "insert" => {
                let payload_value = transaction
                    .iter()
                    .find(|(k, _)| k == "payload")
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| {
                        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_TRANSACTION_MISSING_KEY")
                    })?;
                let payload_object = expect_object(
                    payload_value,
                    "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_NOT_OBJECT",
                )?;
                let block = parse_canonical_editor_block(payload_object)?;
                EditOperationKind::InsertBlock { block }
            }
            "update" => {
                let payload_value = transaction
                    .iter()
                    .find(|(k, _)| k == "payload")
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| {
                        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_TRANSACTION_MISSING_KEY")
                    })?;
                let payload_object = expect_object(
                    payload_value,
                    "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_NOT_OBJECT",
                )?;
                enforce_closed_keys(
                    &payload_object,
                    &["block_id", "payload"],
                    "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_UNKNOWN_KEY",
                    "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_MISSING_KEY",
                )?;
                let block_id = take_string(
                    &payload_object,
                    "block_id",
                    "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_BLOCK_ID_NOT_STRING",
                )?;
                if block_id.is_empty() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_BLOCK_ID_EMPTY",
                    ));
                }
                let inner_payload_value = payload_object
                    .into_iter()
                    .find(|(k, _)| k == "payload")
                    .map(|(_, v)| v)
                    .ok_or_else(|| {
                        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_MISSING_KEY")
                    })?;
                let inner_payload_object = expect_object(
                    inner_payload_value,
                    "M3_EDITOR_BRIDGE_TC003_UPDATE_PAYLOAD_INNER_NOT_OBJECT",
                )?;
                let payload = parse_canonical_block_payload(inner_payload_object)?;
                EditOperationKind::UpdateBlock { block_id, payload }
            }
            "delete" => {
                let payload_value = transaction
                    .iter()
                    .find(|(k, _)| k == "payload")
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| {
                        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_TRANSACTION_MISSING_KEY")
                    })?;
                let payload_object = expect_object(
                    payload_value,
                    "M3_EDITOR_BRIDGE_TC003_DELETE_PAYLOAD_NOT_OBJECT",
                )?;
                enforce_closed_keys(
                    &payload_object,
                    &["block_id"],
                    "M3_EDITOR_BRIDGE_TC003_DELETE_PAYLOAD_UNKNOWN_KEY",
                    "M3_EDITOR_BRIDGE_TC003_DELETE_PAYLOAD_MISSING_KEY",
                )?;
                let block_id = take_string(
                    &payload_object,
                    "block_id",
                    "M3_EDITOR_BRIDGE_TC003_DELETE_PAYLOAD_BLOCK_ID_NOT_STRING",
                )?;
                if block_id.is_empty() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC003_DELETE_PAYLOAD_BLOCK_ID_EMPTY",
                    ));
                }
                EditOperationKind::DeleteBlock { block_id }
            }
            "move" | "attach_asset" | "validate_block" | "bind_export" => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC003_TRANSACTION_KIND_DEFERRED",
                ));
            }
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC003_TRANSACTION_KIND_UNSUPPORTED",
                ));
            }
        };

        derived.push(EditOperation {
            op_id,
            document_id: document_id.clone(),
            base_revision_id: current_base_revision.clone(),
            actor_id: actor_id.clone(),
            timestamp,
            path_scope,
            kind: operation_kind,
            resulting_revision_id: resulting_revision_id.clone(),
        });
        current_base_revision = resulting_revision_id;
    }

    Ok(derived)
}

fn parse_tc003_path_scope(text: &str) -> Result<OwnerScope, BlockDocumentError> {
    match text {
        "workspace" => Ok(OwnerScope::Workspace),
        "assignment" => Ok(OwnerScope::Assignment),
        "knowledge" => Ok(OwnerScope::Knowledge),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_ENVELOPE_PATH_SCOPE_UNSUPPORTED",
        )),
    }
}

/// One semantic undo boundary tied to a committed composition update per
/// [Editor Adapter Bridge TC-004 Fixture Source Contract Specification] §5.4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoGroupObservation {
    /// The `event_id` of the `undo_request` event that triggered the grouping.
    pub undo_event_id: String,
    /// The `op_id` of the committed update operation this undo collapses.
    pub target_op_id: String,
}

/// Deterministic fixture-local outcome of a toolkit-neutral Korean IME
/// composition session per
/// [Editor Adapter Bridge TC-004 Fixture Source Contract Specification] §5.
///
/// This is a pure data summary: no canonical materialization, no journal write,
/// no `.eduops.json`/Markdown/manifest output, no OS IME capture, and no editor
/// runtime is involved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KoreanCompositionOutcome {
    /// The target document identifier from the envelope.
    pub document_id: String,
    /// The composing block identifier from `initial_block`.
    pub block_id: String,
    /// `event_id`s of `autosave_tick` events suppressed because they occurred
    /// inside an open composition window per §5.3.
    pub suppressed_autosave_event_ids: Vec<String>,
    /// At most one canonical `EditOperationKind::UpdateBlock` candidate per
    /// text-changing `composition_end` per §5.2.
    pub operation_candidates: Vec<EditOperation>,
    /// `event_id`s of `composition_end` events whose final NFC text matched the
    /// current canonical text and therefore emitted no candidate per §5.2.
    pub no_op_composition_end_event_ids: Vec<String>,
    /// Undo groupings, one per `undo_request` following a committed composition
    /// per §5.4.
    pub undo_groups: Vec<UndoGroupObservation>,
}

/// Derives the fixture-local Korean composition suppression outcome from a
/// toolkit-neutral composition-session JSON fixture per
/// [Editor Adapter Bridge TC-004 Fixture Source Contract Specification] §5.
///
/// Composition-start/update events and in-window autosave ticks emit no
/// candidate; a text-changing composition-end emits exactly one canonical
/// `UpdateBlock` candidate; an undo-request after a committed composition is
/// modeled as one semantic undo boundary. The function is pure and
/// dependency-free; it does not modify the canonical journal contract.
pub fn derive_korean_composition_outcome_from_fixture_json(
    json: &str,
) -> Result<KoreanCompositionOutcome, BlockDocumentError> {
    let value = parse_json(json)?;
    let envelope = expect_object(value, "M3_EDITOR_BRIDGE_TC004_ENVELOPE_NOT_OBJECT")?;

    enforce_closed_keys(
        &envelope,
        &[
            "actor_id",
            "base_revision_id",
            "document_id",
            "editor_kind",
            "events",
            "initial_block",
            "path_scope",
            "schema_version",
        ],
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_MISSING_KEY",
    )?;

    let actor_id = take_string(
        &envelope,
        "actor_id",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_ACTOR_ID_NOT_STRING",
    )?;
    if actor_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_ACTOR_ID_EMPTY",
        ));
    }
    let base_revision_id = take_string(
        &envelope,
        "base_revision_id",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_BASE_REVISION_ID_NOT_STRING",
    )?;
    let document_id = take_string(
        &envelope,
        "document_id",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_DOCUMENT_ID_NOT_STRING",
    )?;
    if document_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_DOCUMENT_ID_EMPTY",
        ));
    }
    let editor_kind = take_string(
        &envelope,
        "editor_kind",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_EDITOR_KIND_NOT_STRING",
    )?;
    if editor_kind != EXPECTED_EDITOR_KIND {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_EDITOR_KIND_UNSUPPORTED",
        ));
    }
    let path_scope_text = take_string(
        &envelope,
        "path_scope",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_PATH_SCOPE_NOT_STRING",
    )?;
    let path_scope = parse_tc004_path_scope(&path_scope_text)?;
    let schema_version = take_string(
        &envelope,
        "schema_version",
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_SCHEMA_VERSION_NOT_STRING",
    )?;
    if schema_version != EXPECTED_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_SCHEMA_VERSION_UNSUPPORTED",
        ));
    }

    let initial_block_value = envelope
        .iter()
        .find(|(k, _)| k == "initial_block")
        .map(|(_, v)| v.clone())
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC004_ENVELOPE_MISSING_KEY"))?;
    let initial_block_object = expect_object(
        initial_block_value,
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_NOT_OBJECT",
    )?;
    let (block_id, initial_text) = parse_tc004_initial_block(initial_block_object)?;

    let events_value = envelope
        .into_iter()
        .find(|(k, _)| k == "events")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC004_ENVELOPE_MISSING_KEY"))?;
    let events_array = expect_array(
        events_value,
        "M3_EDITOR_BRIDGE_TC004_ENVELOPE_EVENTS_NOT_ARRAY",
    )?;

    let mut composing = false;
    let mut current_canonical_text = initial_text;
    let mut current_base_revision = base_revision_id;
    let mut suppressed_autosave_event_ids: Vec<String> = Vec::new();
    let mut operation_candidates: Vec<EditOperation> = Vec::new();
    let mut no_op_composition_end_event_ids: Vec<String> = Vec::new();
    let mut undo_groups: Vec<UndoGroupObservation> = Vec::new();
    let mut last_committed_op_id: Option<String> = None;
    let mut seen_event_ids: BTreeSet<String> = BTreeSet::new();

    for (index, event_value) in events_array.into_iter().enumerate() {
        let event = expect_object(event_value, "M3_EDITOR_BRIDGE_TC004_EVENT_NOT_OBJECT")?;
        enforce_closed_keys(
            &event,
            &[
                "event_id",
                "kind",
                "partial_text",
                "selection_anchor",
                "selection_focus",
                "sequence_index",
                "timestamp",
            ],
            "M3_EDITOR_BRIDGE_TC004_EVENT_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_TC004_EVENT_MISSING_KEY",
        )?;

        let event_id = take_string(
            &event,
            "event_id",
            "M3_EDITOR_BRIDGE_TC004_EVENT_EVENT_ID_NOT_STRING",
        )?;
        if event_id.is_empty() {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC004_EVENT_EVENT_ID_EMPTY",
            ));
        }
        if !seen_event_ids.insert(event_id.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC004_EVENT_EVENT_ID_DUPLICATE",
            ));
        }
        let kind = take_string(
            &event,
            "kind",
            "M3_EDITOR_BRIDGE_TC004_EVENT_KIND_NOT_STRING",
        )?;
        let partial_text = take_optional_string(
            &event,
            "partial_text",
            "M3_EDITOR_BRIDGE_TC004_EVENT_PARTIAL_TEXT_NOT_STRING_OR_NULL",
        )?;
        let selection_anchor = take_u64(
            &event,
            "selection_anchor",
            "M3_EDITOR_BRIDGE_TC004_EVENT_SELECTION_ANCHOR_NOT_INT",
        )?;
        let selection_focus = take_u64(
            &event,
            "selection_focus",
            "M3_EDITOR_BRIDGE_TC004_EVENT_SELECTION_FOCUS_NOT_INT",
        )?;
        if selection_focus < selection_anchor {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC004_EVENT_SELECTION_RANGE_INVALID",
            ));
        }
        let sequence_index = take_u64(
            &event,
            "sequence_index",
            "M3_EDITOR_BRIDGE_TC004_EVENT_SEQUENCE_INDEX_NOT_INT",
        )?;
        if sequence_index as usize != index {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC004_EVENT_SEQUENCE_INDEX_GAP_OR_OUT_OF_ORDER",
            ));
        }
        let timestamp = take_string(
            &event,
            "timestamp",
            "M3_EDITOR_BRIDGE_TC004_EVENT_TIMESTAMP_NOT_STRING",
        )?;

        match kind.as_str() {
            "composition_start" => {
                let _final = require_composition_partial_text(&partial_text)?;
                if composing {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC004_NESTED_COMPOSITION",
                    ));
                }
                composing = true;
            }
            "composition_update" => {
                let _partial = require_composition_partial_text(&partial_text)?;
                if !composing {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC004_UPDATE_BEFORE_START",
                    ));
                }
            }
            "composition_end" => {
                let final_text = require_composition_partial_text(&partial_text)?;
                if !composing {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC004_END_WITHOUT_OPEN_COMPOSITION",
                    ));
                }
                composing = false;
                if final_text != current_canonical_text {
                    let resulting_revision_id = next_revision_id(&current_base_revision)?;
                    operation_candidates.push(EditOperation {
                        op_id: event_id.clone(),
                        document_id: document_id.clone(),
                        base_revision_id: current_base_revision.clone(),
                        actor_id: actor_id.clone(),
                        timestamp,
                        path_scope,
                        kind: EditOperationKind::UpdateBlock {
                            block_id: block_id.clone(),
                            payload: BlockPayload::Paragraph {
                                text: final_text.clone(),
                            },
                        },
                        resulting_revision_id: resulting_revision_id.clone(),
                    });
                    last_committed_op_id = Some(event_id.clone());
                    current_canonical_text = final_text;
                    current_base_revision = resulting_revision_id;
                } else {
                    no_op_composition_end_event_ids.push(event_id.clone());
                }
            }
            "autosave_tick" => {
                require_null_partial_text(&partial_text)?;
                if composing {
                    suppressed_autosave_event_ids.push(event_id.clone());
                }
                // Post-composition autosave observes the committed update but
                // emits no second journal entry per §5.3.
            }
            "undo_request" => {
                require_null_partial_text(&partial_text)?;
                match last_committed_op_id.take() {
                    Some(target_op_id) => undo_groups.push(UndoGroupObservation {
                        undo_event_id: event_id.clone(),
                        target_op_id,
                    }),
                    None => {
                        return Err(BlockDocumentError::new(
                            "M3_EDITOR_BRIDGE_TC004_UNDO_WITHOUT_COMMITTED_COMPOSITION",
                        ));
                    }
                }
            }
            "block_split_request" | "block_merge_request" => {
                require_null_partial_text(&partial_text)?;
                if composing {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC004_BLOCK_STRUCTURE_REQUEST_DURING_COMPOSITION",
                    ));
                }
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC004_BLOCK_STRUCTURE_REQUEST_DEFERRED",
                ));
            }
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC004_EVENT_KIND_UNSUPPORTED",
                ));
            }
        }
    }

    if composing {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_DANGLING_OPEN_COMPOSITION",
        ));
    }

    Ok(KoreanCompositionOutcome {
        document_id,
        block_id,
        suppressed_autosave_event_ids,
        operation_candidates,
        no_op_composition_end_event_ids,
        undo_groups,
    })
}

fn require_composition_partial_text(
    partial_text: &Option<String>,
) -> Result<String, BlockDocumentError> {
    match partial_text {
        Some(text) => Ok(text.clone()),
        None => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_EVENT_PARTIAL_TEXT_REQUIRED",
        )),
    }
}

fn require_null_partial_text(partial_text: &Option<String>) -> Result<(), BlockDocumentError> {
    if partial_text.is_some() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_EVENT_PARTIAL_TEXT_NOT_NULL",
        ));
    }
    Ok(())
}

fn parse_tc004_path_scope(text: &str) -> Result<OwnerScope, BlockDocumentError> {
    match text {
        "workspace" => Ok(OwnerScope::Workspace),
        "assignment" => Ok(OwnerScope::Assignment),
        "knowledge" => Ok(OwnerScope::Knowledge),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_PATH_SCOPE_UNSUPPORTED",
        )),
    }
}

/// Parses the flat paragraph-style `initial_block` object per spec §3 and
/// returns its `block_id` and current paragraph text. The remaining canonical
/// fields are validated (closed-key shape, role, privacy class, validation
/// state) but only `block_id` and `text` drive the suppression outcome.
fn parse_tc004_initial_block(
    object: Vec<(String, JsonValue)>,
) -> Result<(String, String), BlockDocumentError> {
    enforce_closed_keys(
        &object,
        &[
            "block_id",
            "order_key",
            "parent_block_id",
            "privacy_class",
            "role",
            "text",
            "validation_state",
        ],
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_MISSING_KEY",
    )?;
    let block_id = take_string(
        &object,
        "block_id",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_BLOCK_ID_NOT_STRING",
    )?;
    if block_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_BLOCK_ID_EMPTY",
        ));
    }
    let _order_key = take_string(
        &object,
        "order_key",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_ORDER_KEY_NOT_STRING",
    )?;
    let _parent_block_id = take_optional_string(
        &object,
        "parent_block_id",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_PARENT_BLOCK_ID_NOT_STRING_OR_NULL",
    )?;
    let role = take_string(
        &object,
        "role",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_ROLE_NOT_STRING",
    )?;
    if role != "paragraph" {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_ROLE_UNSUPPORTED",
        ));
    }
    let privacy_class_text = take_string(
        &object,
        "privacy_class",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_PRIVACY_CLASS_NOT_STRING",
    )?;
    let _privacy_class = parse_canonical_privacy_class(&privacy_class_text)?;
    let validation_state_text = take_string(
        &object,
        "validation_state",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_VALIDATION_STATE_NOT_STRING",
    )?;
    let _validation_state = parse_canonical_validation_state(&validation_state_text)?;
    let text = take_string(
        &object,
        "text",
        "M3_EDITOR_BRIDGE_TC004_INITIAL_BLOCK_TEXT_NOT_STRING",
    )?;
    Ok((block_id, text))
}

/// Computes the next `rev_NNN` revision id, preserving the zero-padding width.
fn next_revision_id(base: &str) -> Result<String, BlockDocumentError> {
    let digits = base.strip_prefix("rev_").ok_or_else(|| {
        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC004_ENVELOPE_BASE_REVISION_ID_FORMAT")
    })?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC004_ENVELOPE_BASE_REVISION_ID_FORMAT",
        ));
    }
    let width = digits.len();
    let n: u64 = digits.parse().map_err(|_| {
        BlockDocumentError::new("M3_EDITOR_BRIDGE_TC004_ENVELOPE_BASE_REVISION_ID_FORMAT")
    })?;
    Ok(format!("rev_{:0width$}", n + 1, width = width))
}

fn parse_canonical_editor_block(
    object: Vec<(String, JsonValue)>,
) -> Result<EditorBlock, BlockDocumentError> {
    enforce_closed_keys(
        &object,
        &[
            "block_id",
            "order_key",
            "parent_block_id",
            "payload",
            "privacy_class",
            "role",
            "validation_state",
        ],
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_MISSING_KEY",
    )?;
    let block_id = take_string(
        &object,
        "block_id",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_BLOCK_ID_NOT_STRING",
    )?;
    if block_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_BLOCK_ID_EMPTY",
        ));
    }
    let order_key = take_string(
        &object,
        "order_key",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_ORDER_KEY_NOT_STRING",
    )?;
    let parent_block_id = take_optional_string(
        &object,
        "parent_block_id",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_PARENT_BLOCK_ID_NOT_STRING_OR_NULL",
    )?;
    let role = take_string(
        &object,
        "role",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_ROLE_NOT_STRING",
    )?;
    let privacy_class_text = take_string(
        &object,
        "privacy_class",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_PRIVACY_CLASS_NOT_STRING",
    )?;
    let privacy_class = parse_canonical_privacy_class(&privacy_class_text)?;
    let validation_state_text = take_string(
        &object,
        "validation_state",
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_VALIDATION_STATE_NOT_STRING",
    )?;
    let validation_state = parse_canonical_validation_state(&validation_state_text)?;
    let payload_value = object
        .into_iter()
        .find(|(k, _)| k == "payload")
        .map(|(_, v)| v)
        .ok_or_else(|| {
            BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_MISSING_KEY")
        })?;
    let payload_object = expect_object(
        payload_value,
        "M3_EDITOR_BRIDGE_TC003_INSERT_PAYLOAD_INNER_NOT_OBJECT",
    )?;
    let payload = parse_canonical_block_payload(payload_object)?;
    Ok(EditorBlock {
        block_id,
        parent_block_id,
        order_key,
        role,
        payload,
        privacy_class,
        validation_state,
    })
}

fn parse_canonical_block_payload(
    object: Vec<(String, JsonValue)>,
) -> Result<BlockPayload, BlockDocumentError> {
    let kind = object
        .iter()
        .find(|(k, _)| k == "kind")
        .and_then(|(_, v)| match v {
            JsonValue::String(s) => Some(s.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_KIND_MISSING")
        })?;
    match kind.as_str() {
        "heading" => {
            enforce_closed_keys(
                &object,
                &["kind", "text"],
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_HEADING_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_HEADING_MISSING_KEY",
            )?;
            let text = take_string(
                &object,
                "text",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_HEADING_TEXT_NOT_STRING",
            )?;
            Ok(BlockPayload::Heading { text })
        }
        "paragraph" => {
            enforce_closed_keys(
                &object,
                &["kind", "text"],
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_PARAGRAPH_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_PARAGRAPH_MISSING_KEY",
            )?;
            let text = take_string(
                &object,
                "text",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_PARAGRAPH_TEXT_NOT_STRING",
            )?;
            Ok(BlockPayload::Paragraph { text })
        }
        "checklist" => {
            enforce_closed_keys(
                &object,
                &["items", "kind"],
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_MISSING_KEY",
            )?;
            let items_value = object
                .into_iter()
                .find(|(k, _)| k == "items")
                .map(|(_, v)| v)
                .ok_or_else(|| {
                    BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_MISSING_KEY",
                    )
                })?;
            let items_array = expect_array(
                items_value,
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEMS_NOT_ARRAY",
            )?;
            let mut items: Vec<ChecklistItem> = Vec::with_capacity(items_array.len());
            for item_value in items_array {
                let item_object = expect_object(
                    item_value,
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEM_NOT_OBJECT",
                )?;
                enforce_closed_keys(
                    &item_object,
                    &["checked", "text"],
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEM_UNKNOWN_KEY",
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEM_MISSING_KEY",
                )?;
                let text = take_string(
                    &item_object,
                    "text",
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEM_TEXT_NOT_STRING",
                )?;
                let checked = take_bool(
                    &item_object,
                    "checked",
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CHECKLIST_ITEM_CHECKED_NOT_BOOL",
                )?;
                items.push(ChecklistItem { text, checked });
            }
            Ok(BlockPayload::Checklist { items })
        }
        "code" => {
            enforce_closed_keys(
                &object,
                &["kind", "language", "source"],
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CODE_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CODE_MISSING_KEY",
            )?;
            let language = take_optional_string(
                &object,
                "language",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CODE_LANGUAGE_NOT_STRING_OR_NULL",
            )?;
            let source = take_string(
                &object,
                "source",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_CODE_SOURCE_NOT_STRING",
            )?;
            Ok(BlockPayload::Code { language, source })
        }
        "table" => {
            enforce_closed_keys(
                &object,
                &["alignments", "headers", "kind", "rows"],
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_MISSING_KEY",
            )?;
            let mut headers: Option<Vec<String>> = None;
            let mut alignments: Option<Vec<TableAlignment>> = None;
            let mut rows: Option<Vec<Vec<String>>> = None;
            for (k, v) in object {
                match k.as_str() {
                    "headers" => {
                        let array = expect_array(
                            v,
                            "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_HEADERS_NOT_ARRAY",
                        )?;
                        let mut parsed: Vec<String> = Vec::with_capacity(array.len());
                        for header_value in array {
                            match header_value {
                                JsonValue::String(s) => parsed.push(s),
                                _ => {
                                    return Err(BlockDocumentError::new(
                                        "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_HEADER_NOT_STRING",
                                    ));
                                }
                            }
                        }
                        headers = Some(parsed);
                    }
                    "alignments" => {
                        let array = expect_array(
                            v,
                            "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ALIGNMENTS_NOT_ARRAY",
                        )?;
                        let mut parsed: Vec<TableAlignment> = Vec::with_capacity(array.len());
                        for align_value in array {
                            match align_value {
                                JsonValue::String(s) => {
                                    parsed.push(parse_canonical_table_alignment(&s)?);
                                }
                                _ => {
                                    return Err(BlockDocumentError::new(
                                        "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ALIGNMENT_NOT_STRING",
                                    ));
                                }
                            }
                        }
                        alignments = Some(parsed);
                    }
                    "rows" => {
                        let array = expect_array(
                            v,
                            "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ROWS_NOT_ARRAY",
                        )?;
                        let mut parsed: Vec<Vec<String>> = Vec::with_capacity(array.len());
                        for row_value in array {
                            let row_array = expect_array(
                                row_value,
                                "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ROW_NOT_ARRAY",
                            )?;
                            let mut row_parsed: Vec<String> = Vec::with_capacity(row_array.len());
                            for cell_value in row_array {
                                match cell_value {
                                    JsonValue::String(s) => row_parsed.push(s),
                                    _ => {
                                        return Err(BlockDocumentError::new(
                                            "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_CELL_NOT_STRING",
                                        ));
                                    }
                                }
                            }
                            parsed.push(row_parsed);
                        }
                        rows = Some(parsed);
                    }
                    _ => {}
                }
            }
            let headers = headers.ok_or_else(|| {
                BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_MISSING_KEY")
            })?;
            let alignments = alignments.ok_or_else(|| {
                BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_MISSING_KEY")
            })?;
            let rows = rows.ok_or_else(|| {
                BlockDocumentError::new("M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_MISSING_KEY")
            })?;
            if alignments.len() != headers.len() {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ALIGNMENT_WIDTH_MISMATCH",
                ));
            }
            for row in &rows {
                if row.len() != headers.len() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_TABLE_ROW_WIDTH_MISMATCH",
                    ));
                }
            }
            Ok(BlockPayload::Table {
                headers,
                alignments,
                rows,
            })
        }
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_BLOCK_PAYLOAD_KIND_UNSUPPORTED",
        )),
    }
}

fn parse_canonical_privacy_class(text: &str) -> Result<PrivacyClass, BlockDocumentError> {
    match text {
        "course" => Ok(PrivacyClass::Course),
        "student_private" => Ok(PrivacyClass::StudentPrivate),
        "submission" => Ok(PrivacyClass::Submission),
        "public_example_candidate" => Ok(PrivacyClass::PublicExampleCandidate),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_PRIVACY_CLASS_UNSUPPORTED",
        )),
    }
}

fn parse_canonical_validation_state(text: &str) -> Result<ValidationState, BlockDocumentError> {
    match text {
        "unchecked" => Ok(ValidationState::Unchecked),
        "pass" => Ok(ValidationState::Pass),
        "warning" => Ok(ValidationState::Warning),
        "fail" => Ok(ValidationState::Fail),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_VALIDATION_STATE_UNSUPPORTED",
        )),
    }
}

fn parse_canonical_table_alignment(text: &str) -> Result<TableAlignment, BlockDocumentError> {
    match text {
        "left" => Ok(TableAlignment::Left),
        "center" => Ok(TableAlignment::Center),
        "right" => Ok(TableAlignment::Right),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC003_TABLE_ALIGNMENT_UNSUPPORTED",
        )),
    }
}

fn take_optional_string(
    obj: &[(String, JsonValue)],
    key: &str,
    error_code: &str,
) -> Result<Option<String>, BlockDocumentError> {
    match obj.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(JsonValue::String(s)) => Ok(Some(s.clone())),
        Some(JsonValue::Null) => Ok(None),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

fn enforce_closed_keys(
    obj: &[(String, JsonValue)],
    allowed: &[&str],
    unknown_code: &str,
    missing_code: &str,
) -> Result<(), BlockDocumentError> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (k, _) in obj {
        if !allowed.contains(&k.as_str()) {
            return Err(BlockDocumentError::new(unknown_code));
        }
        if !seen.insert(k.as_str()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_OBJECT_DUPLICATE_KEY",
            ));
        }
    }
    for &required in allowed {
        if !obj.iter().any(|(k, _)| k == required) {
            return Err(BlockDocumentError::new(missing_code));
        }
    }
    Ok(())
}

fn take_string(
    obj: &[(String, JsonValue)],
    key: &str,
    error_code: &str,
) -> Result<String, BlockDocumentError> {
    match obj.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(JsonValue::String(s)) => Ok(s.clone()),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

fn take_bool(
    obj: &[(String, JsonValue)],
    key: &str,
    error_code: &str,
) -> Result<bool, BlockDocumentError> {
    match obj.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(JsonValue::Bool(b)) => Ok(*b),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

fn take_u64(
    obj: &[(String, JsonValue)],
    key: &str,
    error_code: &str,
) -> Result<u64, BlockDocumentError> {
    match obj.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
        Some(JsonValue::Number(n)) if *n >= 0.0 && n.fract() == 0.0 => Ok(*n as u64),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

fn expect_object(
    value: JsonValue,
    error_code: &str,
) -> Result<Vec<(String, JsonValue)>, BlockDocumentError> {
    match value {
        JsonValue::Object(items) => Ok(items),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

fn expect_array(value: JsonValue, error_code: &str) -> Result<Vec<JsonValue>, BlockDocumentError> {
    match value {
        JsonValue::Array(items) => Ok(items),
        _ => Err(BlockDocumentError::new(error_code)),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum JsonValue {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

fn parse_json(text: &str) -> Result<JsonValue, BlockDocumentError> {
    let chars: Vec<char> = text.chars().collect();
    let mut pos = 0;
    skip_ws(&chars, &mut pos);
    let value = parse_value(&chars, &mut pos)?;
    skip_ws(&chars, &mut pos);
    if pos != chars.len() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_JSON_TRAILING_INPUT",
        ));
    }
    Ok(value)
}

fn parse_value(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    skip_ws(chars, pos);
    let c = *chars
        .get(*pos)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_UNEXPECTED_END"))?;
    match c {
        '{' => parse_object(chars, pos),
        '[' => parse_array(chars, pos),
        '"' => parse_string(chars, pos).map(JsonValue::String),
        't' | 'f' => parse_bool(chars, pos),
        'n' => parse_null(chars, pos),
        '-' | '0'..='9' => parse_number(chars, pos),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_JSON_UNEXPECTED_CHARACTER",
        )),
    }
}

fn parse_object(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    *pos += 1; // consume '{'
    let mut items: Vec<(String, JsonValue)> = Vec::new();
    skip_ws(chars, pos);
    if chars.get(*pos) == Some(&'}') {
        *pos += 1;
        return Ok(JsonValue::Object(items));
    }
    loop {
        skip_ws(chars, pos);
        if chars.get(*pos) != Some(&'"') {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_OBJECT_KEY_NOT_STRING",
            ));
        }
        let key = parse_string(chars, pos)?;
        if items.iter().any(|(existing, _)| existing == &key) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_OBJECT_DUPLICATE_KEY",
            ));
        }
        skip_ws(chars, pos);
        if chars.get(*pos) != Some(&':') {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_OBJECT_MISSING_COLON",
            ));
        }
        *pos += 1;
        skip_ws(chars, pos);
        let value = parse_value(chars, pos)?;
        items.push((key, value));
        skip_ws(chars, pos);
        match chars.get(*pos) {
            Some(',') => {
                *pos += 1;
            }
            Some('}') => {
                *pos += 1;
                return Ok(JsonValue::Object(items));
            }
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_JSON_OBJECT_EXPECTED_COMMA_OR_CLOSE",
                ));
            }
        }
    }
}

fn parse_array(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    *pos += 1; // consume '['
    let mut items: Vec<JsonValue> = Vec::new();
    skip_ws(chars, pos);
    if chars.get(*pos) == Some(&']') {
        *pos += 1;
        return Ok(JsonValue::Array(items));
    }
    loop {
        let value = parse_value(chars, pos)?;
        items.push(value);
        skip_ws(chars, pos);
        match chars.get(*pos) {
            Some(',') => {
                *pos += 1;
            }
            Some(']') => {
                *pos += 1;
                return Ok(JsonValue::Array(items));
            }
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_JSON_ARRAY_EXPECTED_COMMA_OR_CLOSE",
                ));
            }
        }
    }
}

fn parse_string(chars: &[char], pos: &mut usize) -> Result<String, BlockDocumentError> {
    if chars.get(*pos) != Some(&'"') {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_JSON_STRING_EXPECTED_QUOTE",
        ));
    }
    *pos += 1;
    let mut s = String::new();
    while let Some(&c) = chars.get(*pos) {
        match c {
            '"' => {
                *pos += 1;
                return Ok(s);
            }
            '\\' => {
                *pos += 1;
                let esc = *chars.get(*pos).ok_or_else(|| {
                    BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_STRING_BAD_ESCAPE")
                })?;
                match esc {
                    '"' => s.push('"'),
                    '\\' => s.push('\\'),
                    '/' => s.push('/'),
                    'b' => s.push('\u{0008}'),
                    'f' => s.push('\u{000C}'),
                    'n' => s.push('\n'),
                    'r' => s.push('\r'),
                    't' => s.push('\t'),
                    'u' => s.push(parse_unicode_escape(chars, pos)?),
                    _ => {
                        return Err(BlockDocumentError::new(
                            "M3_EDITOR_BRIDGE_JSON_STRING_UNKNOWN_ESCAPE",
                        ));
                    }
                }
                *pos += 1;
            }
            _ => {
                if c <= '\u{001F}' {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_JSON_STRING_CONTROL_CHARACTER",
                    ));
                }
                s.push(c);
                *pos += 1;
            }
        }
    }
    Err(BlockDocumentError::new(
        "M3_EDITOR_BRIDGE_JSON_STRING_UNTERMINATED",
    ))
}

fn parse_unicode_escape(chars: &[char], pos: &mut usize) -> Result<char, BlockDocumentError> {
    let code = parse_hex4_after_u(chars, pos)?;
    if (0xD800..=0xDBFF).contains(&code) {
        if chars.get(*pos + 1) != Some(&'\\') || chars.get(*pos + 2) != Some(&'u') {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE",
            ));
        }
        *pos += 2;
        let low = parse_hex4_after_u(chars, pos)?;
        if !(0xDC00..=0xDFFF).contains(&low) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE",
            ));
        }
        let scalar = 0x10000 + ((code - 0xD800) << 10) + (low - 0xDC00);
        return char::from_u32(scalar)
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE"));
    }
    if (0xDC00..=0xDFFF).contains(&code) {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE",
        ));
    }
    char::from_u32(code)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE"))
}

fn parse_hex4_after_u(chars: &[char], pos: &mut usize) -> Result<u32, BlockDocumentError> {
    let mut code = 0u32;
    for _ in 0..4 {
        *pos += 1;
        let hex = *chars
            .get(*pos)
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE"))?;
        let d = hex
            .to_digit(16)
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_STRING_BAD_UNICODE"))?;
        code = code * 16 + d;
    }
    Ok(code)
}

fn parse_bool(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    if chars.get(*pos..*pos + 4) == Some(&['t', 'r', 'u', 'e']) {
        *pos += 4;
        return Ok(JsonValue::Bool(true));
    }
    if chars.get(*pos..*pos + 5) == Some(&['f', 'a', 'l', 's', 'e']) {
        *pos += 5;
        return Ok(JsonValue::Bool(false));
    }
    Err(BlockDocumentError::new(
        "M3_EDITOR_BRIDGE_JSON_BOOL_INVALID",
    ))
}

fn parse_null(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    if chars.get(*pos..*pos + 4) == Some(&['n', 'u', 'l', 'l']) {
        *pos += 4;
        return Ok(JsonValue::Null);
    }
    Err(BlockDocumentError::new(
        "M3_EDITOR_BRIDGE_JSON_NULL_INVALID",
    ))
}

fn parse_number(chars: &[char], pos: &mut usize) -> Result<JsonValue, BlockDocumentError> {
    let start = *pos;
    if chars.get(*pos) == Some(&'-') {
        *pos += 1;
    }

    match chars.get(*pos) {
        Some('0') => {
            *pos += 1;
            if matches!(chars.get(*pos), Some('0'..='9')) {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_JSON_NUMBER_INVALID",
                ));
            }
        }
        Some('1'..='9') => {
            *pos += 1;
            while matches!(chars.get(*pos), Some('0'..='9')) {
                *pos += 1;
            }
        }
        _ => {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_NUMBER_INVALID",
            ));
        }
    }

    if chars.get(*pos) == Some(&'.') {
        *pos += 1;
        if !matches!(chars.get(*pos), Some('0'..='9')) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_NUMBER_INVALID",
            ));
        }
        while matches!(chars.get(*pos), Some('0'..='9')) {
            *pos += 1;
        }
    }

    if matches!(chars.get(*pos), Some('e' | 'E')) {
        *pos += 1;
        if matches!(chars.get(*pos), Some('+' | '-')) {
            *pos += 1;
        }
        if !matches!(chars.get(*pos), Some('0'..='9')) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_JSON_NUMBER_INVALID",
            ));
        }
        while matches!(chars.get(*pos), Some('0'..='9')) {
            *pos += 1;
        }
    }

    let text: String = chars[start..*pos].iter().collect();
    let value: f64 = text
        .parse()
        .map_err(|_| BlockDocumentError::new("M3_EDITOR_BRIDGE_JSON_NUMBER_INVALID"))?;
    Ok(JsonValue::Number(value))
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while let Some(&c) = chars.get(*pos) {
        match c {
            ' ' | '\t' | '\n' | '\r' => *pos += 1,
            _ => return,
        }
    }
}

/// Severity of a validation finding per
/// [Editor Adapter Bridge TC-005 Fixture Source Contract Specification] §4.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationSeverity {
    Error,
    Warning,
}

/// Overall disposition of a fixture-local validation request per spec §4.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationDisposition {
    Accepted,
    AcceptedWithWarnings,
    Rejected,
}

/// A single deterministic validation finding per spec §4.2. The `diagnostic`
/// is a fixed description and never echoes offending fixture bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationFinding {
    pub rule_id: String,
    pub severity: ValidationSeverity,
    pub target_block_id: Option<String>,
    pub diagnostic: String,
}

/// The deterministic outcome of a fixture-local validation request per spec §4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationOutcome {
    pub document_id: String,
    pub disposition: ValidationDisposition,
    pub findings: Vec<ValidationFinding>,
}

const SUPPORTED_BLOCK_KINDS: [&str; 5] = ["heading", "paragraph", "checklist", "code", "table"];

/// Validates a toolkit-neutral fixture validation-request document per the
/// bridge specification §9 validation hooks and §10 error/rollback model,
/// scoped to the §12 anchor's four named categories: duplicate block IDs,
/// unsupported schema, unsupported-node loss (strict error vs lossy-warn
/// warning), and privacy-class visibility.
///
/// Structural fixture-authoring problems (unknown/missing keys, wrong types,
/// unsupported envelope tokens) return `Err`. Semantic validation violations
/// are returned as findings on `Ok(ValidationOutcome)`; any `Error`-severity
/// finding forces a `Rejected` disposition per §10. The function is pure and
/// dependency-free and does not modify any canonical type.
pub fn validate_block_document_from_fixture_json(
    json: &str,
) -> Result<ValidationOutcome, BlockDocumentError> {
    let value = parse_json(json)?;
    let envelope = expect_object(value, "M3_EDITOR_BRIDGE_TC005_ENVELOPE_NOT_OBJECT")?;

    enforce_closed_keys(
        &envelope,
        &[
            "blocks",
            "document_id",
            "editor_kind",
            "owner_scope",
            "schema_version",
            "validation_profile",
        ],
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_MISSING_KEY",
    )?;

    let document_id = take_string(
        &envelope,
        "document_id",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_DOCUMENT_ID_NOT_STRING",
    )?;
    if document_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC005_ENVELOPE_DOCUMENT_ID_EMPTY",
        ));
    }
    let editor_kind = take_string(
        &envelope,
        "editor_kind",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_EDITOR_KIND_NOT_STRING",
    )?;
    if editor_kind != EXPECTED_EDITOR_KIND {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC005_ENVELOPE_EDITOR_KIND_UNSUPPORTED",
        ));
    }
    let owner_scope_text = take_string(
        &envelope,
        "owner_scope",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_OWNER_SCOPE_NOT_STRING",
    )?;
    let owner_scope = parse_tc005_owner_scope(&owner_scope_text)?;
    let schema_version = take_string(
        &envelope,
        "schema_version",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_SCHEMA_VERSION_NOT_STRING",
    )?;
    let validation_profile_text = take_string(
        &envelope,
        "validation_profile",
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_VALIDATION_PROFILE_NOT_STRING",
    )?;
    let lossy_warn = match validation_profile_text.as_str() {
        "strict" => false,
        "lossy-warn" => true,
        _ => {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC005_ENVELOPE_VALIDATION_PROFILE_UNSUPPORTED",
            ));
        }
    };

    let blocks_value = envelope
        .into_iter()
        .find(|(k, _)| k == "blocks")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC005_ENVELOPE_MISSING_KEY"))?;
    let blocks_array = expect_array(
        blocks_value,
        "M3_EDITOR_BRIDGE_TC005_ENVELOPE_BLOCKS_NOT_ARRAY",
    )?;

    let mut findings: Vec<ValidationFinding> = Vec::new();

    // Document-level hook: schema-version validation (§9 / §10).
    if schema_version != BLOCK_SCHEMA_VERSION {
        findings.push(ValidationFinding {
            rule_id: "TC005_SCHEMA_VERSION_UNSUPPORTED".to_string(),
            severity: ValidationSeverity::Error,
            target_block_id: None,
            diagnostic: "schema_version is not the supported canonical block schema version"
                .to_string(),
        });
    }

    let mut seen_block_ids: BTreeSet<String> = BTreeSet::new();
    for block_value in blocks_array.into_iter() {
        let block = expect_object(block_value, "M3_EDITOR_BRIDGE_TC005_BLOCK_NOT_OBJECT")?;
        enforce_closed_keys(
            &block,
            &[
                "block_id",
                "order_key",
                "parent_block_id",
                "payload",
                "privacy_class",
                "role",
                "validation_state",
            ],
            "M3_EDITOR_BRIDGE_TC005_BLOCK_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_TC005_BLOCK_MISSING_KEY",
        )?;
        let block_id = take_string(
            &block,
            "block_id",
            "M3_EDITOR_BRIDGE_TC005_BLOCK_BLOCK_ID_NOT_STRING",
        )?;
        if block_id.is_empty() {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC005_BLOCK_BLOCK_ID_EMPTY",
            ));
        }
        let privacy_class_text = take_string(
            &block,
            "privacy_class",
            "M3_EDITOR_BRIDGE_TC005_BLOCK_PRIVACY_CLASS_NOT_STRING",
        )?;
        let privacy_class = parse_canonical_privacy_class(&privacy_class_text)?;
        let payload_value = block
            .iter()
            .find(|(k, _)| k == "payload")
            .map(|(_, v)| v.clone())
            .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC005_BLOCK_MISSING_KEY"))?;
        let payload_object = expect_object(
            payload_value,
            "M3_EDITOR_BRIDGE_TC005_BLOCK_PAYLOAD_NOT_OBJECT",
        )?;
        let payload_kind = take_string(
            &payload_object,
            "kind",
            "M3_EDITOR_BRIDGE_TC005_BLOCK_PAYLOAD_KIND_NOT_STRING",
        )?;

        // Hook: block-id uniqueness (§9 / §10).
        if !seen_block_ids.insert(block_id.clone()) {
            findings.push(ValidationFinding {
                rule_id: "TC005_BLOCK_ID_UNIQUENESS".to_string(),
                severity: ValidationSeverity::Error,
                target_block_id: Some(block_id.clone()),
                diagnostic: "duplicate block_id within the document".to_string(),
            });
        }

        // Hook: unsupported-node loss (§9 / §10) with strict vs lossy-warn disposition.
        if !SUPPORTED_BLOCK_KINDS.contains(&payload_kind.as_str()) {
            findings.push(ValidationFinding {
                rule_id: "TC005_UNSUPPORTED_BLOCK".to_string(),
                severity: if lossy_warn {
                    ValidationSeverity::Warning
                } else {
                    ValidationSeverity::Error
                },
                target_block_id: Some(block_id.clone()),
                diagnostic: "block payload kind is not a supported M3 baseline kind".to_string(),
            });
        }

        // Hook: privacy-class visibility (§9). Private/submission content is not
        // permitted in a knowledge (course-public) owner scope.
        if owner_scope == OwnerScope::Knowledge
            && matches!(
                privacy_class,
                PrivacyClass::StudentPrivate | PrivacyClass::Submission
            )
        {
            findings.push(ValidationFinding {
                rule_id: "TC005_PRIVACY_CLASS_VISIBILITY".to_string(),
                severity: ValidationSeverity::Error,
                target_block_id: Some(block_id.clone()),
                diagnostic:
                    "private/submission privacy class is not permitted in a knowledge-scope document"
                        .to_string(),
            });
        }
    }

    let disposition = if findings
        .iter()
        .any(|f| f.severity == ValidationSeverity::Error)
    {
        ValidationDisposition::Rejected
    } else if findings
        .iter()
        .any(|f| f.severity == ValidationSeverity::Warning)
    {
        ValidationDisposition::AcceptedWithWarnings
    } else {
        ValidationDisposition::Accepted
    };

    Ok(ValidationOutcome {
        document_id,
        disposition,
        findings,
    })
}

fn parse_tc005_owner_scope(text: &str) -> Result<OwnerScope, BlockDocumentError> {
    match text {
        "workspace" => Ok(OwnerScope::Workspace),
        "assignment" => Ok(OwnerScope::Assignment),
        "knowledge" => Ok(OwnerScope::Knowledge),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC005_ENVELOPE_OWNER_SCOPE_UNSUPPORTED",
        )),
    }
}

/// A single rejected operation candidate recorded during rollback derivation
/// per the TC-006 fixture source contract §4.2. Rejected candidates are never
/// applied to the rendered revision and never journal-appended (bridge §10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedOperation {
    pub op_id: String,
    pub rejection_rule_id: String,
    pub severity: ValidationSeverity,
}

/// The deterministic outcome of a fixture-local rollback scenario per the TC-006
/// fixture source contract §4. `rendered_revision` is the canonical block
/// snapshot of the last accepted revision (the base blocks plus exactly the
/// accepted candidates applied in order); rejected candidates appear in
/// `rejected_operations` only and never in `rendered_revision` or
/// `journal_appended_op_ids`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackOutcome {
    pub document_id: String,
    pub base_revision_id: String,
    pub rendered_revision: Vec<EditorBlock>,
    pub rejected_operations: Vec<RejectedOperation>,
    pub transient_state_discarded: bool,
    pub journal_appended_op_ids: Vec<String>,
}

/// Derives a rollback outcome from a toolkit-neutral fixture rollback-scenario
/// document per the bridge specification §10 error/rollback model and the §12
/// anchor `TC-M3-EDITOR-BRIDGE-006`: a rejected operation re-renders from the
/// last accepted canonical revision, the rejected candidate is never appended
/// to the journal, and the canonical snapshot is not mutated for it.
///
/// Accepted candidates are applied in order to the base block snapshot; a
/// rejected candidate is recorded but not applied. Structural fixture-authoring
/// problems (unknown/missing keys, wrong verdict token, accept/reject vs
/// rejection_rule_id inconsistency, duplicate ids) return `Err`. The function is
/// pure and dependency-free and does not modify any canonical type.
pub fn derive_rollback_outcome_from_fixture_json(
    json: &str,
) -> Result<RollbackOutcome, BlockDocumentError> {
    let value = parse_json(json)?;
    let envelope = expect_object(value, "M3_EDITOR_BRIDGE_TC006_ENVELOPE_NOT_OBJECT")?;

    enforce_closed_keys(
        &envelope,
        &[
            "base_blocks",
            "base_revision_id",
            "document_id",
            "editor_kind",
            "operations",
            "owner_scope",
            "schema_version",
        ],
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_UNKNOWN_KEY",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_MISSING_KEY",
    )?;

    let base_revision_id = take_string(
        &envelope,
        "base_revision_id",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_BASE_REVISION_ID_NOT_STRING",
    )?;
    if base_revision_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_ENVELOPE_BASE_REVISION_ID_EMPTY",
        ));
    }
    let document_id = take_string(
        &envelope,
        "document_id",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_DOCUMENT_ID_NOT_STRING",
    )?;
    if document_id.is_empty() {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_ENVELOPE_DOCUMENT_ID_EMPTY",
        ));
    }
    let editor_kind = take_string(
        &envelope,
        "editor_kind",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_EDITOR_KIND_NOT_STRING",
    )?;
    if editor_kind != EXPECTED_EDITOR_KIND {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_ENVELOPE_EDITOR_KIND_UNSUPPORTED",
        ));
    }
    let owner_scope_text = take_string(
        &envelope,
        "owner_scope",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_OWNER_SCOPE_NOT_STRING",
    )?;
    parse_tc006_owner_scope(&owner_scope_text)?;
    let schema_version = take_string(
        &envelope,
        "schema_version",
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_SCHEMA_VERSION_NOT_STRING",
    )?;
    if schema_version != BLOCK_SCHEMA_VERSION {
        return Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_ENVELOPE_SCHEMA_VERSION_UNSUPPORTED",
        ));
    }

    // Build the base canonical block snapshot (the last persisted accepted
    // revision) from `base_blocks`.
    let base_blocks_value = envelope
        .iter()
        .find(|(k, _)| k == "base_blocks")
        .map(|(_, v)| v.clone())
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_ENVELOPE_MISSING_KEY"))?;
    let base_blocks_array = expect_array(
        base_blocks_value,
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_BASE_BLOCKS_NOT_ARRAY",
    )?;
    let mut rendered: Vec<EditorBlock> = Vec::with_capacity(base_blocks_array.len());
    let mut base_block_ids: BTreeSet<String> = BTreeSet::new();
    for block_value in base_blocks_array.into_iter() {
        let block_object =
            expect_object(block_value, "M3_EDITOR_BRIDGE_TC006_BASE_BLOCK_NOT_OBJECT")?;
        let block = parse_canonical_editor_block(block_object)?;
        if !base_block_ids.insert(block.block_id.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC006_BASE_BLOCK_ID_DUPLICATE",
            ));
        }
        rendered.push(block);
    }

    let operations_value = envelope
        .into_iter()
        .find(|(k, _)| k == "operations")
        .map(|(_, v)| v)
        .ok_or_else(|| BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_ENVELOPE_MISSING_KEY"))?;
    let operations_array = expect_array(
        operations_value,
        "M3_EDITOR_BRIDGE_TC006_ENVELOPE_OPERATIONS_NOT_ARRAY",
    )?;

    let mut rejected_operations: Vec<RejectedOperation> = Vec::new();
    let mut journal_appended_op_ids: Vec<String> = Vec::new();
    let mut seen_op_ids: BTreeSet<String> = BTreeSet::new();

    for op_value in operations_array.into_iter() {
        let op_object = expect_object(op_value, "M3_EDITOR_BRIDGE_TC006_OPERATION_NOT_OBJECT")?;
        enforce_closed_keys(
            &op_object,
            &[
                "expected_verdict",
                "op_id",
                "operation",
                "rejection_rule_id",
            ],
            "M3_EDITOR_BRIDGE_TC006_OPERATION_UNKNOWN_KEY",
            "M3_EDITOR_BRIDGE_TC006_OPERATION_MISSING_KEY",
        )?;
        let op_id = take_string(
            &op_object,
            "op_id",
            "M3_EDITOR_BRIDGE_TC006_OPERATION_OP_ID_NOT_STRING",
        )?;
        if op_id.is_empty() {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC006_OPERATION_OP_ID_EMPTY",
            ));
        }
        if !seen_op_ids.insert(op_id.clone()) {
            return Err(BlockDocumentError::new(
                "M3_EDITOR_BRIDGE_TC006_OPERATION_OP_ID_DUPLICATE",
            ));
        }
        let expected_verdict = take_string(
            &op_object,
            "expected_verdict",
            "M3_EDITOR_BRIDGE_TC006_OPERATION_EXPECTED_VERDICT_NOT_STRING",
        )?;
        let rejection_rule_id = take_optional_string(
            &op_object,
            "rejection_rule_id",
            "M3_EDITOR_BRIDGE_TC006_OPERATION_REJECTION_RULE_ID_NOT_STRING_OR_NULL",
        )?;
        let operation_value = op_object
            .into_iter()
            .find(|(k, _)| k == "operation")
            .map(|(_, v)| v)
            .ok_or_else(|| {
                BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_OPERATION_MISSING_KEY")
            })?;

        match expected_verdict.as_str() {
            "accept" => {
                if rejection_rule_id.is_some() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC006_OPERATION_ACCEPT_HAS_REJECTION_RULE_ID",
                    ));
                }
                let kind = parse_tc006_operation(operation_value)?;
                apply_accepted_operation(&mut rendered, kind)?;
                journal_appended_op_ids.push(op_id);
            }
            "reject" => {
                let rule = rejection_rule_id.ok_or_else(|| {
                    BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC006_OPERATION_REJECT_MISSING_RULE_ID",
                    )
                })?;
                if rule.is_empty() {
                    return Err(BlockDocumentError::new(
                        "M3_EDITOR_BRIDGE_TC006_OPERATION_REJECT_RULE_ID_EMPTY",
                    ));
                }
                // The candidate must still be a structurally known operation so the
                // fixture is well-formed, but it is not applied and not journal-appended.
                parse_tc006_operation(operation_value)?;
                rejected_operations.push(RejectedOperation {
                    op_id,
                    rejection_rule_id: rule,
                    severity: ValidationSeverity::Error,
                });
            }
            _ => {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC006_OPERATION_EXPECTED_VERDICT_UNSUPPORTED",
                ));
            }
        }
    }

    let transient_state_discarded = !rejected_operations.is_empty();

    Ok(RollbackOutcome {
        document_id,
        base_revision_id,
        rendered_revision: rendered,
        rejected_operations,
        transient_state_discarded,
        journal_appended_op_ids,
    })
}

fn parse_tc006_owner_scope(text: &str) -> Result<OwnerScope, BlockDocumentError> {
    match text {
        "workspace" => Ok(OwnerScope::Workspace),
        "assignment" => Ok(OwnerScope::Assignment),
        "knowledge" => Ok(OwnerScope::Knowledge),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_ENVELOPE_OWNER_SCOPE_UNSUPPORTED",
        )),
    }
}

fn parse_tc006_operation(value: JsonValue) -> Result<EditOperationKind, BlockDocumentError> {
    let object = expect_object(
        value,
        "M3_EDITOR_BRIDGE_TC006_OPERATION_OPERATION_NOT_OBJECT",
    )?;
    let kind = take_string(
        &object,
        "kind",
        "M3_EDITOR_BRIDGE_TC006_OPERATION_KIND_NOT_STRING",
    )?;
    match kind.as_str() {
        "insert_block" => {
            enforce_closed_keys(
                &object,
                &["block", "kind"],
                "M3_EDITOR_BRIDGE_TC006_INSERT_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC006_INSERT_MISSING_KEY",
            )?;
            let block_value = object
                .into_iter()
                .find(|(k, _)| k == "block")
                .map(|(_, v)| v)
                .ok_or_else(|| {
                    BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_INSERT_MISSING_KEY")
                })?;
            let block_object = expect_object(
                block_value,
                "M3_EDITOR_BRIDGE_TC006_INSERT_BLOCK_NOT_OBJECT",
            )?;
            let block = parse_canonical_editor_block(block_object)?;
            Ok(EditOperationKind::InsertBlock { block })
        }
        "update_block" => {
            enforce_closed_keys(
                &object,
                &["block_id", "kind", "payload"],
                "M3_EDITOR_BRIDGE_TC006_UPDATE_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC006_UPDATE_MISSING_KEY",
            )?;
            let block_id = take_string(
                &object,
                "block_id",
                "M3_EDITOR_BRIDGE_TC006_UPDATE_BLOCK_ID_NOT_STRING",
            )?;
            if block_id.is_empty() {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC006_UPDATE_BLOCK_ID_EMPTY",
                ));
            }
            let payload_value = object
                .into_iter()
                .find(|(k, _)| k == "payload")
                .map(|(_, v)| v)
                .ok_or_else(|| {
                    BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_UPDATE_MISSING_KEY")
                })?;
            let payload_object = expect_object(
                payload_value,
                "M3_EDITOR_BRIDGE_TC006_UPDATE_PAYLOAD_NOT_OBJECT",
            )?;
            let payload = parse_canonical_block_payload(payload_object)?;
            Ok(EditOperationKind::UpdateBlock { block_id, payload })
        }
        "delete_block" => {
            enforce_closed_keys(
                &object,
                &["block_id", "kind"],
                "M3_EDITOR_BRIDGE_TC006_DELETE_UNKNOWN_KEY",
                "M3_EDITOR_BRIDGE_TC006_DELETE_MISSING_KEY",
            )?;
            let block_id = take_string(
                &object,
                "block_id",
                "M3_EDITOR_BRIDGE_TC006_DELETE_BLOCK_ID_NOT_STRING",
            )?;
            if block_id.is_empty() {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC006_DELETE_BLOCK_ID_EMPTY",
                ));
            }
            Ok(EditOperationKind::DeleteBlock { block_id })
        }
        "move_block" | "attach_asset" | "validate_block" | "bind_export" => Err(
            BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_OPERATION_KIND_DEFERRED"),
        ),
        _ => Err(BlockDocumentError::new(
            "M3_EDITOR_BRIDGE_TC006_OPERATION_KIND_UNSUPPORTED",
        )),
    }
}

fn apply_accepted_operation(
    blocks: &mut Vec<EditorBlock>,
    kind: EditOperationKind,
) -> Result<(), BlockDocumentError> {
    match kind {
        EditOperationKind::InsertBlock { block } => {
            if blocks.iter().any(|b| b.block_id == block.block_id) {
                return Err(BlockDocumentError::new(
                    "M3_EDITOR_BRIDGE_TC006_APPLY_DUPLICATE_INSERT",
                ));
            }
            blocks.push(block);
        }
        EditOperationKind::UpdateBlock { block_id, payload } => {
            let target = blocks
                .iter_mut()
                .find(|b| b.block_id == block_id)
                .ok_or_else(|| {
                    BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_APPLY_UNKNOWN_BLOCK")
                })?;
            target.payload = payload;
        }
        EditOperationKind::DeleteBlock { block_id } => {
            let position = blocks
                .iter()
                .position(|b| b.block_id == block_id)
                .ok_or_else(|| {
                    BlockDocumentError::new("M3_EDITOR_BRIDGE_TC006_APPLY_UNKNOWN_BLOCK")
                })?;
            blocks.remove(position);
        }
    }
    Ok(())
}
