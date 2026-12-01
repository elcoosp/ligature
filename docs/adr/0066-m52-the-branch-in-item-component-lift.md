# ADR-0066: M52 — the branch-in-item component lift

- Status: accepted (M52)
- Deciders: compiler team
- Date: 2026-12-01

## Context

The M50 report carried the split: "The deeper per-item shapes keep the
precise denial (the branch-in-item leg's receiver and the nested item
subtree's — one mechanism per milestone; the frontends already deny the
branch-in-item leg's component uses)". M51 took the nested item subtree's
half — "the half whose receiver the existing machinery already spells" —
and left the branch-in-item leg named and blocked: "the frontends deny its
component uses outright, so the receiver is unreachable until a frontend
lift of its own (one mechanism per milestone)". The denial is the oldest
named follow-up in the tree: both frontends' own-tree contract has carried
the `LIG-E001` arm since M13 ("component uses inside list item branches are
not admitted … branch-in-item composition is the follow-up"), and the M27
branch arm's leg walk denied `DynamicKind::Component` with the structural
backstop.

Every piece the lift needs already exists, spelled: the M27 item replay's
branch arm mounts per item (the flip guard, the leg tracker, the mount
moment), the M13 keyed plan mirrors `Vec<Option<Child>>` stores (insert,
remove, move), the M10 branch-time assembly spells the rebuild (`build` →
attach at the leg hole → store) and the total teardown (`take` →
`teardown`, both legs on every transition), and the M13 children-fn
discipline re-applies per-item props per replay pass.

## Decision

### 1. The frontends lift the component arm, the slot arm stays

Both frontends' `own_tree_contract` drops the
`(Component, _, item_branch)` denial: a component use inside a list-item
branch lowers onto the leg fragment (props, static slot fills, and all).
The slot-outlet arm keeps its denial — branch-in-item slot composition is
the follow-up of its own, one mechanism per milestone. The walk state
(`in_for`, `item_branch`) keeps its sticky discipline for that arm.

### 2. The per-item × per-mount store: the M13 element shape, the M10 identity

A use on a DIRECT If leg of a For body declares
`self.<field>: Vec<Option<Child>>` (the M13 element shape; the M10 `Option`
per-mount identity; the `legs_f{body}_d{di}` per-use naming discipline —
fields key per `(owner, dynamic)`). The keyed plan mirrors the store
WITHOUT building: insert slots `None` (the instance mounts only when that
item's flip is on), remove tears the instance down with the item, move
repositions it (per-item identity survives reorders, zero rebuilds). The
flat drain flavor joins the branch-unmount dispose lists.

### 3. The flip builds, disposes and replays through per-use helper fns

The M27 arm grows the M10 build at the mount moment and the take at the
transition, one module-level free fn per moment per use site —
`branch_use_build_f{leg}_d{di}` (build + attach at the leg hole + store at
the item slot), `branch_use_dispose_f{leg}_d{di}` (take + teardown,
idempotent on `None`), `branch_use_replay_f{leg}_d{di}` (the per-item props
re-application, mounted-guarded by the instance itself). The decomposition
keeps the apply fn's §9.3 cyclomatic budget untouched (the inline shape
blew the 15-branch budget on the else-leg shape) — the M51 module-level
trio's discipline. On an else-carrying branch the transition disposes BOTH
legs' instances (the M10 both-legs dispose-list discipline, per item) and
the mounting leg builds fresh; the per-item leg tracker keeps the legs
apart, unchanged.

### 4. The leg surface stays exactly the mount arm's reach

The lift moves the boundary; it does not disappear:

- state-reading props on leg uses keep the M14 state-to-per-item fan-out
  denial (item-bound props only — the leg surface stays item-scoped);
- fill content on leg uses admits STATIC only (`subtree_is_static` — the
  M29 callbacks are context-free module statics, so a static fill wires
  unchanged; item-bound or reactive fill delivery is the fan-out
  follow-up);
- a leg-of-leg (an If inside a leg) keeps the structural denial (its legs
  are children beyond the leg's static-fill surface);
- a fill ref on a leg use keeps the receiver denial — the M51 backstop
  redrawn: the M52 lift admits the uses, the per-item × per-mount store
  does not deliver fill refs yet (the receiver is the next mechanism);
- nested/cube bodies' If legs stay denied by the M28+ arms, so their leg
  uses never build.

## Consequences

- The E118 discipline's component story is now per-item × per-mount
  complete for DIRECT item-body legs; the receiver (fill refs) and slot
  composition remain the named next mechanisms.
- D-8 untouched: every new emission is conditional on leg uses existing —
  the empty shape renders nothing, and all pre-existing committed units
  regenerate byte-identical.
- The generated flip arms stay under the readability budget by
  construction (the helpers carry their own two-branch shapes).
