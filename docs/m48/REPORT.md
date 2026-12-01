# M48 milestone report — the ref lift for branch-fill content (the parent-state channel)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M47 report's carried bullet, the ref half)

A `ref={local}` bind in a branch-mount fill crosses from fail-closed to
delivered: `ref={mark}` (Solid) and `ref="mark"` (Vue) on fill content
compile everywhere the text/attr/class/style-prop/whole-style/event/html
fills compile, and the captured node reaches the parent's `Ctx` field
through the parent-state channel (ADR-0062) — the one direction the
coordination had not carried:

- **The capture mirror lives on the fill fragment — the callback
  records, the parent pulls.** A ref IS a write into a parent `Ctx`
  field (`ref_{name}: NodeId`, the M7 contract), and the callback cannot
  touch parent state (ADR-0024 §4). The channel splits the write in two:
  the generated callback's capture section records the mounted fill
  hole's node on the fill's own fragment (`Fragment::capture_ref`,
  overwrite-per-slot — the value tick re-runs the callback without a
  remount and re-records the same node), and the parent's own generated
  code pulls it (`Fragment::captured_ref`) into the field. The mirror
  dies with the fill (the ADR-0054 record discipline, pointed the other
  way: the captured NODE is the data, and it travels child → parent).
- **The pull rides the parent's own two moments.** The build body pulls
  right after the child's field initializer (the child's build-time
  branch mount has already run the callback, so the capture is recorded);
  the prop-pass arm re-pulls right after its `flush(&mut child, h)` — a
  flip inside that flush re-recorded the capture on the fresh fill, so
  the fields land on the fresh nodes in the same arm. The read walk
  (`branch_fill_read_expr` over `branch_fill_path_slots`) mirrors the
  `collect_branch_outlets` traversal — the child unit field's fragment,
  the branch-slot path to the outlet's owner If, the outlet's own fill
  slot — the same steps the callback's `b` receiver takes, so capture and
  pull can never disagree.
- **Staleness is bounded and pinned, not hidden.** A child-driven
  branch cycle tears the fill (and its mirror) down with the branch; the
  remount's callback re-records the fresh hole's node; the parent's
  field holds the previous mount's node until the outlet's next delivery
  re-pulls it onto the fresh one — the direct path's own
  stale-until-recapture discipline (its branch refs re-capture only when
  the mounting arm runs), made precise and pinned by the demo.
- **The boundary moves, it does not disappear.** `subtree_fill_admits`
  admits `DynamicKind::Ref`; a non-local ref keeps the generic denial
  ("ref must be a local binding in v1"); a ref in a per-mount use's
  branch-fill — a use on a branch leg or a list body, whose instance is
  an `Option`/item slot the pull walk cannot address — keeps a precise
  denial of its own; the backstop's reason is redrawn for the protocol.
  No frontend change: `ref={mark}`/`ref="mark"` lower everywhere already;
  the boundary lived in the codegen alone.

## Design decisions (ADR-0062)

- The capture mirror over a callback-local write: the values channel
  (ADR-0045) delivers EVALUATED data parent → child, the record channel
  (ADR-0054) attaches child-side records whose ids are compile-time
  parent constants; neither carries a node child → parent. The mirror on
  the fill fragment reuses the record channel's die-with-the-fill
  lifecycle for the reverse direction and adds exactly two `Fragment`
  methods — no channel growth, no signature change, no child-side
  schedule contact (the pull is the parent's own code).
- The pull over a dispatch-style notification: the child cannot mark a
  parent reaction (the one shape this workspace forbids everywhere,
  ADR-0054 §2), and the host commit vocabulary carries no mailboxes. The
  parent already owns every moment it needs: its build (after the child
  builds) and its prop-pass arm (after the child flushes) — the pull
  rides both, and the boundary names the gap between them.
- Walk-derived keys over channel-carried names: the capture slot is the
  position in `fill_deliver_refs`, the same walk on both ends — the
  attribute/whole-style/html lifts' discipline ("the KEY never crosses
  the channel — the walk-derived positions carry it").

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 62 green (60 at
  M47) — the new `child_branch_outlet_fill_with_ref_compiles_and_pulls_
  the_capture` pins the plan's acceptance (quoting the M47 report's
  carried line): the fill compiles, the callback records the mounted
  hole, the parent declares the ref field and pulls through the child's
  fill container, and the value tick still passes the mirrors. The
  M29-era boundary pin flipped with the boundary
  (`child_branch_outlet_fill_with_ref_compiles_through_the_capture_
  mirror` — the same shape now compiles), and
  `ref_on_a_per_mount_use_branch_fill_stays_denied` pins the denial that
  stays.
- Runtime (`cargo test -p lig-runtime`): 62 green — `fill_ref_captures_
  record_and_read_per_slot` pins the mirror: per-slot record/read,
  overwrite-in-place idempotence, independent slots.
- Fixture: `branch-fill-ref` (both frontend legs, 60 × 2 legs now) — the
  html-lift shape with a text bind AND `ref={mark}`/`ref="mark"` in the
  fill; `lig fixtures verify` matches the committed canonical IR on both
  legs, and every pre-existing committed contract regenerated
  byte-identical through `lig fixtures parity-gen` (D-8) — the ref
  fixture is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 47 tests (46 at
  M47) — the new `ref_branch_fill_records_and_pulls_the_capture_through_
  the_branch_cycle` drives the whole lifecycle on the mock host:
  the build pull landing the capture, the re-delivery re-pull with zero
  rebuilds, the child-driven cycle leaving the field stale until the
  next delivery's re-pull lands the fresh node (asserted both ways),
  and the unfilled twin keeping its fallback.
- Example: `cargo run -p compile-clean --example branch_fill_ref` — the
  mount → re-delivery → branch cycle → twin walk printed step by step
  (the pull rides `Fragment::captured_ref` through the child's fill
  container).
- Bench: `codegen/branch-fill-ref` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 52
  (53 rows now; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- Refs on per-mount uses' branch-fills keep the precise denial (the
  pull walk has no receiver for an `Option`/item-slot instance; a real
  per-item parent-state protocol stays unstarted).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
