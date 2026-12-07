//! Property tests for the sketch solver (`PHASE_2.md` AC-2.4,
//! `SKETCH_SOLVER.md` §6): random small systems must never produce NaN/Inf,
//! the report must be internally consistent, solving must be deterministic,
//! and contradictory systems must always be reported as failures — never
//! silently presented as solved geometry.
//!
//! The generator is deterministic (fixed-seed splitmix64) so any failure is
//! reproducible.

use forge_sketch::{
    Constraint, ConstraintKind, CurvePoint, Entity, EntityId, EntityKind, PointRef, Sketch,
    SketchPlane, SolveReport, SolverOptions, SolverState,
};

/// Deterministic splitmix64 PRNG (no external deps; reproducible streams).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform float in `[lo, hi)`.
    fn float(&mut self, lo: f64, hi: f64) -> f64 {
        let u = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
        lo + (hi - lo) * u
    }

    /// Uniform usize in `[0, n)`; returns 0 when `n == 0`.
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() as usize) % n
        }
    }
}

const TAU: f64 = std::f64::consts::TAU;

/// A random entity that passes `EntityKind::validate` by construction.
fn gen_entity(rng: &mut Rng) -> Entity {
    let construction = rng.below(4) == 0; // ~25% construction geometry
    match rng.below(4) {
        0 => Entity::new(
            EntityKind::Point {
                x: rng.float(-10.0, 10.0),
                y: rng.float(-10.0, 10.0),
            },
            construction,
        ),
        1 => {
            // Non-degenerate line: random origin + (length, angle).
            let x1 = rng.float(-10.0, 10.0);
            let y1 = rng.float(-10.0, 10.0);
            let len = rng.float(0.5, 8.0);
            let ang = rng.float(0.0, TAU);
            Entity::new(
                EntityKind::Line {
                    x1,
                    y1,
                    x2: x1 + len * ang.cos(),
                    y2: y1 + len * ang.sin(),
                },
                construction,
            )
        }
        2 => Entity::new(
            EntityKind::Circle {
                cx: rng.float(-10.0, 10.0),
                cy: rng.float(-10.0, 10.0),
                r: rng.float(0.5, 5.0),
            },
            construction,
        ),
        _ => {
            let start = rng.float(0.0, TAU);
            let sweep = rng.float(0.1, std::f64::consts::PI);
            Entity::new(
                EntityKind::Arc {
                    cx: rng.float(-10.0, 10.0),
                    cy: rng.float(-10.0, 10.0),
                    r: rng.float(0.5, 5.0),
                    start,
                    end: start + sweep,
                },
                construction,
            )
        }
    }
}

/// The [`CurvePoint`]s that resolve for a given entity kind.
fn valid_curve_points(kind: &EntityKind) -> &'static [CurvePoint] {
    match kind {
        EntityKind::Point { .. } => &[CurvePoint::Start],
        EntityKind::Line { .. } => &[CurvePoint::Start, CurvePoint::End, CurvePoint::Mid],
        EntityKind::Circle { .. } => &[CurvePoint::Center],
        EntityKind::Arc { .. } => &[
            CurvePoint::Center,
            CurvePoint::Start,
            CurvePoint::End,
            CurvePoint::Mid,
        ],
    }
}

/// A random *valid* [`PointRef`] (resolvable against its entity), if any.
fn random_point_ref(rng: &mut Rng, s: &Sketch) -> Option<PointRef> {
    if s.entities.is_empty() {
        return None;
    }
    let e = &s.entities[rng.below(s.entities.len())];
    let cps = valid_curve_points(&e.kind);
    Some(PointRef::new(e.id, cps[rng.below(cps.len())]))
}

fn pick_id(rng: &mut Rng, ids: &[EntityId]) -> Option<EntityId> {
    if ids.is_empty() {
        None
    } else {
        Some(ids[rng.below(ids.len())])
    }
}

fn is_line(k: &EntityKind) -> bool {
    matches!(k, EntityKind::Line { .. })
}
fn is_curve(k: &EntityKind) -> bool {
    matches!(k, EntityKind::Circle { .. } | EntityKind::Arc { .. })
}

