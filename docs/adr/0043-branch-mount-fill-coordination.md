# ADR-0043: M29 — the branch-mount fill coordination

- Status: accepted (M29)
- Deciders: compiler team
- Date: 2026-11-27

## Context

The oldest carried gap in the tree: fills for outlets inside the CHILD's
own branches (the M10 report's "Known gaps" row, ADR-0024 §4's named
follow-up, carried unchanged through M25/M26/M27/M28). The mechanism
denied fail-closed through the M9 unmatched-fill backstop since M9, and
ADR-0024 §4 recorded both the prerequisite (the branch legs honest —
shipped with M10/M11) and the constraint that shapes the design: "the
child cannot evaluate parent-authored binds or reach parent instance
state". The mount arm is the child's, the fill is parent-authored —
mounting it needed "the child to call back into the parent at mount time
(a registry or callback mechanism)".

The runtime surface has since caught up with that sentence: the mount
seam made `Host`-driving one-call (M20), and the per-mount identity work
(M10/M18/M25/M26) established that fresh mounts re-run the assembly that
created them. What was still missing was exactly one protocol: a way for
the parent-authored mount to exist at the moment the child's branch-mount
arm runs.

## Decision

### 1. The callback is the protocol: `BranchFill`

One state-free callback type in `lig-runtime`
(`pub type BranchFill = Box<dyn FnMut(&mut dyn Host, &mut Fragment)>`):
the child's branch-mount arm invokes it with the freshly mounted branch
fragment, and the closure mounts the parent-authored fill through
`Fragment::mount_slot` with `SlotOrigin::Fill`. State-free is the
contract: the callback runs inside the child's flip reaction, where no
parent state exists — so the closure can reference module-level parent
statics (templates, anchor tables) and nothing else. The generated child
struct carries one `Option<BranchFill>` per branch-internal outlet
(`fill_f{owner}_d{dyn}_l{leg}_o{outlet}` — both sides of the coordination
derive the name from one `BranchOutlet` record, so the child's invocation
and the parent's registration can never disagree).

### 2. The callbacks ride the props channel

Registration happens through the child's `Props` struct: a use site that
fills a branch-internal outlet constructs the child's props with the
callback set; the child's build copies it into the struct field BEFORE
the init flush. This ordering is load-bearing — the branch mounts during
the child's build-time init flush (the `on = true` shape), and a
post-build registration would lose that race (the fallback would win the
outlet, and `mount_slot`'s occupied-slot idempotence would pin it). The
props channel keeps every unit without branch-internal outlets
byte-identical: no callbacks, `Props::default()` spelling, no fields.

### 3. Statics only — the boundary moves, it does not disappear

The backstop admits a branch-outlet fill only when its whole subtree
carries zero dynamics. A reactive fill (bind, event, ref, structural
content) keeps one precise denial ("the branch-mount callback mounts
parent statics only — parent-authored binds, events and refs keep the
fail-closed denial"). The callback cannot evaluate parent-authored binds
or attach parent-owned event records (ADR-0024 §4), so the reaction
surface waits for a coordination protocol that carries state — the same
"boundary moves, it does not disappear" discipline as M14's per-item
slot content and M28's nested body.

### 4. All instance paths wire identically

Direct uses (build body), per-mount uses (the M18 rebuild), and per-item
uses (the M13 reconcile mirrors) construct the child through the same
`child_props_arg` helper — one spelling for the props argument, so no
instance path can silently drop the callbacks (the M6-era fail-open
shape). The validation (`build_content_ctx`'s backstop) runs before any
emission, so the helper's silent recomputation can only see fills the
backstop already admitted.

## Consequences

- The `branch-fill-child` fixture (41 × 2 legs now) pins the shape: the
  child's fill-callback arm, the props-channel wiring, the fill-first
  fallback yield, and the two-use-sites independence; `lig fixtures
  verify` matches the committed canonical IR on both legs.
- The demo (`branch_fill_child_mounts_the_fill_per_branch_mount`) and the
  `branch_fill_child` walkthrough pin the runtime story: fill at mount,
  fallback yield, balanced branch-cycle teardown/rebuild, the untouched
  twin.
- The budget ledger grows the `codegen_branch_fill_child` row (34 rows),
  all enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  M9 unmatched-fill backstop keeps its message for fills that match no
  outlet at all, and reactive branch fills deny with the new precise
  reason.
- Carried gaps unchanged: per-item³ lists (doubly-nested — the next level
  of the M28 mechanism), state-reading per-item conditions/binds and
  sources (the state→per-item fan-out), reactive content in branch-mount
  fills (the coordination's own next protocol),
  `lig-taffy-profile` parked, `cargo vet` deferred.
