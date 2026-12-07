//! Sketch geometry entities.
//!
//! Entities are the solver's variables. Each carries a stable
//! [`EntityId`], a well-defined parameter vector, and a construction flag
//! (`SKETCH_SOLVER.md` §2). The geometry model distinguishes:
//!
//! - **normal** sketch geometry (`construction == false`) — consumed by
//!   Phase 3 features (e.g. extrusion profiles),
//! - **construction** geometry (`construction == true`) — auxiliary
//!   scaffolding (reference lines, centerlines); never consumed by
//!   features,
//! - **fixed/grounded** geometry — an entity pinned by a
//!   [`ConstraintKind::Fixed`](crate::constraints::ConstraintKind::Fixed)
//!   constraint; its parameters leave the solver's variable set entirely
//!   (it can never move),
//! - solver-controlled geometry — every non-fixed entity; the solver moves
//!   its parameters to satisfy the constraint system.
//!
//! Parameter layout (the solver's variable order per entity):
//!
//! | Kind   | parameters                    | count |
//! |---|---|---|
//! | Point  | `[x, y]`                      | 2 |
//! | Line   | `[x1, y1, x2, y2]`            | 4 |
//! | Circle | `[cx, cy, r]`                 | 3 |
//! | Arc    | `[cx, cy, r, start, end]`     | 5 |
//!
//! Angles are radians; an arc sweeps counter-clockwise from `start` to
//! `end` (mod 2π). Units are millimeters throughout.

use serde::{Deserialize, Serialize};

use crate::id::EntityId;

/// Maximum parameter count across all entity kinds (Arc = 5).
pub const MAX_PARAMS: usize = 5;

/// A sketch entity with a stable identifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    /// Stable identifier; never reused or renumbered.
    pub id: EntityId,
    /// The geometric primitive and its parameters (mm, radians).
    pub kind: EntityKind,
    /// Construction geometry is auxiliary scaffolding: it participates in
    /// solving but is never consumed by downstream features.
    pub construction: bool,
}

impl Entity {
    /// Creates an entity with a fresh identifier.
    pub fn new(kind: EntityKind, construction: bool) -> Self {
        Self {
            id: EntityId::new(),
            kind,
            construction,
        }
    }

    /// Number of solver parameters this entity contributes.
    pub fn param_count(&self) -> usize {
        self.kind.param_count()
    }

    /// Validates the entity's parameters (finite, positive radii,
    /// non-degenerate lines, sane arcs).
    pub fn validate(&self) -> Result<(), crate::error::SketchError> {
        self.kind.validate()
    }
}

/// The geometric primitive of an [`Entity`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EntityKind {
    /// A standalone point (2 DOF). Useful as an anchor and for
    /// point-based constraints.
    Point {
        /// X coordinate (mm).
        x: f64,
        /// Y coordinate (mm).
        y: f64,
    },
    /// A line segment from `(x1, y1)` to `(x2, y2)` (4 DOF).
    Line {
        /// Start X (mm).
        x1: f64,
        /// Start Y (mm).
        y1: f64,
        /// End X (mm).
        x2: f64,
        /// End Y (mm).
        y2: f64,
    },
    /// A full circle centered at `(cx, cy)` with radius `r` (3 DOF).
    Circle {
        /// Center X (mm).
        cx: f64,
        /// Center Y (mm).
        cy: f64,
        /// Radius (mm), strictly positive.
        r: f64,
    },
    /// An arc centered at `(cx, cy)` with radius `r`, sweeping
    /// counter-clockwise from `start` to `end` (5 DOF). Angles in radians.
    Arc {
        /// Center X (mm).
        cx: f64,
        /// Center Y (mm).
        cy: f64,
        /// Radius (mm), strictly positive.
        r: f64,
        /// Start angle (radians).
        start: f64,
        /// End angle (radians); `end > start` and `end - start <= 2π`.
        end: f64,
    },
}

impl EntityKind {
    /// Number of solver parameters (see the module table).
    pub fn param_count(&self) -> usize {
        match self {
            EntityKind::Point { .. } => 2,
            EntityKind::Line { .. } => 4,
            EntityKind::Circle { .. } => 3,
            EntityKind::Arc { .. } => 5,
        }
    }

    /// Writes the entity's parameters into `out` (which must be at least
    /// [`param_count`](Self::param_count) long), in variable order.
    pub fn write_params(&self, out: &mut [f64]) {
        match (self, out) {
            (EntityKind::Point { x, y }, o) => {
                o[0] = *x;
                o[1] = *y;
            }
            (EntityKind::Line { x1, y1, x2, y2 }, o) => {
                o[0] = *x1;
                o[1] = *y1;
                o[2] = *x2;
                o[3] = *y2;
            }
            (EntityKind::Circle { cx, cy, r }, o) => {
                o[0] = *cx;
                o[1] = *cy;
                o[2] = *r;
            }
            (
                EntityKind::Arc {
                    cx,
                    cy,
                    r,
                    start,
                    end,
                },
                o,
            ) => {
                o[0] = *cx;
                o[1] = *cy;
                o[2] = *r;
                o[3] = *start;
                o[4] = *end;
            }
        }
    }

