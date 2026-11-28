# M29 milestone report — the branch-mount fill coordination

Date: 2026-11-27 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the ADR-0024 §4 named follow-up, oldest carried gap)

The tree's oldest open mechanism — fills for outlets inside the CHILD's
own branches (the M10 report's "Known gaps" row, ADR-0024 §4's named
follow-up, carried unchanged through M25/M26/M27/M28) — closes: a
use-site fill for a branch-internal outlet mounts at branch-mount time
through a registered callback, and the boundary around it redraws
precisely:

- **The callback is the protocol.** One state-free type in `lig-runtime`
  (`BranchFill = Box<dyn FnMut(&mut dyn Host, &mut Fragment)>`): the
  child's branch-mount arm invokes it with the freshly mounted branch,
  and the closure mounts the parent-authored fill through
  `Fragment::mount_slot` with `SlotOrigin::Fill`. The generated child
  struct carries one `Option<BranchFill>` per branch-internal outlet
  (`fill_f{owner}_d{dyn}_l{leg}_o{outlet}` — both sides derive the name
  from one `BranchOutlet` record, so the child's invocation and the
  parent's registration can never disagree).
- **The callbacks ride the props channel.** A use site that fills a
  branch-internal outlet constructs the child's props with the callback
  set; the child's build copies it into the struct field BEFORE the init
  flush. The ordering is load-bearing: the branch mounts during the
  child's build-time init flush, and a post-build registration would
  lose that race (the fallback would win the outlet;
  `mount_slot`'s idempotence would pin it). One
  `child_props_arg` helper wires every instance path — direct uses
  (build body), per-mount uses (the M18 rebuild), per-item uses (the M13
  reconcile mirrors) — so no path can silently drop the callbacks (the
  M6-era fail-open shape).
- **Statics only — the boundary moves, it does not disappear.** The
  backstop admits a branch-outlet fill only when its whole subtree
  carries zero dynamics; a reactive fill keeps one precise denial ("the
  branch-mount callback mounts parent statics only"). The M9 unmatched
  fill backstop keeps its message for fills matching no outlet at all;
  the boundary narrowed, nothing fail-opened.
- **The fill-first discipline holds at mount time.** The child-side arm
  mounts the fallback only when no callback is registered — the M10
  fallback mount stays byte-for-behavior for unfilled outlets (the
  unfilled-gen-module check stays green), and outlets with no fallback
  mount a fill-only surface where the callback is the only chance.

## Design decisions (ADR-0043)

- State-free callback: it runs inside the child's flip reaction, where
  no parent state exists — the closure references module-level parent
  statics and nothing else (the constraint ADR-0024 §4 recorded
  verbatim).
- Props-channel registration instead of post-build writes: the
  build-time mount consults the callbacks; the race disappears rather
  than being patched over (no unmount-then-remount churn, no wasted
  commits).
- Branch-outlet collection walks own branches only (If legs, recursively)
  and never list bodies (item branches mount through the per-item replay,
  M27) or content subtrees (author-side ctx — `build_content_ctx` covers
  them).

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_fills_coordinate_at_branch_mount` pins the plan's
  acceptance — the fill mounts AT BRANCH MOUNT through the registered
  callback (parent statics on the parent prefix; the fallback yields);
  `child_branch_outlet_fill_with_reactions_stays_denied` pins the new
  precise boundary; `unfilled_child_branch_outlets_keep_their_fallback`
  pins the M10 behavior unchanged. 41 tests in the file, all green.
- Demo (`cargo test -p compile-clean --test demo`): 28 tests — the new
  `branch_fill_child_mounts_the_fill_per_branch_mount` drives the whole
  cycle on the mock host: fill origin on the child's branch at build,
  fallback yield, the unmount tearing the fill down with the branch, the
  remount rebuilding exactly the destroyed surface, and the unfilled
  twin untouched through it all.
- Fixture: `branch-fill-child` (both frontend legs, 41 × 2 legs now) —
  two `Panel` uses, one filling the branch-internal `header` outlet;
  `lig fixtures verify` matches the committed canonical IR on both legs,
  and `lig fixtures gen` regenerates only the new gen module (every
  pre-existing gen module byte-identical — no committed artifact
  drifted).
- Example: `cargo run -p compile-clean --example branch_fill_child` —
  the mount → branch-cycle → twin-independence walk printed step by step.
- Bench: `codegen/branch-fill-child` joins `cargo test --benches` and
  the release gate; `lig budgets` enforces the new row like the other 33.

## Remaining gaps / risks

- Reactive content in branch-mount fills (binds/events/refs the callback
  cannot own) keeps the precise denial — the coordination's own next
  protocol (state-carrying mount callbacks or a parent-driven mount arm)
  stays a real design, unstarted.
- Per-item³ lists (doubly-nested — the next level of the M28 mechanism)
  and state-reading per-item conditions/binds/sources (the
  state→per-item fan-out) keep their boundaries (carried, unchanged).
- `docs/m24/REPORT.md`'s "deliberately not the library's policy"
  nearest-hit note stays stale (the promotion shipped as
  `resolve_nearest`, commit `c1d065c`) — reported since M28, left as-is:
  the report is a historical record.
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