/// Adds one random constraint, best-effort: incompatible references are
/// rejected by `add_constraint` and simply skipped.
fn add_random_constraint(rng: &mut Rng, s: &mut Sketch) {
    let lines: Vec<EntityId> = s
        .entities
        .iter()
        .filter(|e| is_line(&e.kind))
        .map(|e| e.id)
        .collect();
    let curves: Vec<EntityId> = s
        .entities
        .iter()
        .filter(|e| is_curve(&e.kind))
        .map(|e| e.id)
        .collect();
    let mut curves_and_lines = curves.clone();
    curves_and_lines.extend_from_slice(&lines);

    // Draw all random references first (immutable borrows of `s` end here),
    // then mutate.
    let p1 = random_point_ref(rng, s);
    let p2 = random_point_ref(rng, s);
    let l1 = pick_id(rng, &lines);
    let l2 = pick_id(rng, &lines);
    let c1 = pick_id(rng, &curves);
    let c2 = pick_id(rng, &curves);
    let cl = pick_id(rng, &curves_and_lines);
    let v_pos = rng.float(0.5, 15.0);
    let v_any = rng.float(-10.0, 10.0);
    let v_ang = rng.float(-TAU, TAU);
    let kind_idx = rng.below(16);

    let kind = match kind_idx {
        0 => p1.and_then(|a| p2.map(|b| ConstraintKind::Coincident { a, b })),
        1 => p1.and_then(|a| p2.map(|b| ConstraintKind::Distance { a, b, value: v_pos })),
        2 => l1.map(|line| ConstraintKind::Horizontal { line }),
        3 => l1.map(|line| ConstraintKind::Vertical { line }),
        4 => l1.and_then(|a| l2.map(|b| ConstraintKind::Parallel { a, b })),
        5 => l1.and_then(|a| l2.map(|b| ConstraintKind::Perpendicular { a, b })),
        6 => c1.map(|entity| ConstraintKind::Radius {
            entity,
            value: v_pos,
        }),
        7 => c1.map(|entity| ConstraintKind::Diameter {
            entity,
            value: v_pos,
        }),
        8 => l1.and_then(|a| l2.map(|b| ConstraintKind::Equal { a, b })),
        9 => c1.and_then(|a| c2.map(|b| ConstraintKind::Concentric { a, b })),
        10 => l1.and_then(|a| c1.map(|b| ConstraintKind::Tangent { a, b })),
        11 => p1.and_then(|point| cl.map(|curve| ConstraintKind::PointOnCurve { point, curve })),
        12 => l1.and_then(|a| l2.map(|b| ConstraintKind::Angle { a, b, value: v_ang })),
        13 => p1.and_then(|a| p2.map(|b| ConstraintKind::DistanceX { a, b, value: v_any })),
        14 => p1.and_then(|a| p2.map(|b| ConstraintKind::DistanceY { a, b, value: v_any })),
        15 => p1.and_then(|point| l1.map(|line| ConstraintKind::Midpoint { point, line })),
        _ => None,
    };

    if let Some(kind) = kind {
        let _ = s.add_constraint(Constraint::new(kind));
    }
}

/// Builds a random but structurally valid sketch.
fn random_sketch(rng: &mut Rng) -> Sketch {
    let mut s = Sketch::new(SketchPlane::Top);
    let n = 1 + rng.below(5); // 1..=5 entities
    for _ in 0..n {
        let _ = s.add_entity(gen_entity(rng));
    }
    // Ground a random subset (best-effort; duplicate Fixed is rejected).
    let n_ground = rng.below(3);
    for _ in 0..n_ground {
        if let Some(e) = s.entities.get(rng.below(s.entities.len())) {
            let id = e.id;
            let _ = s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: id }));
        }
    }
    let n_con = rng.below(6); // 0..=5 constraints
    for _ in 0..n_con {
        add_random_constraint(rng, &mut s);
    }
    s
}

/// True when every parameter of every entity is finite.
fn geometry_is_finite(s: &Sketch) -> bool {
    s.entities.iter().all(|e| {
        let n = e.kind.param_count();
        let mut buf = vec![0.0f64; n];
        e.kind.write_params(&mut buf);
        buf.iter().all(|v| v.is_finite())
    })
}

