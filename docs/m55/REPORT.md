# M55 milestone report — the branch-in-item slot outlet

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M54 report's carried bullet, the slot-outlet half)

A `<Slot>` outlet on a DIRECT If leg of a For body crosses from fail-closed
to delivered: the M54 report's "Remaining gaps / risks" first bullet named
"Branch-in-item slot composition keeps the sticky `LIG-E001` denial — the
slot-outlet follow-up is its own mechanism (carried, unchanged)", and the
M14 report before it named the same boundary ("Outlets inside list-item
BRANCHES stay denied … per-item × per-mount composition is the follow-up").
The denial carried since M13 (the oldest named follow-up in the tree). M55
is that follow-up.

- **The own-tree denial lifts; the outlet rides the leg fragment.** Both
  legs' `own_tree_contract` walk's `(Slot, in_for, item_branch)` arm is
  removed — an outlet inside a list-item branch of a component's OWN
  template lowers onto the leg fragment with its own fallback. With the
  last own-tree denial gone, `own_tree_contract` itself is removed (the M52
  precedent dropped the Component arm; M55 drops the Slot arm — no own-tree
  denial remains). The content list body's branch-in-item outlet stays
  denied: the `content_contract` walk's Slot arm is tightened to fire on
  `ItemSurface::Leg`, so a `<Slot>` inside a fill-carried For's branch leg
  keeps its precise `LIG-E001` reason.
- **The flip mounts the fallback onto the leg fragment per item × per
  mount.** `emit_item_branch_arm` handles `DynamicKind::Slot` on the leg.
  The transition's `mount_branch` mounts the leg fragment at the body's
  branch anchor; a new `branch_slot_build_f{leg}_d{ldi}` helper
  (module-level, mirroring the M52 `branch_use_build` trio) calls
  `f.branch_mut(#slot).mount_slot(h, #ldi, SlotOrigin::Fallback, …)` then
  applies the fallback's item-bound binds through `slot_fallback_mut`.
  `mount_slot` is idempotent (a re-flip onto the same leg skips the
  remount). The helper takes `(f, h, item, index)` — the initial binds
  substitute the item/index, same as the per-item replay.
- **The per-replay re-application rides the leg's binds block.** A
  `branch_slot_replay_f{leg}_d{ldi}` helper re-applies the fallback's
  item-bound binds every pass through `b.slot_fallback_mut(#ldi)`, called
  from the transition's per-leg binds block (where `b = f.branch_mut(#slot)`
  is in scope). The helper emits only when the fallback carries binds (a
  static-only fallback mounts once and never re-applies), so no
  unused-param scaffolding leaks into the generated code.
- **The cyclomatic budget stays untouched.** Both helpers are module-level
  fns called unconditionally inside the transition guards — the shared
  `apply_item_f{body}`'s branch count does not grow (the §9.3 budget, the
  same discipline the M52 trio introduced).
- **No runtime change, no new dispose site.** `mount_slot`/`slot_fallback_mut`
  are pre-existing machinery; the leg outlet rides them through the branch
  fragment accessor. The branch unmount's `unmount_branch` calls
  `branch.frag.teardown(h)`, and `teardown` already recurses into slots
  (LIFO) — the mounted fallback tears down with the leg. No dispose helper,
  no `takes` entry.
- **The fallback's reactions stay schedule-inert.** The
  `for_body_slot_fallbacks` reaction-exclusion set (M14) is extended to also
  collect the slot fallbacks of the DIRECT If legs of For bodies (the
  `for_body_item_legs` set M27 introduced), so a leg outlet's fallback bind
  reaction stays schedule-inert and rides the per-item replay alone (one
  reaction, N live items × M mounts — the flush scope has no item
  addressing).
- **The fallback's surface is exactly M14's.** Scalar binds (Text/Class/
  Attr/StyleProp) reading the item/index only; events, refs, structural
  content, and state reads keep the codegen backstop (the precise reasons
  fire before any expression generation).

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 75 green (74 at M54)
  — the new `item_branch_outlets_mount_their_fallback_per_item_per_mount`
  (the acceptance, quoting M14: "Outlets inside list-item BRANCHES stay
  denied … per-item × per-mount composition is the follow-up") pins the
  `b.mount_slot(` flip mount, the `SlotOrigin::Fallback` origin, the
  `b.slot_fallback_mut(` per-replay re-application, and the item-bound bind
  substitution.
- Frontend (`cargo test -p lig-parse-solid --test frontend`,
  `cargo test -p lig-parse-vue`): the converted
  `own_tree_item_branches_admit_outlets` (both legs) pins the admission —
  the outlet lowers onto the leg fragment with its own fallback; the
  content-contract denial (`slot_content_stays_fail_closed_on_structural_instances`)
  stays green (the content list body's branch outlet keeps its denial).
- Fixture: `item-branch-slot` (both frontend legs, 67 × 2 legs now) — a
  `<Slot name="row">`/`<slot name="row">` outlet on the then leg of a
  `Show`/`v-if` inside a keyed `For`/`v-for` body; `lig fixtures verify`
  matches the committed canonical IR on both legs, and every pre-existing
  committed contract regenerated byte-identical through `lig fixtures gen`
  + `lig fixtures parity-gen` (D-8) — the fixture is new, nothing else
  moved.
- Demo (`cargo test -p compile-clean --test demo`): 54 tests (53 at M54) —
  the new `item_branch_slot_mounts_its_fallback_per_item_per_mount` drives
  the whole lifecycle on the mock host: build mounts the fallback per item
  × per mount (alpha's then leg's slot fallback captures its text node),
  the keyed move repositions the SAME fallback with the item (zero
  rebuilds, the fallback rides the leg fragment), and remove + insert drop
  the outgoing leg (its teardown recurses into the slot) and mount the
  fresh item's own fallback.
- Example: `cargo run -p compile-clean --example item_branch_slot` — the
  mount → keyed move → remove + insert → boundary walk printed step by step.
- Bench: `codegen/item-branch-slot` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row (60 rows now; reference
  median 967.3 µs and ceiling 5500 µs recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≈5.7× headroom).

## Remaining gaps / risks

- The content list body's branch-in-item slot outlet keeps the sticky
  `LIG-E001` denial (the `content_contract` Leg-surface arm) — a separate
  follow-up (carried, unchanged).
- Reactive/item-bound fill content on leg uses keeps the fan-out denial (the
  `subtree_admits_ref_fill` surface admits `ref`-only fills atop statics;
  reactive binds stay denied) — the state→per-item fan-out stays carried
  (unchanged).
- The cube-deeper item subtree's receiver keeps the precise denial (the
  per-item² store does not reach it; carried, unchanged).
- The branch-unmount drain of the leg ref store stays a carried dispose-path
  gap (the leg dispose emitter drains the leg instance stores on a branch
  unmount but not the leg ref stores; carried, unchanged).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred (carried,
  unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
