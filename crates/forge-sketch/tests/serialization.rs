//! Serialization round-trip tests for the sketch engine.
//!
//! The persisted document format is versioned (`ADR-0004`, `AGENTS.md` §4):
//! sketches must survive a JSON round-trip **exactly** — entities,
//! constraints, stable ids, plane, and solve reports — so a saved document
//! reloads with identical geometry and identity.

use forge_sketch::{
    Constraint, ConstraintKind, CurvePoint, Entity, EntityKind, PointRef, Sketch, SketchId,
    SketchPlane, SolveReport, SolverState,
};

/// Builds a sketch exercising every entity kind (incl. construction flags).
fn all_entity_kinds_sketch(plane: SketchPlane) -> Sketch {
    let mut s = Sketch::new(plane);
    let _ = s.add_entity(Entity::new(EntityKind::Point { x: 1.0, y: 2.0 }, false));
    let _ = s.add_entity(Entity::new(EntityKind::Point { x: -3.0, y: 4.5 }, true));
    let _ = s.add_entity(Entity::new(
        EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 10.0,
            y2: 0.0,
        },
        false,
    ));
    let _ = s.add_entity(Entity::new(
        EntityKind::Line {
            x1: -1.5,
            y1: 2.5,
            x2: 3.5,
            y2: 7.5,
        },
        true,
    ));
    let _ = s.add_entity(Entity::new(
        EntityKind::Circle {
            cx: 5.0,
            cy: -2.0,
            r: 3.25,
        },
        false,
    ));
    let _ = s.add_entity(Entity::new(
        EntityKind::Arc {
            cx: 0.0,
            cy: 0.0,
            r: 2.0,
            start: 0.25,
            end: 2.75,
        },
        false,
    ));
    s
}

/// Builds a sketch exercising every constraint kind. All references are
/// type-correct so each is accepted; the system need not be consistent
/// (this tests serialization, not solving).
fn all_constraint_kinds_sketch() -> Sketch {
    let mut s = Sketch::new(SketchPlane::Top);
    let p1 = Entity::new(EntityKind::Point { x: 0.0, y: 0.0 }, false);
    let p2 = Entity::new(EntityKind::Point { x: 4.0, y: 3.0 }, false);
    let l1 = Entity::new(
        EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 8.0,
            y2: 0.0,
        },
        false,
    );
    let l2 = Entity::new(
        EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 0.0,
            y2: 6.0,
        },
        false,
    );
    let c1 = Entity::new(
        EntityKind::Circle {
            cx: 2.0,
            cy: 2.0,
            r: 1.5,
        },
        false,
    );
    let a1 = Entity::new(
        EntityKind::Arc {
            cx: 2.0,
            cy: 2.0,
            r: 1.0,
            start: 0.0,
            end: 1.5,
        },
        false,
    );
    for e in [&p1, &p2, &l1, &l2, &c1, &a1] {
        s.add_entity(e.clone()).unwrap();
    }
    let (p1id, p2id, l1id, l2id, c1id, a1id) = (p1.id, p2.id, l1.id, l2.id, c1.id, a1.id);
    let pr = |id: forge_sketch::EntityId| PointRef::new(id, CurvePoint::Start);

    let kinds = [
        ConstraintKind::Fixed { entity: p1id },
        ConstraintKind::Coincident {
            a: pr(p2id),
            b: pr(l1id),
        },
        ConstraintKind::Distance {
            a: pr(p1id),
            b: pr(p2id),
            value: 5.0,
        },
        ConstraintKind::Horizontal { line: l1id },
        ConstraintKind::Vertical { line: l2id },
        ConstraintKind::Parallel { a: l1id, b: l2id },
        ConstraintKind::Perpendicular { a: l1id, b: l2id },
        ConstraintKind::Tangent { a: l1id, b: c1id },
        ConstraintKind::Equal { a: l1id, b: l2id },
        ConstraintKind::Concentric { a: c1id, b: a1id },
        ConstraintKind::Symmetric {
            p1: pr(p1id),
            p2: pr(p2id),
            mirror: l1id,
        },
        ConstraintKind::Midpoint {
            point: pr(p1id),
            line: l1id,
        },
        ConstraintKind::PointOnCurve {
            point: pr(p1id),
            curve: c1id,
        },
        ConstraintKind::Radius {
            entity: c1id,
            value: 3.0,
        },
        ConstraintKind::Diameter {
            entity: a1id,
            value: 4.0,
        },
        ConstraintKind::DistanceX {
            a: pr(p1id),
            b: pr(p2id),
            value: 2.0,
        },
        ConstraintKind::DistanceY {
            a: pr(p1id),
            b: pr(p2id),
            value: 1.0,
        },
        ConstraintKind::DistancePointLine {
            point: pr(p1id),
            line: l1id,
            value: 2.0,
        },
        ConstraintKind::Angle {
            a: l1id,
            b: l2id,
            value: std::f64::consts::FRAC_PI_2,
        },
    ];
    for kind in kinds {
        s.add_constraint(Constraint::new(kind)).unwrap();
    }
    s
}

