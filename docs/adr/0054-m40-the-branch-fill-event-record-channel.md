# ADR-0054: M40 — the branch-fill event record channel

- Status: accepted (M40)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The first carried gap of every report since M29 (ADR-0043 §3's boundary,
carried unchanged through M31–M39): events (and refs) in branch-mount
fills keep the precise denial — "the branch-fill callback mounts parent
statics and applies delivered values only — parent-authored events and
html keep the fail-closed denial". The constraint that shaped it is
ADR-0024 §4's: the callback runs inside the child's flip reaction, where
no parent state exists, so it cannot attach parent-owned records — the
M7 root-outlet shape attaches fill events on the PARENT's fragment
(`attach_foreign`, "the parent's build is the only place both origins
exist"), and the branch-mount shape has no parent on the stack at mount
time. The M31–M35 lifts each grew the value family (text, attribute,
class, style-prop, whole-style) while events kept the denial, with the
protocol named in every carried-gaps list: "a record channel keyed per
branch mount".

## Decision

### 1. The records ride the callback as compile-time data; the mount holds them

One runtime surface and one callback-body growth. The event's record —
`(EventKind, HandlerId, delegate)` — is STATIC per fill: the handler id
is the parent's reaction id, a compile-time constant, exactly the
module-static budget ADR-0043 §1 already grants the closure ("the
closure can reference module-level parent statics … and nothing else").
So the record channel needs no signature change and no child-side
mirror: the generated closure mounts the skeleton (as before) and then
attaches each record through the new
[`Fragment::attach_forward`](lig_runtime::Fragment::attach_forward) on
the MOUNTED FILL'S OWN FRAGMENT — the per-branch-mount instance, the
channel's key. The host sees the same `attach` commit every handler
makes; the record rides the fill fragment, so a branch flip's teardown
drops it with the fill and the remount's callback re-attaches it on the
fresh fragment. `attach_forward` is idempotent per `(node, event)` (the
`mount_slot` bool convention): the value tick re-runs the callback
without a remount and must not duplicate the host commit.

### 2. Dispatch resolves through `Fragment::forward`; the parent's fire fn runs the handler

The record's handler id belongs to the PARENT's reaction set — marking
it in the child's dirty set would dispatch a foreign id through the
child's schedule (the one shape this workspace forbids everywhere). The
runtime therefore splits the two dispatch paths the way `attach` and
`attach_foreign` split ownership: `Fragment::forward(node, ev)` resolves
a forwarded record WITHOUT marking any local bit, and the driver calls
the owning unit's dispatch glue (`fire_{id}`) — the checked front whose
flush runs the parent's effect arm on the parent's state. The
`Fragment::dispatch` search never consults the forwarded table, so the
child's schedule is structurally unreachable from a parent-owned id.

### 3. The parent's effect joins the run dispatch; the build walk skips the fill

The fill's event reaction was already a normal parent reaction — but
armless (ADR-0045's "scheduled, never dispatched" set excludes the whole
branch-fill fragment family). The run-dispatch filter now carves the
event reactions of branch-fill fragments back IN: their run arms are the
standard effect arms (setter calls on the parent state), their fire fns
are the standard glue. The build-time attach walk keeps the dispatch-bit
marking (event-driven reactions must not run at build) but skips the
attach emission for branch-fill fragments — the fill does not exist at
build; the attach is the callback's, per mount. The delivered-value
read-set join (ADR-0045) excludes effects: a handler's reads do not
drive value delivery.

### 4. The boundary moves, it does not disappear

The admission predicate (`subtree_fill_admits`, the renamed
`subtree_binds_only`) admits event dynamics alongside the value family.
Refs and html keep the precise denial, with the reason redrawn for the
protocol ("the branch-fill callback mounts parent statics, applies
delivered values and attaches parent-owned event records only —
parent-authored html and refs keep the fail-closed denial"): the
callback cannot capture parent refs (ADR-0024 §4), and html is a host
capability the record channel does not carry. Every pre-existing gen
module stayed byte-identical through `lig fixtures gen` (D-8): a
unit without branch-fill events emits no attach section, no new fields,
no new reactions — the closure body grows only where a record exists.

## Consequences

- The `branch-fill-event` fixture (52 × 2 legs now) pins the shape: the
  callback's attach section, the parent-owned effect arm, and the
  unfilled twin; `lig fixtures verify` matches the committed canonical
  IR on both legs.
- The demo (`event_branch_fill_attaches_the_record_and_dispatches_through_the_parent`)
  and the `branch_fill_event` walkthrough pin the runtime story: the
  record resolves on the mounted fill, the dispatch rides the parent's
  fire fn, the forwarded record never marks the fill's own schedule,
  and the branch cycle re-attaches on the fresh mount.
- The budget ledger grows the `codegen_branch_fill_event` row (45
  rows), all enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  backstop keeps its message for html and refs, and every
  non-event-carrying branch fill generates byte-identically.
- Carried gaps unchanged: per-item⁸ lists (the one-level-per-milestone
  recipe), state-reading per-item conditions/binds/sources (the
  state→per-item fan-out), refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), `lig-taffy-profile` parked,
  `cargo vet` deferred.
