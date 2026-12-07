//! Versioned document persistence (ADR-0004).
//!
//! The persisted file is a UTF-8 JSON document with a versioned envelope:
//!
//! ```json
//! {
//!   "format_version": 1,
//!   "app_version": "<writer app version>",
//!   "kernel": { "name": "truck" },
//!   "document": { ... }
//! }
//! ```
//!
//! Geometry is **not** persisted: bodies are derived by re-evaluating the
//! feature history through the kernel at load time (ADR-0004). Loading
//! policy (`DOCUMENT_MODEL.md` §3):
//!
//! - `format_version` newer than [`SUPPORTED_FORMAT_VERSION`] → structured
//!   [`DocErrorKind::VersionTooNew`]; never guess forward.
//! - `format_version` older → apply the explicit migration chain; no
//!   registered migration → [`DocErrorKind::VersionUnsupported`]; never
//!   guess.
//! - Any structural problem → [`DocErrorKind::Malformed`] or
//!   [`DocErrorKind::InvalidDocument`] with context.
//!
//! Save validates before serializing, so a failed save never produces a
//! corrupt file and the in-memory document is never left half-saved.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::document::Document;
use crate::error::DocError;

/// The highest `format_version` this build can load natively. Bumped only
/// by schema changes; a bump beyond this requires a migration from the
/// previous version (registry below).
pub const SUPPORTED_FORMAT_VERSION: u32 = 1;

/// Kernel metadata embedded at save time (ADR-0004 decision 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KernelMeta {
    /// Geometry kernel family name (e.g. `truck`).
    pub name: String,
}

/// The on-disk envelope: version + provenance + document tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DocumentFile {
    /// Schema version of this file (must be `<= SUPPORTED_FORMAT_VERSION`
    /// to load, or migratable).
    pub format_version: u32,
    /// Application version that wrote the file (forensics, not a gate).
    pub app_version: String,
    /// Kernel family that produced the geometry at save time.
    pub kernel: KernelMeta,
    /// The document tree.
    pub document: Document,
}

/// Serializes a document to the `.fcad` JSON envelope.
///
/// `app_version` and `kernel_name` are recorded for forensics. The
/// document is validated first; an invalid document is never saved.
pub fn save(document: &Document, app_version: &str, kernel_name: &str) -> Result<String, DocError> {
    document.validate()?;
    let file = DocumentFile {
        format_version: SUPPORTED_FORMAT_VERSION,
        app_version: app_version.to_string(),
        kernel: KernelMeta {
            name: kernel_name.to_string(),
        },
        document: document.clone(),
    };
    serde_json::to_string_pretty(&file)
        .map_err(|e| DocError::internal(format!("failed to serialize document file: {e}")))
}

/// Deserializes and validates a `.fcad` JSON envelope.
///
/// Returns the document only if the whole file is structurally valid,
/// version-compatible (natively or via the migration chain), and violates
/// no invariant. On any failure the returned error is structured; the
/// caller never sees a partially loaded document.
pub fn load(json: &str) -> Result<Document, DocError> {
    let mut value: Value =
        serde_json::from_str(json).map_err(|e| DocError::json(e, "parsing document file"))?;

    let version = match value.get("format_version") {
        Some(Value::Number(n)) => n
            .as_u64()
            .ok_or_else(|| DocError::malformed("format_version must be a non-negative integer"))?,
        Some(_) => {
            return Err(DocError::malformed(
                "format_version must be a non-negative integer",
            ))
        }
        None => {
            return Err(DocError::malformed(
                "document file has no format_version field",
            ))
        }
    };
    let version: u32 = u32::try_from(version)
        .map_err(|_| DocError::malformed("format_version out of supported range"))?;

    if version > SUPPORTED_FORMAT_VERSION {
        return Err(DocError::version_too_new(format!(
            "document format_version {version} is newer than supported \
             version {SUPPORTED_FORMAT_VERSION}; update ForgeCAD or reject the file"
        )));
    }
    if version < SUPPORTED_FORMAT_VERSION {
        value = migrate_value(value, version, MIGRATIONS)?;
    }

    let file: DocumentFile = serde_json::from_value(value)
        .map_err(|e| DocError::json(e, "parsing document envelope"))?;
    file.document.validate()?;
    Ok(file.document)
}

