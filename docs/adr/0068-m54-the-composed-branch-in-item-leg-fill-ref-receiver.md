# ADR-0068: M54 — the branch-in-item leg's fill-ref receiver on a COMPOSED list body

- Status: accepted (M54)
- Deciders: compiler team
- Date: 2026-12-01

## Context

ADR-0067 (M53) delivered the branch-in-item leg's fill-ref receiver for the
DIRECT item replay's branch arm, and §5 carried the boundary honestly: "The
receiver rides the DIRECT item replay's branch arm (the `branch_use_build`/
`replay` helpers `emit_item_method` emits). A COMPOSED list body's reconcile
owns its own apply fn (the receiver-parameterized shape), so the pull's
moment is the composed apply's flip arm — a follow-up of its own. No
committed composed fixture carries the shape, so the codegen denies it
outright with a precise reason rather than silently mirroring an undelivered
ref." The M53 report's "Remaining gaps / risks" first bullet named the same
line, and the CHANGELOG M53 entry closed on it: "the composed reconcile's
own apply fn wires the pull in a follow-up." M54 is that follow-up — the
oldest named follow-up after the M53 direct receiver.

The receiver's pull already exists, spelled once for both reconciles:
`emit_item_method` emits `apply_item_f{body}` — the per-item apply fn whose
flip arm calls `branch_use_build_f{leg}_d{di}` (the build moment pull) and
whose replay re-pulls through `branch_use_replay_f{leg}_d{di}` — and it is
called for BOTH the direct reconcile (`emit_list_method`) and the composed
reconcile (`emit_list_method_composed`) with the same argument shape
(`#apply(f, h, it, i, …read, …legs, …nested, …legstore, …legref)`). The
denial lived in `emit_list_method_composed` alone — a single guard that
returned `CodegenError::Unsupported` when `leg_refs` was non-empty, so the
composed reconcile never threaded the per-item × per-mount ref store even
though the shared apply fn already pulled it.

Lifting the guard exposed two latent gaps the M52 "direct AND composed"
claim left scaffolded but uncompilable (no committed composed fixture
carried a branch-in-item leg use, so the path was never built): the composed
`legstore_params` declared a `&mut [T]` slice while the plan-arm mirrors
called `Vec::remove`/`Vec::insert` on it, and the composed `legref_*`
mirrors + `legref_args` referenced `self.#fname` while the composed
associated fn takes no `self`. The composed reconcile also never received
the leg ref stores as parameters at all (the run-arm call did not pass
them). M54 fixes the lift and the three latent gaps together — the composed
leg-use path compiles for the first time.

## Decision

### 1. Lift the composed denial; the receiver rides the shared `apply_item_f`

The `if !leg_refs.is_empty() { return Err(…) }` guard in
`emit_list_method_composed` is removed. The per-item × per-mount ref store
flows through the composed reconcile's already-emitted plan-arm mirrors
(insert `None`, move repositions, remove drops — the keyed plan's no-pull
discipline) and the composed apply call threads the ref store to the shared
`apply_item_f{body}`, whose flip arm pulls the capture at the build moment
and whose replay re-pulls per pass — exactly the direct M53 path, reached
through the composed reconcile's receiver-parameterized apply call. The
pull's moment stays the flip (the shared `apply_item_f`'s build arm); no
new pull site.

### 2. Thread the leg ref store as a `&mut Vec` param

The composed reconcile receives the per-item × per-mount ref store as
`#fname: &mut Vec<Option<NodeId>>` per leg-use ref site (`legref_params`),
and the run-arm call passes `&mut self.#fname` per ref (`legref_call_args`).
The plan-arm mirrors (`legref_{insert,move,remove,unkeyed_*}_mirrors`) call
`Vec::remove`/`Vec::insert` on the param (no `self`), and the apply arg
reborrow `&mut *#fname` lands a `&mut Vec` that deref-coerces to the shared
`apply_item_f`'s `&mut [Option<NodeId>]` slice param — the same shape the
direct reconcile's `&mut self.#fname` produces. This mirrors the body ref
params (`ref_params`, ADR-0064), which already rode the composed reconcile
as `&mut Vec` params.

### 3. Fix the composed leg instance store param (the M52 drift)

The composed `legstore_params` was a `&mut [Option<Child>]` slice, but the
plan-arm mirrors (`legstore_{insert,move,remove,unkeyed_*}_mirrors`) called
`Vec::remove`/`Vec::insert` on it — uncompilable. M54 changes the param to
`&mut Vec<Option<Child>>` (the keyed plan owns the insert/remove/move of
the per-item × per-mount instance store), and the apply arg reborrow
`&mut *#field` deref-coerces to the shared `apply_item_f`'s `&mut [Option<
Child>]` slice param (mirroring the direct reconcile's `&mut self.#field`).
The M52 "direct AND composed" claim is now backed by a compiling composed
fixture for the first time.

### 4. The branch-unmount drain joins the flatten discipline

The leg dispose emitter (`leg_disposes`) drains the leg instance stores on
a branch unmount (`self.#field.drain(..)`). The non-nested arm wrote
`for inst in self.#field.drain(..) { if let Some(c) = inst { … } }` — a
`manual_flatten` the nested arm already avoided (`for inst in
inners.into_iter().flatten()`). M54 rewrites the non-nested arm to
`for c in self.#field.drain(..).flatten() { … }`, matching the nested arm.
The branch-unmount drain of the leg ref store stays a carried gap (the
dispose emitter drains the instance stores but not the ref stores — the
M53 direct demo never exercised the unmount either).

## Consequences

- The parent-state channel's branch-in-item leg receiver story is complete
  on both reconciles: the direct M53 path and the composed M54 path deliver
  the capture per item × per mount through the same shared `apply_item_f`
  flip arm.
- D-8 untouched: the lift is strictly additive (gated on a composed
  branch-in-item leg fill ref); every pre-existing committed unit
  regenerates byte-identical, and the counter fixture's `gen_counter_bytes`
  stays 7666.
- The M52 "direct AND composed" claim is no longer drift: the composed
  leg-use path compiles (the `legstore_params` slice→`Vec` fix + the
  `legref` param threading).
- The boundary moves honestly: branch-in-item slot composition, reactive
  fill content, the cube-deeper item subtree, and the branch-unmount drain
  of the leg ref store keep their precise gaps (one mechanism per
  milestone).
