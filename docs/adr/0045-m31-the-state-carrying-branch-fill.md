# ADR-0045: M31 — the state-carrying branch-fill protocol

- Status: accepted (M31)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The last carried gap of the M29 coordination (ADR-0043): a fill for an
outlet inside the CHILD's own branches admitted STATICS only — "a reactive
fill (bind, event, ref, structural content) keeps one precise denial ('the
branch-mount callback mounts parent statics only — parent-authored binds,
events and refs keep the fail-closed denial')". The constraint that shaped
the denial is ADR-0024 §4's: the child cannot evaluate parent-authored
binds or reach parent instance state, and the callback runs inside the
child's flip reaction, where no parent state exists. The M29/M30 reports
named the follow-up: "the coordination's own next protocol (state-carrying
mount callbacks or a parent-driven mount arm) stays a real design,
unstarted".

## Decision

### 1. State-carrying mount callbacks: the values ride the props channel

One runtime type and one signature change. [`FillVal`](lig_runtime::FillVal)
(`Int(i64)` / `Str(String)`) is the delivered value of ONE parent-authored
text bind, and `BranchFill` grows the values channel:
`Box<dyn FnMut(&mut dyn Host, &mut Fragment, &[FillVal])>`. The closure
stays state-free beyond the delivered slice — `&mut dyn Host`, the branch
[`Fragment`] and the values are its whole world — so ADR-0043 §1's contract
holds verbatim: the closure references module-level parent statics
(templates, anchor tables) and nothing else. The parent EVALUATES its own
binds (ADR-0024 §4 respected: the child never evaluates a parent-authored
expression) and the evaluated results cross the boundary as values through
the EXISTING props channel (ADR-0043 §2's channel), into per-outlet
mirrors on the child (`fill_vals_f{owner}_d{dyn}_l{leg}_o{outlet}` — both
sides derive the name from the one `BranchOutlet` record, so the setter,
the tick and the delivery can never disagree).

### 2. The delivery is the prop-pass arm; the re-apply is a value tick

The delivery rides the use site's Component reaction (the prop-pass arm,
§7.6): it evaluates every text bind of the fill subtree in
[`fill_text_binds`] order (one pre-order walk both ends derive their layout
from) and calls the generated
`set_fill_vals_f{...}(vec![FillVal::Int(..) | FillVal::Str(..)])` before
flushing the child — the exact M9 grandchild-prop-pass shape. The read-set
join: the delivered expressions' state reads join the Component reaction's
reader masks, so the setters that change them mark the delivery (the
values must re-deliver when the parent state they evaluate changes).

The re-apply is ONE synthesized reaction per branch-internal outlet (the
value tick, `R{id}_BFILL_D{dyn}_L{leg}_O{outlet}`): it resolves the
outlet's branch through the same composed walk the mounting arm binds and
hands the current mirrors to the registered callback. The callback mounts
the skeleton only when the outlet is empty (`mount_slot`'s idempotence),
so the tick is a pure re-apply on the mounted fill and a no-op when the
outlet is unfilled. The flip arm marks the tick bit on mount (joining the
leg assembly masks, low word and spill word alike) and the setter marks it
on delivery — the child-driven flip case re-applies SYNCHRONOUSLY, inside
the child's own flush, with no parent involvement: the one case a purely
parent-driven mount arm cannot close (a child-internal flip happens inside
a child flush; no parent reaction is marked, and a self-marking parent
reaction would cycle to `CycleError`).

### 3. The boundary moves, it does not disappear

The admission (`build_content_ctx`'s backstop, `branch_fill_wires`)
admits a branch-outlet fill whose subtree is static OR
text-bind-only (`subtree_binds_only` — [`fill_text_binds`]' walk finding
only `DynamicKind::Text`). Events, refs and attribute/class/style binds
keep one precise denial, with the reason redrawn for the protocol ("the
branch-fill callback mounts parent statics and applies delivered values
only — parent-authored events, refs and attribute/class/style binds keep
the fail-closed denial"): the callback cannot attach parent-owned records
or capture parent refs (ADR-0024 §4), and class/attr/style binds would
need value kinds the delivered `FillVal` family does not carry. The
per-item⁴ list boundary, the state→per-item fan-out, `lig-taffy-profile`
parked and `cargo vet` deferred are unchanged.

### 4. Every instance path wires identically

The delivery rides `child_props_arg`'s one spelling: direct uses, per-mount
rebuilds (the M18 shape) and per-item mirrors construct the child through
the same helper, so no instance path can silently drop the values. The
mirror FIELDS exist per branch-internal outlet (like the M29 callback
fields — `None`/empty when unfilled: the twin), the value SETTERS and the
ticks exist per outlet too; an outlet no use fills marks a bit whose tick
finds `None` and no-ops. A unit without branch outlets emits none of it —
every pre-existing gen module stayed byte-identical through
`lig fixtures gen` (D-8), the counter unit byte-stable.

## Consequences

- The `branch-fill-reactive` fixture (43 × 2 legs now) pins the shape: the
  state-carrying closure, the mirrors field, the value setter, the tick
  arm, and the delivered-value prop-pass arm; `lig fixtures verify`
  matches the committed canonical IR on both legs.
- The demo (`reactive_branch_fill_mounts_and_applies_delivered_values`)
  and the `branch_fill_reactive` walkthrough pin the runtime story:
  build-time mount + initial delivery, re-delivery without a flip (0
  rebuilds), the child-driven branch cycle re-applying the CURRENT mirrors
  synchronously, and the untouched twin.
- The budget ledger grows the `codegen_branch_fill_reactive` row (36
  rows), all enforced in release.
- Consistency contract: a fill's holes reflect the child's mirrors; the
  mirrors reflect parent state as of the last parent flush that marked the
  delivery. A child-internal flip re-applies the CURRENT mirrors
  synchronously; parent state changed AFTER the last parent flush delivers
  on that flush (the reactivity contract every component already keeps:
  nothing renders without a flush).
- Carried gaps unchanged: per-item⁴ lists (the depth-N generalization
  stays unstarted — one level per mechanism milestone if it is ever
  wanted), state-reading per-item conditions/binds and sources (the
  state→per-item fan-out), `lig-taffy-profile` parked, `cargo vet`
  deferred.