/// A migration transforms a file envelope from schema version `from` to
/// `from + 1`. Migrations are explicit functions; the loader never guesses
/// (`DOCUMENT_MODEL.md` §3).
pub type Migration = fn(Value) -> Result<Value, DocError>;

/// The registered migration chain, keyed by source version. Empty for
/// version 1 (the first format): there is nothing older to migrate from.
///
/// Adding a migration for version N means: append `(N, migrate_n_to_n_plus_1)`
/// and bump [`SUPPORTED_FORMAT_VERSION`]. Files at version N then load by
/// migrating up the chain.
pub const MIGRATIONS: &[(u32, Migration)] = &[];

/// Applies the migration chain from `from` up to [`SUPPORTED_FORMAT_VERSION`].
///
/// Pure function over the registry so the mechanism is testable with
/// synthetic migrations; production code passes [`MIGRATIONS`].
pub fn migrate_value(
    value: Value,
    from: u32,
    migrations: &[(u32, Migration)],
) -> Result<Value, DocError> {
    let mut current = value;
    let mut version = from;
    while version < SUPPORTED_FORMAT_VERSION {
        let (_, migrate) = migrations
            .iter()
            .find(|(v, _)| *v == version)
            .ok_or_else(|| {
                DocError::version_unsupported(format!(
                    "no migration registered for format_version {version} \
                     (supported: {SUPPORTED_FORMAT_VERSION})"
                ))
            })?;
        current = migrate(current)?;
        version += 1;
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feature::BoxParameters;

    fn sample_document() -> Document {
        let mut doc = Document::new("Round Trip");
        let studio = doc.add_part_studio("Part Studio 1");
        let ps = doc.part_studio_mut(studio).unwrap();
        ps.add_box_feature(BoxParameters {
            size: [2.0, 3.0, 4.0],
            position: [1.0, 2.0, 3.0],
        })
        .unwrap();
        doc
    }

    #[test]
    fn save_produces_versioned_envelope() {
        let doc = sample_document();
        let json = save(&doc, "0.1.0", "truck").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["format_version"], 1);
        assert_eq!(value["app_version"], "0.1.0");
        assert_eq!(value["kernel"]["name"], "truck");
        assert!(value["document"]["part_studios"].is_array());
    }

    #[test]
    fn save_refuses_invalid_document() {
        let mut doc = sample_document();
        doc.part_studios[0].features[0].outputs[0] = crate::id::BodyId::new();
        assert!(save(&doc, "0.1.0", "truck").is_err());
    }

    #[test]
    fn newer_version_is_rejected_with_structured_error() {
        let doc = sample_document();
        let mut json: Value = serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
        json["format_version"] = serde_json::json!(999);
        let err = load(&json.to_string()).unwrap_err();
        assert_eq!(err.kind, crate::error::DocErrorKind::VersionTooNew);
        assert!(err.context.contains("999"));
    }

    #[test]
    fn missing_version_is_malformed() {
        let doc = sample_document();
        let mut json: Value = serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
        json.as_object_mut().unwrap().remove("format_version");
        let err = load(&json.to_string()).unwrap_err();
        assert_eq!(err.kind, crate::error::DocErrorKind::Malformed);
    }

    #[test]
    fn older_version_without_migration_is_rejected() {
        let doc = sample_document();
        let mut json: Value = serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
        json["format_version"] = serde_json::json!(0);
        let err = load(&json.to_string()).unwrap_err();
        assert_eq!(err.kind, crate::error::DocErrorKind::VersionUnsupported);
    }

    #[test]
    fn migration_chain_mechanism_applies_registered_migrations() {
        // Synthetic registry proving the mechanism works: a fake "version
        // 0" file whose document field is renamed gets migrated to the
        // version-1 shape, then loads.
        let doc = sample_document();
        let mut json: Value = serde_json::from_str(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
        let obj = json.as_object_mut().unwrap();
        let doc_field = obj.remove("document").unwrap();
        obj.insert("doc".to_string(), doc_field);
        obj.insert("format_version".to_string(), serde_json::json!(0));
        obj.insert("app_version".to_string(), serde_json::json!("0.0.1"));
        obj.insert("kernel".to_string(), serde_json::json!({"name": "truck"}));

        fn migrate_0_to_1(value: Value) -> Result<Value, DocError> {
            let mut obj = value.as_object().unwrap().clone();
            let doc_field = obj
                .remove("doc")
                .ok_or_else(|| DocError::malformed("migration 0→1: missing doc field"))?;
            obj.insert("document".to_string(), doc_field);
            obj.insert("format_version".to_string(), serde_json::json!(1));
            Ok(Value::Object(obj))
        }

        let registry: &[(u32, Migration)] = &[(0, migrate_0_to_1)];
        let migrated = migrate_value(json.clone(), 0, registry).unwrap();
        assert_eq!(migrated["format_version"], 1);
        // The production loader rejects version 0 (no registry entry) ...
        assert!(load(&json.to_string()).is_err());
        // ... but the migrated value loads.
        let file: DocumentFile = serde_json::from_value(migrated).unwrap();
        assert_eq!(file.document.name, "Round Trip");
    }

    #[test]
    fn sketch_feature_round_trips_through_persistence() {
        use forge_sketch::{
            Constraint, ConstraintKind, CurvePoint, Entity, EntityKind, PointRef, Sketch,
            SketchPlane, SolverState,
        };
        let mut doc = Document::new("Sketch Round Trip");
        let studio = doc.add_part_studio("Part Studio 1");

        // A grounded point + a circle driven to radius 7 by a dimension.
        let mut sketch = Sketch::new(SketchPlane::Top);
        let o = Entity::new(EntityKind::Point { x: 0.0, y: 0.0 }, false);
        let c = Entity::new(
            EntityKind::Circle {
                cx: 0.0,
                cy: 0.0,
                r: 1.0,
            },
            false,
        );
        let (oid, cid) = (o.id, c.id);
        sketch.add_entity(o).unwrap();
        sketch.add_entity(c).unwrap();
        sketch
            .add_constraint(Constraint::new(ConstraintKind::Fixed { entity: oid }))
            .unwrap();
        sketch
            .add_constraint(Constraint::new(ConstraintKind::Coincident {
                a: PointRef::new(cid, CurvePoint::Center),
                b: PointRef::new(oid, CurvePoint::Start),
            }))
            .unwrap();
        sketch
            .add_constraint(Constraint::new(ConstraintKind::Radius {
                entity: cid,
                value: 7.0,
            }))
            .unwrap();
        assert_eq!(sketch.solve().unwrap().state, SolverState::Solved);

        let ps = doc.part_studio_mut(studio).unwrap();
        ps.add_sketch_feature(sketch);
        ps.add_box_feature(BoxParameters {
            size: [1.0, 2.0, 3.0],
            position: [0.0; 3],
        })
        .unwrap();

        let loaded = load(&save(&doc, "0.1.0", "truck").unwrap()).unwrap();
        assert_eq!(
            doc, loaded,
            "a document with a sketch feature must round-trip exactly"
        );

        // The *solved* geometry (radius 7, not the initial 1) persisted —
        // geometry is derived, but the solved values are what get stored.
        let crate::feature::FeatureKind::Sketch(ls) = &loaded.part_studios[0].features[0].kind
        else {
            panic!("expected a sketch feature first");
        };
        let r = ls.entities.iter().find_map(|e| match e.kind {
            EntityKind::Circle { r, .. } => Some(r),
            _ => None,
        });
        assert!(
            (r.unwrap() - 7.0).abs() < 1e-9,
            "solved radius must persist, got {r:?}"
        );
    }
}
