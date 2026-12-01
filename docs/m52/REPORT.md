# M52 milestone report — the branch-in-item component lift

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M51 report's carried bullet, the frontend-lift half)

A component use inside a list-item branch crosses from fail-closed to
admitted: the M51 report's remaining-gaps bullet named "The branch-in-item
leg's receiver keeps the precise denial — the frontends deny its component
uses outright, so the receiver is unreachable until a frontend lift of its
own (one mechanism per milestone)", and the M50 report before it ("the
branch-in-item leg's receiver and the nested item subtree's — one mechanism
per milestone; the frontends already deny the branch-in-item leg's component
uses") named the same lift. M51 took the nested item subtree; M52 is that
frontend lift of its own — the oldest named follow-up in the tree (both
frontends' own-tree contract carried the `LIG-E001` arm since M13:
"branch-in-item composition is the follow-up").

- **The frontends lift the component arm; the slot arm stays.** Both legs'
  `own_tree_contract` drops the `(Component, _, item_branch)` denial — a
  component use inside a list-item branch lowers onto the leg fragment
  (props and static slot fills lower unchanged). The slot-outlet arm keeps
  its sticky denial: branch-in-item slot composition is the follow-up of
  its own.
- **The per-item × per-mount store: the M13 element shape, the M10
  identity.** A use on a DIRECT If leg of a For body declares
  `Vec<Option<Child>>` (the M13 element shape; the M10 `Option` per-mount
  identity; fields keyed per `(owner, dynamic)` — the
  `legs_f{body}_d{di}` naming discipline). The keyed and unkeyed plans —
  direct AND composed — mirror the stores WITHOUT building: insert slots
  `None` (the instance mounts only when that item's flip is on), remove
  tears the instance down with the item, move repositions it (per-item
  identity survives reorders, zero rebuilds). The flat drain flavor joins
  the branch-unmount dispose lists.
- **The flip builds, disposes and replays through per-use helper fns.** The
  M27 arm grows the M10 build at the mount moment and the take at the
  transition, one module-level free fn per moment per use site
  (`branch_use_build_f{leg}_d{di}` — build + attach at the leg hole + store
  at the item slot; `branch_use_dispose_f{leg}_d{di}` — take + teardown,
  idempotent on `None`; `branch_use_replay_f{leg}_d{di}` — the per-item
  props re-application, mounted-guarded by the instance itself). The
  decomposition keeps the apply fn's §9.3 cyclomatic budget untouched (the
  inline shape blew the 15-branch budget on the else-leg shape) — the M51
  module-level trio's discipline. On an else-carrying branch the transition
  disposes BOTH legs' instances (the M10 both-legs dispose-list discipline,
  per item) and the mounting leg builds fresh; the per-item leg tracker
  keeps the legs apart, unchanged.
- **The leg surface stays exactly the mount arm's reach.** State-reading
  props keep the M14 state-to-per-item fan-out denial (item-bound props
  only); fill content admits STATIC only (the M29 callbacks are
  context-free module statics, so a static fill wires unchanged);
  a leg-of-leg keeps the structural denial; a fill ref on a leg use keeps
  the receiver denial (the M51 backstop redrawn — the receiver is the next
  mechanism); nested/cube bodies' If legs stay denied by the M28+ arms, so
  their leg uses never build.
- **The M50 drift review's open finding closed alongside** (a codegen fix
  of its own, reported by the M50 review and still open at M51):
  `generate_module` remaps every component's template ids onto the
  module-global ordinal space (component order, running index) — two
  components' `TPL_T1` statics no longer collide on `DYNAMIC_BASE + tid`,
  and `lig build` on the committed `branch-leg-fill-ref` fixture passes the
  chained map's own anchor check.
- **No runtime change.** The flip rides the existing `mount_branch` /
  `unmount_branch` / `teardown` seam; the store lives in the parent, the
  plan-op mirrors are generated reconcile code.

## Design decisions (ADR-0066)

- One `Vec<Option<Child>>` per leg use site (not one per leg): the store
  mirrors the use's per-item × per-mount identity — the M13 element shape
  keyed per `(owner, dynamic)`, the same discipline the M13 stores and the
  M27 leg trackers follow.
- One free fn per moment (build / dispose / replay) instead of inline flip
  commits: the else-leg shape's inline emission blew the §9.3 cyclomatic
  budget; the helpers carry their own two-branch shapes and the flip calls
  them unconditionally inside the transition guards.
- Static-only fills on leg uses: the M29 callbacks are context-free, but
  the reactive delivery has no per-item moment (the leg reactions are
  armless by the M14 flush-scope discipline) — admitting it would deliver
  nothing. The fan-out is the follow-up.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 71 green (67 at M51)
  — the new `item_branch_use_mounts_per_item_per_mount` (the acceptance,
  quoting the M51 report's carried line: "the frontends deny its component
  uses outright, so the receiver is unreachable until a frontend lift of
  its own"), `item_branch_use_with_else_leg_mounts_both_ways` (both legs'
  stores, the M11 tracker, the both-legs transition dispose),
  `item_branch_use_compiles_on_the_vue_leg` (ADR-014 parity), the M13-era
  boundary pin redrawn
  (`list_body_components_in_branches_admit_per_item_per_mount`) with a new
  leg-of-leg backstop pin (`deeper_item_branch_subtrees_stay_fail_closed`),
  and the module-ordinal regression test
  (`module_template_ordinals_are_module_global`). The frontend admission
  test (`item_branches_admit_component_uses`) pins the lift at the Solid
  leg; the sticky slot denial keeps its M14 pin
  (`own_tree_item_branches_still_deny_outlets`, unchanged).
- Fixture: `item-branch-component` (both frontend legs, 64 × 2 legs now) —
  a use on EACH leg of an item branch (`<Show when fallback>` / `v-if` +
  `v-else` on the component elements); `lig fixtures verify` matches the
  committed canonical IR on both legs, and every pre-existing committed
  contract regenerated byte-identical through `lig fixtures gen` +
  `lig fixtures parity-gen` (D-8) — the fixture is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 51 tests (50 at M51) —
  the new `item_branch_component_mounts_per_item_per_mount` drives the
  whole lifecycle on the mock host: build mounts alpha's Panel AND b's
  Badge per item (both stores in lockstep), the keyed move repositions the
  instances whole (zero rebuilds, the nodes ride along), remove + insert
  tear the outgoing leg's instance down and ride the replay pass's flip
  into the fresh leg's build with its props applied.
- Example: `cargo run -p compile-clean --example item_branch_component` —
  the mount → keyed move → remove + insert → boundary walk printed step by
  step.
- Bench: `codegen/item-branch-component` joins `cargo test --benches` and
  the release gate; `lig budgets` enforces the new row (57 rows now;
  reference median 2028.8 µs and ceiling 12000 µs recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- The branch-in-item leg's fill-ref receiver keeps the precise denial —
  the M52 lift admits the uses, the per-item × per-mount store does not
  deliver fill refs yet (the receiver is the next mechanism; the M51
  backstop redrawn, boundary pin redrawn with it).
- Branch-in-item slot composition keeps the sticky `LIG-E001` denial —
  the slot-outlet follow-up is its own mechanism.
- Reactive/item-bound fill content on leg uses keeps the fan-out denial
  (static fills only) — the state→per-item fan-out stays carried
  (unchanged).
- The cube-deeper item subtree's receiver keeps the precise denial (the
  per-item² store does not reach it; carried, unchanged).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred (carried,
  unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