/// Asserts the report's internal invariants (state ↔ DOF ↔ convergence, and
/// the rank identity `variables − dof == equations − redundant`).
fn assert_report_invariants(report: &SolveReport, tol: f64) {
    // State ↔ DOF consistency.
    match report.state {
        SolverState::Solved => assert_eq!(report.dof, 0, "Solved must have dof 0"),
        SolverState::UnderConstrained(n) => {
            assert_eq!(report.dof, n, "UnderConstrained(n) must report dof == n")
        }
        SolverState::OverConstrained => {
            assert!(
                !report.state.is_geometry_valid(),
                "OverConstrained must not present valid geometry"
            );
        }
        SolverState::FailedToConverge => {}
    }

    // Geometry validity must exactly match convergence (max residual ≤ tol).
    assert_eq!(
        report.state.is_geometry_valid(),
        report.max_residual <= tol,
        "geometry validity must match convergence: state={:?} max_residual={}",
        report.state,
        report.max_residual
    );

    // Rank identity: both sides equal rank(J).
    assert_eq!(
        report.variables.saturating_sub(report.dof),
        report.equations.saturating_sub(report.redundant),
        "rank identity violated: vars={} dof={} eqs={} redundant={}",
        report.variables,
        report.dof,
        report.equations,
        report.redundant
    );

    // No non-finite values may escape in the report.
    assert!(
        report.max_residual.is_finite(),
        "max_residual must be finite"
    );
    assert!(report.iterations <= SolverOptions::default().max_iterations);
}

/// AC-2.4 / §6: random small systems never produce NaN/Inf, and the report
/// is internally consistent.
#[test]
fn property_no_nan_inf_and_consistent_report() {
    let tol = SolverOptions::default().tol_residual;
    let mut rng = Rng::new(0x5EED_DA7A);
    for case in 0..400 {
        let mut s = random_sketch(&mut rng);
        let report = s
            .solve()
            .unwrap_or_else(|e| panic!("case {case}: solve must succeed on a valid sketch: {e}"));
        assert!(
            geometry_is_finite(&s),
            "case {case}: solver emitted non-finite geometry"
        );
        assert_report_invariants(&report, tol);
    }
}

/// Solving must be deterministic: identical input ⇒ identical output geometry
/// and identical report (ADR-0004 "geometry derived, never stored").
#[test]
fn property_solve_is_deterministic() {
    let mut rng = Rng::new(0xDEADBEEF);
    for case in 0..200 {
        let s = random_sketch(&mut rng);
        let mut a = s.clone();
        let mut b = s.clone();
        let ra = a.solve().expect("solve a");
        let rb = b.solve().expect("solve b");
        assert_eq!(ra, rb, "case {case}: reports differ for identical input");
        assert_eq!(
            a, b,
            "case {case}: solved geometry differs for identical input"
        );
    }
}

/// §6: "over-constrained systems always report failure, never partial
/// silence." Constructed contradictions must never be reported as solved.
#[test]
fn property_contradictory_systems_are_reported() {
    let tol = SolverOptions::default().tol_residual;

    // (1) Two grounded points forced to two different distances.
    let mut s = Sketch::new(SketchPlane::Top);
    let a = Entity::new(EntityKind::Point { x: 0.0, y: 0.0 }, false);
    let b = Entity::new(EntityKind::Point { x: 5.0, y: 0.0 }, false);
    let (aid, bid) = (a.id, b.id);
    s.add_entity(a).unwrap();
    s.add_entity(b).unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: aid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: bid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Distance {
        a: PointRef::new(aid, CurvePoint::Start),
        b: PointRef::new(bid, CurvePoint::Start),
        value: 5.0,
    }))
    .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Distance {
        a: PointRef::new(aid, CurvePoint::Start),
        b: PointRef::new(bid, CurvePoint::Start),
        value: 10.0,
    }))
    .unwrap();
    let r = s.solve().unwrap();
    assert!(
        matches!(
            r.state,
            SolverState::OverConstrained | SolverState::FailedToConverge
        ),
        "contradictory distances must fail, got {:?}",
        r.state
    );
    assert!(!r.state.is_geometry_valid());
    assert_report_invariants(&r, tol);

    // (2) A grounded line forced both horizontal and vertical (non-degenerate).
    let mut s = Sketch::new(SketchPlane::Top);
    let l = Entity::new(
        EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 3.0,
            y2: 2.0,
        },
        false,
    );
    let lid = l.id;
    s.add_entity(l).unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: lid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Horizontal { line: lid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Vertical { line: lid }))
        .unwrap();
    let r = s.solve().unwrap();
    assert!(
        matches!(
            r.state,
            SolverState::OverConstrained | SolverState::FailedToConverge
        ),
        "grounded line cannot be both H and V, got {:?}",
        r.state
    );
    assert!(!r.state.is_geometry_valid());

    // (3) A grounded circle forced to two different radii.
    let mut s = Sketch::new(SketchPlane::Top);
    let c = Entity::new(
        EntityKind::Circle {
            cx: 0.0,
            cy: 0.0,
            r: 3.0,
        },
        false,
    );
    let cid = c.id;
    s.add_entity(c).unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: cid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Radius {
        entity: cid,
        value: 3.0,
    }))
    .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Radius {
        entity: cid,
        value: 7.0,
    }))
    .unwrap();
    let r = s.solve().unwrap();
    assert!(
        matches!(
            r.state,
            SolverState::OverConstrained | SolverState::FailedToConverge
        ),
        "circle cannot have two radii, got {:?}",
        r.state
    );
    assert!(!r.state.is_geometry_valid());
}

