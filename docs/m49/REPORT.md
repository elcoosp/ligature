# M49 milestone report — the branch-leg receiver of the parent-state channel

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M48 report's carried bullet, the branch-leg half)

A `ref={local}` in a branch-mount fill of a use that sits ON a branch leg
crosses from fail-closed to delivered: the M48 report's remaining-gaps
bullet named "refs on per-mount uses' branch-fills … a real per-item
parent-state protocol stays unstarted", and the per-MOUNT half — the use
whose instance is an `Option<Child>` field on the parent (M10/M18
per-mount identity) — is the half whose receiver the existing machinery
already spells:

- **The pull rides the parent's own two moments, per mount.** The
  MOUNTING ARM's leg walk emits the pull right after the child's build
  (`self.<field> = Some(<Child>::build(…))` — the build's branch mount
  already ran the registered callback, so the capture is recorded),
  guarded on the instance field — the M25 capture spelling: `if let
  Some(inst) = self.<field>.as_ref() { if let Some(n) =
  Some(&inst.frag).and_then(…branch path…).and_then(|f|
  f.captured_ref(slot)) { self.ref_<name> = n; } }`. The DELIVERY arm
  (the same arm that pushes delivered values and flushes the child)
  re-pulls after its flush through the guard binding `c`. The read chain
  factors through `branch_fill_read_expr_from` (the direct path's
  `branch_fill_read_expr` delegates to it): the branch-leg path roots at
  `inst.frag`/`c.frag`, the same branch-slot path
  (`branch_fill_path_slots`) and fill-slot steps as the direct path —
  capture and pull can never disagree.
- **The pre-collect splits the per-mount family, and the split is the
  boundary.** `for_subtree_ids` bounds the per-ITEM family — every
  fragment inside a For body's subtree (the body, its legs, and the slot
  contents reachable below them; child component trees are never
  entered). A use whose owner is a branch leg OUTSIDE that set compiles;
  every owner inside it keeps ONE precise denial of its own ("a list-body
  use, a branch-in-item leg or a deeper item subtree mounts per item, and
  the per-item instances a single-field pull cannot address need the
  per-item parent-state protocol, unstarted — the single-instance
  branch-leg shape rides the mounting arm's leg walk"). One mechanism per
  milestone (the M27→M28→M30 recipe): the item-slot receiver needs
  per-item parent-state fields the plan has not designed (the M13 store
  holds no ref contract), so it stays fail-closed.
- **Staleness is bounded and pinned, per mount.** An App-driven branch
  cycle unmounts the per-mount child with its leg and rebuilds it on the
  flip — the fresh instance's callback records the fresh capture and the
  leg walk's pull lands it AT MOUNT (no delivery needed). A child-driven
  cycle tears the fill (and its mirror) down with the child's branch; the
  remount's callback re-records the fresh hole's node; the parent's field
  holds the previous mount's node until the outlet's next delivery
  re-pulls it onto the fresh one — the ADR-0062
  stale-until-recapture discipline, made precise per mount and pinned by
  the demo. The callback stays state-free (ADR-0024 §4) in every shape.
- **No runtime change, no frontend change.** `Fragment::capture_ref` /
  `captured_ref` (ADR-0062) carry the mirror unchanged; `ref={mark}` /
  `ref="mark"` lower everywhere already; the boundary lived in the
  codegen alone.

## Design decisions (ADR-0063)

- The leg-walk pull over a new channel: the mounting arm already builds
  the instance (M10/M18) and the leg walk already emits per-mount
  statements guarded on it (the M25 captures) — the pull is one more
  guarded statement in the same walk, keyed by the pre-collected
  (`use_owner`, `use_dyn_idx`) pair; no signature change, no channel
  growth.
- The delivery-arm re-pull over a notification: the arm already re-pulls
  the direct path's captures after its flush (ADR-0062); the branch-leg
  path reuses the same arm through the guard binding — no new reaction,
  no schedule growth.
- `for_subtree_ids` over `owner_is_list_body` alone: the per-item family
  is wider than the list body itself (a branch-in-item leg mounts per
  item through the item replay, M27), and denying only the body would
  route branch-in-item uses into a leg walk that does not address them.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 63 green (62 at
  M48) — the new `branch_leg_use_branch_fill_ref_compiles_and_pulls_per_mount`
  pins the plan's acceptance (quoting the M48 report's carried line): the
  fill compiles, the callback records the mounted hole, the parent
  declares the ref field, the pull resolves through the child's fill
  container, and the mounting arm's pull guards on the instance field.
  The M48-era boundary pin flipped with the boundary
  (`ref_on_a_per_item_use_branch_fill_stays_denied` — the same For-body
  shape now pins the redrawn per-item denial).
- Fixture: `branch-leg-fill-ref` (both frontend legs, 61 × 2 legs now) —
  the ref-lift shape with the `Panel` use wrapped in a branch, a text
  bind AND `ref={mark}`/`ref="mark"` in the fill; `lig fixtures verify`
  matches the committed canonical IR on both legs, and every
  pre-existing committed contract regenerated byte-identical through
  `lig fixtures gen` + `lig fixtures parity-gen` (D-8) — the fixture is
  new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 48 tests (47 at M48)
  — the new `branch_leg_ref_fill_pulls_per_mount_through_both_moments`
  drives the whole lifecycle on the mock host: the build pull landing the
  capture, the re-delivery re-pull with zero rebuilds, the App-driven
  cycle re-pulling at mount with balanced create/destroy counts, the
  child-driven cycle leaving the field stale until the next delivery's
  re-pull lands the fresh node (asserted both ways), and the direct-use
  twin keeping its fallback.
- Example: `cargo run -p compile-clean --example branch_leg_fill_ref` —
  the mount → re-delivery → app-driven cycle → child-driven cycle → twin
  walk printed step by step (the pull rides the mounting arm's leg walk
  and the delivery arm's guarded re-pull).
- Bench: `codegen/branch-leg-fill-ref` joins `cargo test --benches` and
  the release gate; `lig budgets` enforces the new row like the other 53
  (54 rows now; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- The item-slot half of the protocol (refs in a list-body use's
  branch-fill, a branch-in-item leg's, or a deeper item subtree's) keeps
  the precise denial — the per-item parent-state protocol stays
  unstarted (carried, unchanged; one mechanism per milestone).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial
  — the boundary stays fail-closed (carried, unchanged; no further level
  is scheduled).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history; the M27–M34 rows lost since the pre-M39 drift are restored at
  HEAD).
