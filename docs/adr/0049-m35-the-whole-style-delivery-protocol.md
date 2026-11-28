# ADR-0049: M35 — the whole-style delivery protocol (whole-object style binds)

- Status: accepted (M35)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The M31 bullet's LAST carried kind, after M32's attribute lift, M33's class
lift and M34's style-prop lift: whole-object style binds
(`style={expr}` / `:style="expr"` — one string-typed expression carrying the
whole style) kept the fail-closed denial everywhere. The M33 report carried
it: "the `StyleProp`/`Style` families write `set_style`/`set_style_dyn`
against const-layout tables; their delivery spelling is its own protocol";
ADR-0048 §1 left it "carried, unstarted" — the object's key set is not
walk-derivable, so the delivered-slice layout both ends share cannot address
per-property positions. Unlike the three sibling lifts, the whole-object
family had NO application spelling anywhere: the Host trait grew no whole-
style commit since M0, the main build denied the kind ("children/prop-pass/
whole-style dynamics (M2)"), and the frontend's slot-content contract denied
it before codegen (LIG-E001). The constraint that shapes every lift in this
family is unchanged (ADR-0024 §4): the parent evaluates its own bind and the
RESULT crosses the boundary as data through the props channel.

## Decision

### 1. The value IS the style text — no new delivered kind

§8.1's contract already says CSS values are strings; a whole-style bind's
value is the style text itself (`"color: crimson"`), and the model lattice
(§5.5) has no object type. So the family needs no `FillVal` growth at all:
the whole style crosses the M31 values channel as the existing
`FillVal::Str` — ONE static position per bind. The "key set is not
walk-derivable" problem dissolves because no keys cross: the delivered
slice carries the text, the walk-derived hole carries the semantics, and
the host applies the text wholesale. A bind whose expression does not lower
to a string keeps a precise codegen denial ("whole-style binds must lower
to strings in v1 … the whole-style spelling applies CSS text") — there is
no numeric whole-style spelling to lift into.

### 2. One new host spelling: `set_style_str`

The Host trait grows `set_style_str(node, css)` — "apply a whole style from
one string-typed expression" — the whole-object analogue of `set_text`/
`set_html` (the value IS a string; no prop ids, no const ids). Generated
code prev-diffs it like every bind commit (C5): a `p_f{}_d{}` prev slot per
(fragment, dynamic) — the same keyed-prev-slot discipline as the style-prop
family, one shared collector. The method is REQUIRED on every host: hosts
mirror state, and a silent no-op default would break the observable-commit
discipline the mock host's accessors assert through. The mock host records
`SetStyleStr` commits and exposes `style_str_of` — the ADR-0048 accessor
precedent, one kind over.

### 3. One spelling, every surface the per-property family compiles on

The whole-style family compiles exactly where the style-prop family
compiles, with its own arm at each site: the main-build run arm
(prev-diffed `set_style_str`), the branch-fill delivery (`FillVal::Str` in
walk order) and the fill callback's application arm
(`f.set_style_str(h, hole, s)` through the fill accessor), the per-item
body bind commits, the item-branch leg commits, and the nested-body/cube
bind commits (item-bound binds re-apply per replay pass; state-reading
binds keep the state→per-item fan-out denial). The admission predicate
grows in place: `subtree_binds_only` admits `Text | Attr | Class |
StyleProp | Style` — no second code path can disagree with the admission.
The frontend slot-content contract drops its whole-style denial (Children/
PropPass keep the M2 rule); the codegen backstop message redraws to name
the kinds it actually denies. Zero runtime behavior changed for shapes the
boundary still denies.

### 4. Byte-stability holds

Every pre-existing gen module stays byte-identical through `lig fixtures
gen` (D-8): the walk yields the same layout for fills without whole-style
binds, the `set_style_str` arms only exist for shapes that carry one, and a
unit without style dynamics emits none of it (the prev-slot collector only
grows fields for style dynamics it now also visits — Style dynamics did not
exist in any committed fixture).

## Consequences

- The `branch-fill-whole-style` fixture (47 × 2 legs now) pins the shape:
  the whole-style-carrying fill, the delivered-`Str` prop-pass arm, the
  `set_style_str` application arm, and the value tick; `lig fixtures
  verify` matches the committed canonical IR on both legs.
- The demo (`whole_style_branch_fill_delivers_and_reapplies_the_delivered_text`)
  and the `branch_fill_whole_style` walkthrough pin the runtime story:
  build-time mount + initial delivery, re-delivery without a flip (0
  rebuilds), the child-driven branch cycle re-applying the CURRENT mirrors
  synchronously, and the untouched twin.
- The budget ledger grows the `codegen_branch_fill_whole_style` row (40
  rows), all enforced in release.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), per-item⁴ lists (the depth-N
  generalization stays unstarted), state-reading per-item conditions/binds
  and sources (the state→per-item fan-out), `lig-taffy-profile` parked,
  `cargo vet` deferred.