/// A redundant-but-consistent system must still solve (dof 0) and surface the
/// redundancy — it is over-determined, not contradictory (ADR-0006).
#[test]
fn property_redundant_but_consistent_solves() {
    // A free line pinned by a grounded point, a horizontal projection, and a
    // horizontal constraint. `DistanceY == 0` duplicates `Horizontal`, giving
    // one redundant but consistent equation. The line is fully determined.
    let mut s = Sketch::new(SketchPlane::Top);
    let o = Entity::new(EntityKind::Point { x: 0.0, y: 0.0 }, false);
    let l = Entity::new(
        EntityKind::Line {
            x1: 1.0,
            y1: 1.0,
            x2: 5.0,
            y2: 5.0,
        },
        false,
    );
    let (oid, lid) = (o.id, l.id);
    s.add_entity(o).unwrap();
    s.add_entity(l).unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Fixed { entity: oid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Coincident {
        a: PointRef::new(lid, CurvePoint::Start),
        b: PointRef::new(oid, CurvePoint::Start),
    }))
    .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::DistanceX {
        a: PointRef::new(lid, CurvePoint::Start),
        b: PointRef::new(lid, CurvePoint::End),
        value: 10.0,
    }))
    .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::Horizontal { line: lid }))
        .unwrap();
    s.add_constraint(Constraint::new(ConstraintKind::DistanceY {
        a: PointRef::new(lid, CurvePoint::Start),
        b: PointRef::new(lid, CurvePoint::End),
        value: 0.0,
    }))
    .unwrap();

    let r = s.solve().unwrap();
    // Free line (4 vars) fully determined by 4 independent equations; the 5th
    // (DistanceY) is redundant. Converged + dof 0 ⇒ Solved, redundancy surfaced.
    assert_eq!(
        r.state,
        SolverState::Solved,
        "diagnostics: {:?}",
        r.diagnostics
    );
    assert_eq!(r.dof, 0);
    assert!(
        r.redundant >= 1,
        "DistanceY duplicates Horizontal: must be redundant"
    );
    assert!(
        r.diagnostics.iter().any(|d| d.contains("redundant")),
        "redundancy must be surfaced in diagnostics"
    );
    assert!(r.state.is_geometry_valid());
    // The line is driven to (0,0)–(10,0).
    match s.entity(lid).unwrap().kind {
        EntityKind::Line { x1, y1, x2, y2 } => {
            assert!(
                (x1 - 0.0).abs() < 1e-6 && (y1 - 0.0).abs() < 1e-6,
                "start at origin, got ({x1},{y1})"
            );
            assert!(
                (x2 - 10.0).abs() < 1e-6 && (y2 - 0.0).abs() < 1e-6,
                "end at (10,0), got ({x2},{y2})"
            );
        }
        ref k => panic!("expected line, got {k:?}"),
    }
}