    /// Reads parameters from `inp` (in variable order) and returns the
    /// reconstructed kind. Panics if `inp` is shorter than
    /// [`param_count`](Self::param_count) — callers build buffers from
    /// [`param_count`](Self::param_count) itself.
    pub fn read_params(&self, inp: &[f64]) -> Self {
        match self {
            EntityKind::Point { .. } => EntityKind::Point {
                x: inp[0],
                y: inp[1],
            },
            EntityKind::Line { .. } => EntityKind::Line {
                x1: inp[0],
                y1: inp[1],
                x2: inp[2],
                y2: inp[3],
            },
            EntityKind::Circle { .. } => EntityKind::Circle {
                cx: inp[0],
                cy: inp[1],
                r: inp[2],
            },
            EntityKind::Arc { .. } => EntityKind::Arc {
                cx: inp[0],
                cy: inp[1],
                r: inp[2],
                start: inp[3],
                end: inp[4],
            },
        }
    }

    /// The arc/circle center, if this kind has one.
    pub fn center(&self) -> Option<[f64; 2]> {
        match self {
            EntityKind::Circle { cx, cy, .. } => Some([*cx, *cy]),
            EntityKind::Arc { cx, cy, .. } => Some([*cx, *cy]),
            _ => None,
        }
    }

    /// The radius, if this kind has one.
    pub fn radius(&self) -> Option<f64> {
        match self {
            EntityKind::Circle { r, .. } => Some(*r),
            EntityKind::Arc { r, .. } => Some(*r),
            _ => None,
        }
    }

