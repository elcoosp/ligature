# ADR-0048: M34 — the style lift for branch-fill content

- Status: accepted (M34)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The M31 bullet's LAST carried kind, after M32's attribute lift and M33's
class lift: per-property style binds in branch-fill content kept the
precise fail-closed denial. A fill for an outlet inside the CHILD's own
branches admitted its statics, text binds (M31), attribute binds (M32) and
class binds (M33), but a dynamic style property
(`style={{ color: c() }}` / `:style="{ color: c }"`) kept the denial — the
M33 report carried it as "their delivery spelling is its own protocol".
The constraint that shapes every lift in this family is unchanged
(ADR-0024 §4): the parent evaluates its own bind and the RESULT crosses
the boundary as data through the props channel.

## Decision

### 1. No new delivered kind: style prop values are strings

The delivered family is untouched. A `StyleProp` bind's value is a string
— the §8.1 longhand value the host applies — and `FillVal::Str` already
carries it (the class lift's spelling). The lift is admission + spelling
only: the style-prop bind rides the exact M31 values channel the text
binds ride. The whole-object `Style` family is NOT admitted: its key set
is not walk-derivable (the delivered-slice layout both ends share requires
static positions), so its delivery spelling stays its own protocol —
carried, unstarted.

### 2. One walk, one more arm — the key rides the walk, not the channel

[`fill_deliver_binds`] (ADR-0046's generalized walk) collects
`DynamicKind::StyleProp { prop }` alongside text, attribute and class
dynamics. The prop id crosses exactly like the attribute lift's key: the
walk-derived positions carry it, the delivered slice carries only values.
The prop-pass arm delivers the evaluated value in walk order — through the
§7.6 pre-clone discipline (a string literal interns, a state read clones —
the delivery must not move out of the reaction surface). The generated
callback grows one application arm:
`f.set_style_dyn(h, hole, &[(prop_id, PropVal::Raw(s))])` through the fill
accessor, the same spelling the style run arm and the per-item leg bind
commit write. The value tick is untouched: the mirrors arrive, each arm
applies its value by position.

### 3. The boundary moves once more

`subtree_binds_only` admits text binds, dynamic attributes, dynamic
classes and dynamic style properties. Events and html keep one precise
codegen denial, redrawn ("… parent-authored events and html keep the
fail-closed denial"); whole-object style slot content keeps ITS precise
denial at the frontend's slot-content contract (LIG-E001, the M2 rule) —
one layer earlier than the codegen backstop, where the M33-era boundary
test pinned it. The redrawn codegen backstop message also drops the
M29-era "refs" wording: refs in branch-fill content have been ADMITTED
since M25/M26 (the per-mount fill refs and the recursive capture walk) —
the message now names the kinds the backstop actually denies. Zero runtime
behavior changed for shapes the boundary still denies.

### 4. Byte-stability holds

Every pre-existing gen module stayed byte-identical through `lig fixtures
gen` (D-8): the walk yields the same layout for text/attribute/class-only
fills, the style arms only exist for fills that carry style binds, and a
unit without branch outlets emits none of it. The M32/M33 fixtures'
generated code is unchanged.

## Consequences

- The `branch-fill-style` fixture (46 × 2 legs now) pins the shape: the
  style-carrying fill, the delivered-`Str` prop-pass arm, the
  `set_style_dyn` application arm, and the value tick; `lig fixtures
  verify` matches the committed canonical IR on both legs.
- The demo (`style_branch_fill_delivers_and_reapplies_the_delivered_value`)
  and the `branch_fill_style` walkthrough pin the runtime story: build-time
  mount + initial delivery, re-delivery without a flip (0 rebuilds), the
  child-driven branch cycle re-applying the CURRENT mirrors synchronously,
  and the untouched twin. The mock host records `SetStyleDyn` props as
  (prop id, value) pairs and exposes `style_dyn_of` for the assertions —
  the M32 attribute-accessor precedent, one kind over.
- The budget ledger grows the `codegen_branch_fill_style` row (39 rows),
  all enforced in release.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), whole-object style binds in
  branch-fill content (its own delivery protocol), per-item⁴ lists (the
  depth-N generalization stays unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
