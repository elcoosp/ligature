# ADR-0067: M53 — the branch-in-item leg's fill-ref receiver

- Status: accepted (M53)
- Deciders: compiler team
- Date: 2026-12-01

## Context

The M52 lift (ADR-0066) admitted a component use on each leg of an item
branch: the per-item × per-mount instance store (`Vec<Option<Child>>` per leg
use site) and the `branch_use_{build,dispose,replay}` flip helpers landed,
and the leg's per-item props re-apply per replay pass. ADR-0066 §4 carried
the boundary honestly: "a fill ref on a leg use keeps the receiver denial —
the M51 backstop redrawn: the M52 lift admits the uses, the per-item ×
per-mount store does not deliver fill refs yet (the receiver is the next
mechanism)". The M52 report's "Remaining gaps / risks" first bullet named the
same line. M53 is that receiver — the oldest named follow-up after the M52
frontend lift, and the last parent-state channel receiver the direct
item-branch surface names (M48 the ref lift, M49 the branch-leg receiver,
M50 the item-slot receiver, M51 the nested item-slot receiver).

Every piece the receiver needs already exists, spelled: the M52 instance
store + flip helpers (the per-item × per-mount shape, the build moment), the
M48–M50 capture mirror (`Fragment::capture_ref` on the mounted fill +
`captured_ref` the parent resolves), the M50 insert-arm pull pattern
(`inst.frag → branch(path) → slot_fill(outlet) → captured_ref(slot)`), and
the M13 keyed-plan mirrors (insert `None`, move, remove). The denial lived in
the codegen alone — a single `CodegenError` at the fill-ref collection that
named both the branch-in-item leg and the cube-deeper item subtree.

## Decision

### 1. The per-item × per-mount ref store mirrors the M52 instance store

A use on a DIRECT If leg of a For body whose branch-fill carries a `ref`
declares `ref_{name}_f{leg}_d{di}: Vec<Option<NodeId>>` — the M13 element
shape (one slot per item; the leg mounts at most once per item), keyed per
use site by the `(owner, dynamic)` discipline the M52 instance store and the
M50 item-slot receiver follow. The struct field + the `Vec::new()` init ride
the existing per-item ref-field declaration path (the same path M50/M51
took); no new struct-declaration site.

### 2. The keyed plan mirrors WITHOUT pulling; the flip pulls at the build moment

The reconcile's insert/move/remove arms mirror the ref store the same way
they mirror the instance store — insert slots `None`, move repositions, remove
drops — but WITHOUT a pull: the instance builds at the `branch_use_build`
helper (per item × per mount), not at the reconcile insert, so a pull at
insert would read a `None` slot. The pull is the flip's moment: the
`branch_use_build_f{leg}_d{di}` helper, after the child built + attached +
stored, resolves the recorded capture through the child's fill container and
lands the node in the per-item ref slot. The `branch_use_replay_f{leg}_d{di}`
helper re-pulls per replay pass (the ADR-0062 staleness discipline).

### 3. The leg-surface admission widens by exactly the receiver's reach

The M52 leg-surface check admitted static fills only (`subtree_is_static`).
M53 widens it by exactly the ref receiver's reach: a leg-use fill whose only
non-static dynamics are `ref` captures admits (`subtree_admits_ref_fill` —
`subtree_is_static || subtree_admits_ref_fill`). Reactive binds
(text/attr/class/style/event/html) stay denied — the state→per-item fan-out
is its own milestone. The lift moves the boundary; it does not disappear.

### 4. A no-prop leg use still owns its replay helper

`emit_item_children_fn` returns `None` for a no-prop use; the arm emits an
empty children fn so the `branch_use_replay` call resolves — the props
re-apply is a no-op, the fill-ref re-pull is the helper's only effect. The
receiver is general: a leg use may carry a fill ref with or without props.

### 5. The composed list body stays denied

The receiver rides the DIRECT item replay's branch arm (the
`branch_use_build`/`replay` helpers `emit_item_method` emits). A COMPOSED
list body's reconcile owns its own apply fn (the receiver-parameterized
shape), so the pull's moment is the composed apply's flip arm — a follow-up
of its own. No committed composed fixture carries the shape, so the codegen
denies it outright with a precise reason rather than silently mirroring an
undelivered ref.

## Consequences

- The parent-state channel's direct item-branch receiver story is complete:
  the branch-in-item leg's fill ref delivers per item × per mount through the
  same flip helpers the M52 lift grew.
- D-8 untouched: the lift is strictly additive (gated on a leg-use fill ref);
  every pre-existing committed unit regenerates byte-identical, and the
  counter fixture's `gen_counter_bytes` stays 7666.
- The boundary moves honestly: the composed-leg fill ref, slot composition,
  reactive fills, and the cube-deeper item subtree keep their precise denials
  (one mechanism per milestone).