    /// Validates: all parameters finite; radii strictly positive; lines
    /// non-degenerate; arcs sweep in `(0, 2π]`.
    pub fn validate(&self) -> Result<(), crate::error::SketchError> {
        let bad = |what: &str| {
            crate::error::SketchError::invalid_input(format!(
                "entity parameter {what} must be finite"
            ))
        };
        match self {
            EntityKind::Point { x, y } => {
                if !x.is_finite() {
                    return Err(bad("x"));
                }
                if !y.is_finite() {
                    return Err(bad("y"));
                }
            }
            EntityKind::Line { x1, y1, x2, y2 } => {
                for (name, v) in [("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)] {
                    if !v.is_finite() {
                        return Err(bad(name));
                    }
                }
                let len = crate::math::dist([*x1, *y1], [*x2, *y2]);
                if len <= crate::math::MIN_FEATURE {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "line is degenerate (length {len} ≤ {})",
                        crate::math::MIN_FEATURE
                    )));
                }
            }
            EntityKind::Circle { cx, cy, r } => {
                if !cx.is_finite() || !cy.is_finite() {
                    return Err(bad("center"));
                }
                if !r.is_finite() || *r <= 0.0 {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "circle radius must be positive and finite, got {r}"
                    )));
                }
            }
            EntityKind::Arc {
                cx,
                cy,
                r,
                start,
                end,
            } => {
                if !cx.is_finite() || !cy.is_finite() || !start.is_finite() || !end.is_finite() {
                    return Err(bad("arc parameters"));
                }
                if !r.is_finite() || *r <= 0.0 {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "arc radius must be positive and finite, got {r}"
                    )));
                }
                let sweep = end - start;
                if !(sweep > 0.0 && sweep <= std::f64::consts::TAU + 1e-12) {
                    return Err(crate::error::SketchError::invalid_input(format!(
                        "arc sweep must be in (0, 2π], got start={start} end={end}"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Which reference point of an entity a [`PointRef`] designates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CurvePoint {
    /// Line/arc start (the point entity's own position).
    Start,
    /// Line/arc end.
    End,
    /// Line midpoint; arc point at half sweep.
    Mid,
    /// Circle/arc center.
    Center,
}

/// A reference to a specific point of a sketch entity (an endpoint,
/// midpoint, or center). Constraint endpoints are always stable
/// `(entity, CurvePoint)` pairs — never indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PointRef {
    /// The referenced entity.
    pub entity: EntityId,
    /// Which reference point of that entity.
    pub which: CurvePoint,
}

impl PointRef {
    /// Creates a point reference.
    pub fn new(entity: EntityId, which: CurvePoint) -> Self {
        Self { entity, which }
    }
}

/// Resolves a [`PointRef`] against an entity kind's parameters, returning
/// the 2D point (mm). Returns `None` for invalid combinations (e.g.
/// `Center` on a line, `Start` on a circle, anything but `Start` on a
/// point entity).
pub fn resolve_point_ref(kind: &EntityKind, p: &PointRef) -> Option<[f64; 2]> {
    match (&kind, p.which) {
        (EntityKind::Point { x, y }, CurvePoint::Start) => Some([*x, *y]),
        (EntityKind::Line { x1, y1, .. }, CurvePoint::Start) => Some([*x1, *y1]),
        (EntityKind::Line { x2, y2, .. }, CurvePoint::End) => Some([*x2, *y2]),
        (EntityKind::Line { x1, y1, x2, y2 }, CurvePoint::Mid) => {
            Some([(*x1 + *x2) / 2.0, (*y1 + *y2) / 2.0])
        }
        (EntityKind::Circle { cx, cy, .. }, CurvePoint::Center) => Some([*cx, *cy]),
        (EntityKind::Arc { cx, cy, .. }, CurvePoint::Center) => Some([*cx, *cy]),
        (
            EntityKind::Arc {
                cx, cy, r, start, ..
            },
            CurvePoint::Start,
        ) => Some([cx + r * start.cos(), cy + r * start.sin()]),
        (EntityKind::Arc { cx, cy, r, end, .. }, CurvePoint::End) => {
            Some([cx + r * end.cos(), cy + r * end.sin()])
        }
        (
            EntityKind::Arc {
                cx,
                cy,
                r,
                start,
                end,
            },
            CurvePoint::Mid,
        ) => {
            let mid = start + (end - start) / 2.0;
            Some([cx + r * mid.cos(), cy + r * mid.sin()])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn param_layouts_have_expected_counts() {
        assert_eq!(EntityKind::Point { x: 0.0, y: 0.0 }.param_count(), 2);
        assert_eq!(
            EntityKind::Line {
                x1: 0.0,
                y1: 0.0,
                x2: 1.0,
                y2: 1.0
            }
            .param_count(),
            4
        );
        assert_eq!(
            EntityKind::Circle {
                cx: 0.0,
                cy: 0.0,
                r: 1.0
            }
            .param_count(),
            3
        );
        assert_eq!(
            EntityKind::Arc {
                cx: 0.0,
                cy: 0.0,
                r: 1.0,
                start: 0.0,
                end: 1.0
            }
            .param_count(),
            5
        );
    }

    #[test]
    fn params_round_trip_through_write_read() {
        let kinds = [
            EntityKind::Point { x: 1.5, y: -2.5 },
            EntityKind::Line {
                x1: 1.0,
                y1: 2.0,
                x2: 3.0,
                y2: 4.0,
            },
            EntityKind::Circle {
                cx: 5.0,
                cy: 6.0,
                r: 7.0,
            },
            EntityKind::Arc {
                cx: 1.0,
                cy: 2.0,
                r: 3.0,
                start: 0.5,
                end: 2.5,
            },
        ];
        for kind in kinds {
            let mut buf = [0.0; MAX_PARAMS];
            kind.write_params(&mut buf);
            let back = kind.read_params(&buf);
            assert_eq!(back, kind);
        }
    }

    #[test]
    fn validation_rejects_bad_parameters() {
        assert!(EntityKind::Point {
            x: f64::NAN,
            y: 0.0
        }
        .validate()
        .is_err());
        assert!(EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 0.0,
            y2: 0.0
        }
        .validate()
        .is_err()); // degenerate
        assert!(EntityKind::Circle {
            cx: 0.0,
            cy: 0.0,
            r: -1.0
        }
        .validate()
        .is_err());
        assert!(EntityKind::Arc {
            cx: 0.0,
            cy: 0.0,
            r: 1.0,
            start: 2.0,
            end: 1.0
        }
        .validate()
        .is_err()); // sweep <= 0
        assert!(EntityKind::Point { x: 0.0, y: 0.0 }.validate().is_ok());
        assert!(EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 1.0,
            y2: 0.0
        }
        .validate()
        .is_ok());
    }

    #[test]
    fn point_ref_resolution_respects_entity_kinds() {
        let line = EntityKind::Line {
            x1: 0.0,
            y1: 0.0,
            x2: 4.0,
            y2: 6.0,
        };
        assert_eq!(
            resolve_point_ref(&line, &PointRef::new(EntityId::new(), CurvePoint::Mid)),
            Some([2.0, 3.0])
        );
        assert_eq!(
            resolve_point_ref(&line, &PointRef::new(EntityId::new(), CurvePoint::Center)),
            None
        ); // no center on a line
        let circle = EntityKind::Circle {
            cx: 1.0,
            cy: 2.0,
            r: 3.0,
        };
        assert_eq!(
            resolve_point_ref(&circle, &PointRef::new(EntityId::new(), CurvePoint::Center)),
            Some([1.0, 2.0])
        );
        assert_eq!(
            resolve_point_ref(&circle, &PointRef::new(EntityId::new(), CurvePoint::Start)),
            None
        ); // no endpoints on a circle
        let pt = EntityKind::Point { x: 7.0, y: 8.0 };
        assert_eq!(
            resolve_point_ref(&pt, &PointRef::new(EntityId::new(), CurvePoint::Start)),
            Some([7.0, 8.0])
        );
        assert_eq!(
            resolve_point_ref(&pt, &PointRef::new(EntityId::new(), CurvePoint::End)),
            None
        );
    }
}