fn round_trip<T>(value: &T) -> T
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    let json = serde_json::to_string(value).expect("serialize");
    serde_json::from_str(&json).expect("deserialize")
}

#[test]
fn empty_sketch_round_trips() {
    let s = Sketch::new(SketchPlane::Front);
    let back = round_trip(&s);
    assert_eq!(s, back);
    assert_eq!(s.id, back.id);
    assert!(back.entities.is_empty() && back.constraints.is_empty());
}

#[test]
fn all_entity_kinds_round_trip() {
    for plane in [SketchPlane::Top, SketchPlane::Front, SketchPlane::Right] {
        let s = all_entity_kinds_sketch(plane);
        let back = round_trip(&s);
        assert_eq!(s, back, "entity round-trip failed for plane {plane:?}");
        assert_eq!(back.plane, plane);
        assert_eq!(back.id, s.id);
        // Ids and construction flags survive.
        for (orig, got) in s.entities.iter().zip(back.entities.iter()) {
            assert_eq!(orig.id, got.id);
            assert_eq!(orig.construction, got.construction);
            assert_eq!(orig.kind, got.kind);
        }
    }
}

#[test]
fn all_constraint_kinds_round_trip() {
    let s = all_constraint_kinds_sketch();
    let back = round_trip(&s);
    assert_eq!(s, back, "constraint round-trip failed");
    assert_eq!(s.constraints.len(), back.constraints.len());
    for (orig, got) in s.constraints.iter().zip(back.constraints.iter()) {
        assert_eq!(orig.id, got.id);
        assert_eq!(orig.kind, got.kind);
    }
}

#[test]
fn plane_variants_round_trip() {
    for plane in [SketchPlane::Top, SketchPlane::Front, SketchPlane::Right] {
        let back: SketchPlane = round_trip(&plane);
        assert_eq!(plane, back);
    }
}

#[test]
fn solve_report_round_trips() {
    // A simple consistent, fully determined sketch → a Solved report.
    let mut s = Sketch::new(SketchPlane::Top);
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
    s.add_entity(o).unwrap();
    s.add_entity(c).unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: oid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Coincident {
        a: PointRef::new(cid, CurvePoint::Center),
        b: PointRef::new(oid, CurvePoint::Start),
    }))
    .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Radius {
        entity: cid,
        value: 7.0,
    }))
    .unwrap();
    let report = s.solve().unwrap();
    assert_eq!(report.state, SolverState::Solved);

    let back: SolveReport = round_trip(&report);
    assert_eq!(report, back, "solve report round-trip failed");
    assert_eq!(back.state, SolverState::Solved);
    assert_eq!(back.dof, report.dof);
    assert_eq!(back.redundant, report.redundant);
}

#[test]
fn serialization_is_stable() {
    // The same value serializes to byte-identical JSON (ids are fixed per
    // sketch), so persisted documents are reproducible.
    let s = all_constraint_kinds_sketch();
    let a = serde_json::to_string(&s).unwrap();
    let b = serde_json::to_string(&s).unwrap();
    assert_eq!(a, b, "serialization must be deterministic");
    // And a deserialized-then-reserialized sketch is unchanged.
    let back: Sketch = serde_json::from_str(&a).unwrap();
    let c = serde_json::to_string(&back).unwrap();
    assert_eq!(a, c);
}

#[test]
fn sketch_id_is_preserved_and_distinct() {
    let s1 = Sketch::new(SketchPlane::Top);
    let s2 = Sketch::new(SketchPlane::Top);
    assert_ne!(s1.id, s2.id, "sketch ids must be unique");
    let back: Sketch = round_trip(&s1);
    assert_eq!(s1.id, back.id);
    // SketchId is a transparent newtype; it serializes as the uuid itself.
    let json = serde_json::to_string(&s1.id).unwrap();
    assert!(
        json.starts_with('"') && json.ends_with('"'),
        "SketchId is a string: {json}"
    );
    let _: SketchId = serde_json::from_str(&json).unwrap();
}
