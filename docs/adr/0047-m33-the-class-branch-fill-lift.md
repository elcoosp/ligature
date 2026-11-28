# ADR-0047: M33 — the class lift for branch-fill content

- Status: accepted (M33)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The M31 report's carried gap, after M32's attribute lift
(ADR-0046 §3's redrawn boundary): class binds in branch-fill content kept
the precise fail-closed denial. A fill for an outlet inside the CHILD's own
branches admitted its statics, text binds (M31) and attribute binds (M32),
but a dynamic class (`class={cls()}` / `:class="cls"`) kept the denial —
"each is its own admission lift". The constraint that shapes every lift in
this family is unchanged (ADR-0024 §4): the parent evaluates its own bind
and the RESULT crosses the boundary as data through the props channel.

## Decision

### 1. No new delivered kind: class names are strings

The delivered family is untouched. A class bind's value is a string — the
name the host applies — and `FillVal::Str` already carries it. The lift is
admission + spelling only: the class bind rides the exact M31 values
channel the text binds ride, which is why the class lift is the cheapest
of the M31 bullet's kinds (the attribute lift needed `Num`; the style
families need value kinds and const-table deliveries of their own).

### 2. One walk, one more arm

[`fill_deliver_binds`] (ADR-0046's generalized walk) collects
`DynamicKind::Class` alongside text and attribute dynamics. The prop-pass
arm delivers the evaluated name in walk order — through the §7.6 pre-clone
discipline (a string literal interns, a state read clones — the delivery
must not move out of the reaction surface). The generated callback grows
one application arm: `f.set_class(h, hole, Some(s))` through the fill
accessor, the same spelling the class run arm writes. The value tick is
untouched: the mirrors arrive, each arm applies its value by position.

### 3. The boundary moves once more

`subtree_binds_only` admits text binds, dynamic attributes and dynamic
classes. Events, refs and style binds keep one precise denial, redrawn
("… parent-authored events, refs and style binds keep the fail-closed
denial"): style binds (the `StyleProp`/`Style` families) write
`set_style`/`set_style_dyn` against const-layout tables — their delivery
spelling is its own protocol. Zero runtime behavior changed for shapes the
boundary still denies.

### 4. Byte-stability holds

Every pre-existing gen module stayed byte-identical through `lig fixtures
gen` (D-8): the walk yields the same layout for text/attribute-only fills,
the class arms only exist for fills that carry class binds, and a unit
without branch outlets emits none of it. The M32 attribute fixture's
generated code is unchanged.

## Consequences

- The `branch-fill-class` fixture (45 × 2 legs now) pins the shape: the
  class-carrying fill, the delivered-`Str` prop-pass arm, the `set_class`
  application arm, and the value tick; `lig fixtures verify` matches the
  committed canonical IR on both legs.
- The demo (`class_branch_fill_delivers_and_reapplies_the_delivered_name`)
  and the `branch_fill_class` walkthrough pin the runtime story: build-time
  mount + initial delivery, re-delivery without a flip (0 rebuilds), the
  child-driven branch cycle re-applying the CURRENT mirrors synchronously,
  and the untouched twin.
- The budget ledger grows the `codegen_branch_fill_class` row (38 rows),
  all enforced in release.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), style binds in branch-fill
  content (its own lift), per-item⁴ lists (the depth-N generalization
  stays unstarted), state-reading per-item conditions/binds and sources
  (the state→per-item fan-out), `lig-taffy-profile` parked, `cargo vet`
  deferred.
