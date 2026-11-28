# ADR-0046: M32 — the attribute lift for branch-fill content

- Status: accepted (M32)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The M31 report's carried gap (ADR-0045 §3's boundary, redrawn but not
removed): "Attribute/class/style binds in branch-fill content keep the
denial (the `FillVal` family does not carry their kinds; each is its own
admission lift)." A fill for an outlet inside the CHILD's own branches
admitted its statics and — since M31 — its text binds, but an attribute
bind (`data-count={count()}` / `:data-count="count"`) kept the precise
fail-closed denial. The constraint that shaped the denial is the same one
ADR-0024 §4 recorded: the child cannot evaluate parent-authored binds or
reach parent instance state, so a bind only crosses when the parent
evaluates it and the RESULT crosses as data. M31 proved that channel for
text binds; the attribute family was named as its own lift, unstarted.

## Decision

### 1. The delivered family grows one kind: `FillVal::Num`

One runtime variant. [`FillVal`](lig_runtime::FillVal) grows
`Num(f64)` — the evaluated attribute bind, delivered as the host's
[`AttrVal::Num`](lig_runtime::host::AttrVal::Num) spelling, the same numeric
kind the element-attribute run arm already writes. Attribute binds whose
expression is string-valued deliver through the existing `Str` variant. The
variant set stays minimal because the DELIVERED SLICE carries values only:
the attribute KEY never crosses the channel — both sides derive it from the
one `BranchOutlet`-anchored walk, so the delivery vec and the callback's
application arms cannot disagree on where a value lands.

### 2. One walk, both ends: `fill_deliver_binds`

The M31 delivery walk (`fill_text_binds`) generalizes to
[`fill_deliver_binds`]: a pre-order walk of the fill subtree collecting text
AND attribute dynamics as `(hole, bind kind, expr)`. The prop-pass arm
evaluates every bind in that order and delivers
`set_fill_vals_f{...}(vec![...])` — unchanged shape, one more spelling per
item; the generated callback grows one application arm per attribute bind
(`f.set_attr(h, hole, key, ...)` through the fill accessor), positional in
the same walk order. The value tick is untouched: it resolves the outlet's
branch and hands the current mirrors to the registered callback, and the
callback applies each value by its arm — text and attribute arms compose in
one slice.

### 3. The admission admits the attribute family; the boundary moves again

`subtree_binds_only` admits text binds AND dynamic attributes: a
branch-outlet fill whose subtree is static, text-bound, or attribute-bound
(no other dynamics) rides the channel. Events, refs and class/style binds
keep one precise denial, redrawn ("… parent-authored events, refs and
class/style binds keep the fail-closed denial"): class and style binds are
their own lifts (the class bind writes `set_class`, the style families
write `set_style`/`set_style_dyn` — each needs its own delivery spelling),
and the events/refs record channel stays the M31 report's unstarted
protocol. Zero runtime behavior changed for shapes the boundary still
denies.

### 4. Every instance path wires identically, and the byte-stability holds

The delivery rides `child_props_arg`'s one spelling and the prop-pass arm's
one walk, so direct uses, per-mount rebuilds and per-item mirrors cannot
silently drop the values. The mirror fields, setters and ticks exist per
branch-internal outlet exactly as M31 shipped — an outlet whose fill is
static keeps `None`-delivery (the tick finds an empty slice and no-ops
through the unchanged arms). Every pre-existing gen module stayed
byte-identical through `lig fixtures gen` (D-8): the walk yields the same
text-only layout it did before, the new arms only exist for fills that
carry attribute binds, and a unit without branch outlets emits none of it.

## Consequences

- The `branch-fill-attr` fixture (44 × 2 legs now) pins the shape: the
  attribute-carrying fill, the delivered-`Num` prop-pass arm, the `set_attr`
  application arm, and the value tick; `lig fixtures verify` matches the
  committed canonical IR on both legs.
- The demo (`attribute_branch_fill_delivers_and_reapplies_the_delivered_value`)
  and the `branch_fill_attr` walkthrough pin the runtime story: build-time
  mount + initial delivery, re-delivery without a flip (0 rebuilds), the
  child-driven branch cycle re-applying the CURRENT mirrors synchronously,
  and the untouched twin.
- The budget ledger grows the `codegen_branch_fill_attr` row (37 rows), all
  enforced in release.
- Consistency contract (M31's, unchanged in shape): a fill's holes reflect
  the child's mirrors; the mirrors reflect parent state as of the last
  parent flush that marked the delivery. Nothing renders without a flush.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), class/style binds in
  branch-fill content (each its own admission lift), per-item⁴ lists (the
  depth-N generalization stays unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
