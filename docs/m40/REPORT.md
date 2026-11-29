# M40 milestone report — the event lift for branch-fill content (the record channel keyed per branch mount)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the fill-lift family's last carried kind)

An event handler in a branch-mount fill crosses from fail-closed to
delivered: `onClick` (and every fixed-kind handler) on fill content
compiles everywhere the text/attr/class/style/whole-style fills compile,
and the handler dispatches through the PARENT's fire fn. The M39 report
carried the gap first in its list ("their protocol (a record channel
keyed per branch mount) stays a real design, unstarted"); the protocol
is now:

- **The record channel keyed per branch mount.** The event's record —
  `(EventKind, HandlerId, delegate)` — is static per fill (the handler
  id is the parent's reaction id, a compile-time constant — the same
  module-static budget ADR-0043 §1 grants the callback). The generated
  closure mounts the skeleton and attaches each record through the new
  `Fragment::attach_forward` on the MOUNTED FILL'S OWN FRAGMENT — the
  per-branch-mount instance is the channel's key. The attach is
  idempotent per `(node, event)` (the `mount_slot` bool convention): the
  value tick re-runs the callback without a remount and never duplicates
  the host commit. No callback signature change, no child-side mirror,
  no new child fields — a unit without branch-fill events emits
  byte-identical code (D-8).
- **Dispatch resolves, it never marks.** `Fragment::forward(node, ev)`
  resolves a forwarded record without marking any local bit — the
  handler id belongs to the PARENT's reaction set, and marking it in the
  child's dirty set would dispatch a foreign id through the child's
  schedule. The driver calls the owning unit's dispatch glue
  (`fire_{id}`): the parent's effect arm runs the parent's setter on the
  parent's state, through the checked front. `Fragment::dispatch` never
  consults the forwarded table — the two paths split the way `attach`
  and `attach_foreign` split ownership (M7).
- **The parent's effect joins the run dispatch.** The run-dispatch
  filter carves the event reactions of branch-fill fragments back into
  the parent's `rxs` (their run arms are the standard effect arms; their
  fire fns the standard glue), while every other branch-fill reaction
  stays armless (ADR-0045's "scheduled, never dispatched" — the
  delivered values and the record channel replace them). The build-time
  attach walk keeps the dispatch-bit marking but skips the attach
  emission for branch-fill fragments — the attach is the callback's,
  per mount. The delivered-value read-set join excludes effects: a
  handler's reads do not drive value delivery.
- **The admission predicate grows in place.** `subtree_binds_only` is
  renamed `subtree_fill_admits` and admits `DynamicKind::Event` alongside
  the value family; refs and html keep the precise denial, with the
  reason redrawn for the protocol ("parent-authored html and refs keep
  the fail-closed denial"). No frontend change: events lower everywhere
  already; the boundary lived in the codegen backstop alone.

## Design decisions (ADR-0054)

- Compile-time records over a delivered channel: the values channel
  (ADR-0045) delivers EVALUATED data — a bind's value depends on parent
  state at delivery time. An event's record depends on nothing: the
  reaction id is known at codegen time. Delivering it as data would add
  child mirrors, setters, tick arms and a second delivered kind for a
  constant — the closure's module-static budget already exists for
  exactly this shape (templates, anchor tables), so the records ride it.
  No signature change keeps every pre-existing callback spelling
  byte-identical (D-8).
- The fill fragment as the channel's key: the records must die with the
  mount (a branch flip tears the fill down — stale records would resolve
  destroyed nodes) and re-attach on the fresh mount. The mounted fill's
  own fragment IS the per-branch-mount instance; storing the records
  there makes the lifecycle structural (teardown drops them, the
  callback's re-run re-attaches) instead of protocol-level (epochs,
  invalidation walks).
- Resolve-only dispatch: adding forwarded ids to `Fragment::dispatch`
  would let a parent reaction bit be marked from a child fragment — the
  exact cross-schedule dispatch this workspace forbids everywhere
  (foreign ids never enter a schedule). `forward` returns the id; the
  OWNER's fire fn marks and flushes.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 53 green — the new
  `child_branch_outlet_fill_with_event_compiles_through_the_record_channel`
  pins the plan's acceptance (quoting the M39 report's carried line):
  the event-carrying fill compiles, the callback attaches through the
  record channel (`attach_forward` + the parent's `HandlerId`), and the
  parent's effect arm and dispatch glue exist; the new
  `child_branch_outlet_fill_with_ref_stays_denied` pins the moved
  boundary.
- Runtime (`cargo test -p lig-runtime --lib`): 60 green — the new
  `forwarded_records_resolve_without_marking_own_schedule` pins the
  runtime contract: one attach commit, idempotent re-attach, `forward`
  resolves, `dispatch` never marks a forwarded record.
- Fixture: `branch-fill-event` (both frontend legs, 52 × 2 legs now) —
  the M35 whole-style shape with `onClick={() => setTag("y")}` /
  `@click="tag = 'y'"` on the fill; `lig fixtures verify` matches the
  committed canonical IR on both legs, and every pre-existing gen module
  stayed byte-identical through `lig fixtures gen` (D-8) —
  `branch_fill_event.rs` is new, nothing else regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 39 tests — the new
  `event_branch_fill_attaches_the_record_and_dispatches_through_the_parent`
  drives the whole lifecycle on the mock host: the record resolves on
  the mounted fill, the dispatch rides the parent's `fire_2` (the
  forwarded record never marks the fill's own schedule), the unfilled
  twin stays fallback-record-free, and the branch cycle drops the record
  with the fill and re-attaches it on the fresh mount.
- Example: `cargo run -p compile-clean --example branch_fill_event` —
  the mount → dispatch → branch-cycle → twin walk printed step by step.
- Bench: `codegen/branch-fill-event` joins `cargo test --benches` and
  the release gate; `lig budgets` enforces the new row like the other
  45 (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay
  real designs, unstarted (carried, unchanged).
- Per-item⁸ lists (a list on the L7 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- Pre-M39 CHANGELOG drift (the Unreleased section carried no rows for
  the M26–M35 milestones; the M36–M39 rows were hand-added at HEAD) is
  reconciled additively this milestone: the M40 rows join the hand-added
  format, with a release-time `git cliff` run covering the rest of
  history.
