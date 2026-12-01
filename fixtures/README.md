# Conformance fixtures (§4)

Each fixture directory is a behavior contract, named for the Vapor behavior it
pins. Since M2, the full triple form is mandatory:

```
fixtures/conformance/<behavior>/
  input.solid.tsx     # Solid frontend input
  input.vue           # Vue SFC input (the M2 leg)
  expected.ir.json    # canonical View IR v5 — the shared contract both
                      # frontends must produce
```

## The two-leg parity contract (M2)

`lig fixtures verify` checks **both legs** of every fixture:

- the **Solid leg** byte-compares against the committed `expected.ir.json`
  (trailing-newline tolerant, everything else byte-exact);
- the **Vue leg** compares against the same contract modulo the
  **parity-ignored fields** (§6.4, ADR-014): the `frontend` header, the
  source-file identity (`source_files[].path`/`hash`), and every span (expr
  spans, dynamic spans, lint positions, the span table). Ids, `reads`,
  fragment `children`, strings, templates, styles, and reactions must be
  identical.

A missing `input.vue` fails the gate: parity is claimed only when a fixture
has both legs and the harness is green on both.

Vue-leg conventions (ADR-014): every leg names its component with
`defineOptions({ name })` to match the Solid function name (`counter`'s leg
exercises the file-stem fallback instead); `ref` names align with the Solid
leg's `setX` destructures because template assignments synthesize
`set<State>` model fns; the `v-for` item/index and destructured prop names
match the Solid leg's bindings (the names ride the canonical `strings`
table).

## Behavior fixtures (67)

| Fixture | Behavior pinned |
| --- | --- |
| `array-update` | list state updated through a spread (`[...tags, "hot"]` → `arr.concat`) in an event handler |
| `class-binding` | dynamic `class` (incl. ternary expression) |
| `component-use` | component use + default-slot fill (multi-section Vue module: Panel + App) |
| `counter` | signal + memo + delegated click + `Show`-shape `v-if` + static class + style consts |
| `delegated-events` | multiple delegated events, setter calls, pure builtins |
| `destructure-props` | destructured prop declaration + prop reads |
| `dynamic-attribute` | dynamic attribute (`src`) |
| `dynamic-style` | mixed style object → per-property `StyleProp` dynamics + `LIG-W102` + const fold |
| `effect-log` | `createEffect`/`watchEffect` reaction (post tier, read-masked) |
| `effect-multi` | multi-statement effect bodies (M6): a two-statement `createEffect`/`watchEffect` block → two post-tier reactions with per-statement reads |
| `event-object` | `$event.currentTarget.value` payload flow |
| `for-index` | getter-only list signal + `<For>`/`v-for` index accessor |
| `for-event` | per-item event dispatch (M15): an `onClick`/`@click` handler DIRECTLY on the `<For>`/`v-for` body — one Attach commit per fresh item at its own node, index-addressed dispatch through the generated per-item fire fn with the item substituted into the handler body, keyed moves re-locate the handler record without re-attaching, removals dispose it with the item's slab, and stale indices are no-ops |
| `for-event-composed` | per-item event dispatch on composed list bodies (M17): the same direct handler, with the `<For>`/`v-for` hanging inside a `Show`/`v-if` branch — the composed reconcile's receiver-parameterized insert arms attach per fresh item, the fire fn dispatches through the source, and a branch cycle (unmount → remount) disposes and re-attaches the records per mount (the mount mark re-runs the list's reconcile into the fresh table) |
| `for-event-item-branch` | branch-in-item events: a keyed item body's `Show` legs (then + fallback) mount per item and dispatch through the leg fire fns (M27) |
| `for-event-cube` | cube-list events: a keyed inner `For` on the NESTED body mounts per inner item on the li's own list table and dispatches through the index-triple fire fns (M30) |
| `for-event-quad` | quad-list events: a keyed inner `For` on the DOUBLY-NESTED body mounts per cube item on the div's own list table and dispatches through the index-quad fire fns (M36) |
| `for-event-penta` | penta-list events: a keyed inner `For` on the QUADRUPLY-NESTED body mounts per quad item on the p's own list table and dispatches through the index-quint fire fns (M37) |
| `for-event-hexa` | hexa-list events: a keyed inner `For` on the QUINTUPLY-NESTED body mounts per penta item on the section's own list table and dispatches through the index-hexa fire fns (M38) |
| `for-event-hepta` | hepta-list events: a keyed inner `For` on the SEXTUPLY-NESTED body mounts per hexa item on the span's own list table and dispatches through the index-hepta fire fns (M39) |
| `for-event-octo` | octo-list events: a keyed inner `For` on the SEPTUPLY-NESTED body mounts per hepta item on the b's own list table and dispatches through the index-oct fire fns (M41) |
| `for-event-nono` | nono-list events: a keyed inner `For` on the OCTUPLY-NESTED body mounts per octo item on the i's own list table and dispatches through the index-non fire fns (M42) |
| `for-event-dec` | dec-list events: a keyed inner `For` on the NONUPLY-NESTED body mounts per nono item on the em's own list table and dispatches through the index-dec fire fns (M43) |
| `for-event-undec` | undec-list events: a keyed inner `For` on the DECUPLY-NESTED body mounts per dec item on the u's own list table and dispatches through the index-undec fire fns (M44) |
| `for-event-dodec` | dodec-list events: a keyed inner `For` on the UNDECUPLY-NESTED body mounts per undec item on the u's own list table and dispatches through the index-dodec fire fns (M45) |
| `for-event-tredec` | tredec-list events: a keyed inner `For` on the DODECUPLY-NESTED body mounts per dodec item on the u's own list table and dispatches through the index-tredec fire fns (M46) |
| `for-event-nested` | nested-list events: a keyed item body's keyed inner `For` mounts per outer item on the item's own list table and dispatches through the index-pair fire fns (M28) |
| `for-composed-content` | the composed-content owner-direct lift (M18): a fill carried into a branch-mounted child holds a keyed `For`/`v-for` whose body carries BOTH the per-item handler AND a nested outlet with an item-bound fallback — the fill mounts into the fresh instance at branch mount (the per-mount fill assembly), the composed reconcile's receiver-parameterized insert arms attach per fresh item, the shared replay mounts the fallback per item and re-applies its item-bound binds, keyed rotations move the same slabs without rebuilds or re-attaches, removals dispose with the item, and the branch cycle rebuilds everything per mount |
| `for-keyed` | keyed list reconciliation (M5): `<For key={(t) => t}>` / `v-for … :key="t"` — identity keys on both legs, `plan_keyed` LIS-stable moves in the generated unit |
| `for-list` | `<For>` mount over a list signal |
| `list-component` | per-item component identity in keyed lists (M13): a `<Badge count={t} />` inside a keyed `<For>`/`v-for` body — the generated `Vec<Option<Badge>>` store mirrors the keyed plan (inserts build + attach into the item's hole, removes dispose, moves reposition the same instance), and the per-item replay drives each instance's props |
| `list-slot` | per-item slot assembly in keyed lists (M14): a `<Slot name="row">` with an item-bound fallback directly on a keyed `<For>`/`v-for` body — every live item mounts the fallback into its outlet hole through the per-item replay (`mount_slot`, idempotent) with the item text bound, moves relocate the same mounted content without rebuilds, and removals dispose it with the item |
| `map-children` | `.map` child expression (unkeyed list; the Vue leg uses `v-for`) |
| `map-keyed` | keyed `.map` children (M6): `key={item}` on the mapped element / `:key="item"` on the `v-for` element — the key stripped from the item fragment, `ForIr.key = Local(item)` |
| `memo-derived` | `createMemo`/`computed` read in a text hole |
| `show-conditional` | `Show` with `fallback` / `v-if`/`v-else` at the template root |
| `show-else` | the else leg (M11): `fallback`/`v-else` content mounts when the condition is false — a dynamic bind on the else branch walks its branch ctx like its then twin, and a component use on the else branch rebuilds per mount (`Option<Child>`), inserts its root into the branch hole, and disposes on the flip back |
| `slots-branch-component` | per-mount component identity in content branches (M10): a `<Badge count={n()} />` inside an If branch on the header fill — the badge builds as App's `Option<Badge>` field, inserts into the branch's component hole, initializes through the mount marking, disposes on unmount, and rebuilds fresh on remount (a late write lands on the next mount) |
| `slots-branch-outlet` | branch-time slot assembly (M10): two use sites fill `header` with a div carrying a `<Slot name="inner">` inside an If branch — one fills `inner` (mounted when the branch mounts, through the composed accessor chain), the other leaves it unfilled (the outlet's own fallback mounts with the branch) |
| `slots-component` | component-in-content (M9): a fill carrying a `<Badge count={n()} />` use — the grandchild builds as the content author's field, inserts into the mounted content's component hole, and receives reactive props through the content author's prop-pass arm; the default `<Slot />` outlet carries the element-children fill |
| `slots-dynamic` | dynamic slot content (M7): a fill carrying a live text bind + a delegated event and a fallback carrying its own text bind — slot-scoped run arms address the mounted content (`slot_fill_mut`/`slot_fallback_mut`), the fill event attaches across slabs (`attach_foreign`), and the fallback bind initializes through the parent-driven init-flush |
| `slots-named` | named slots + fallback (M6): `<slot name="header">`/`<Slot name="header">` outlets with `<em>` fallback, `<template #header>` / element-valued-prop fills, two use sites in one parent (fill on one, fallback on the other) |
| `slots-nested` | nested outlets (M9): a fill carrying a `<Slot name="inner">` outlet on two use sites — one fills `inner` (mounted at content-mount time through the composed `slot_fill_mut` → `slot_fill_mut` walk), the other leaves it unfilled (the outlet's own fallback mounts through the `slot_fallback_mut` accessor); binds on both initialize at build and track updates through the composed walks |
| `slots-structural` | structural slot content (M8): a fill carrying an If with a disjoint-read bind (the mount-marking pin) and a keyed For; the unfilled outlet mounts the child's structural fallback, whose branch initializes through the subtree-wide init-flush |
| `v-model` | `v-model` two-way binding (M6): `<input v-model="email" />` on the Vue leg vs the explicit `value`/`onInput` pair on the Solid leg — byte-equal IR |
| `static-template` | fully static subtree → template inlining, zero dynamics |
| `style-object` | static style object → const style profile |
| `template-ref` | template refs on the Vue leg (M12): `ref="box"` / `:ref="box"` binding an element to a placeholder local (`let box;` in `<script setup>`) — the same `Ref` dynamic the Solid leg's `ref={box}` lowers to, no state for the name, the capture into the generated `ref_box: NodeId` field |
| `ternary-child` | conditional child with element branches (`branch_N` naming, both frontends) |
| `per-mount-fill-ref` | per-mount fill refs (M25): a `ref={mark}` / `ref="mark"` inside the fill of a BRANCH-mounted `Panel` use — the fill content mounts with the branch (M18), and the ref captures at mount time through the guarded leg walk (the build body never reads the `Option` field); a remount cycle re-captures into the fresh node |
| `per-mount-nested-fill-ref` | the mount walk's recursive capture walk (M26): a `ref` inside a NESTED outlet's fill of a BRANCH-mounted `Panel` use — the nested fill itself mounts with the branch through the guarded `slot_fill` → `slot_fill` chain (pre-M26 nothing mounted it), the nested bind goes live through the composed run arm, and the PARENT's ref field captures the freshly mounted nested fill hole per mount |
| `branch-fill-child` | branch-mount fill coordination (M29): a use-site fill for an outlet inside the CHILD's own `Show`/`v-if` branch — the fill mounts at branch-mount time through the `BranchFill` callback the use site passes on the props channel (statics or text binds; other reactive shapes keep one precise denial), the branch cycle re-invokes it on the fresh mount, and the unfilled second use keeps the outlet's own fallback |
| `branch-fill-reactive` | the state-carrying branch-fill protocol (M31, ADR-0045): the same shape with `{count()}`/`{{ count }}` in the fill — the parent evaluates the bind in its prop-pass arm and delivers the value through the child's per-outlet mirrors, the branch-mount arm mounts the fill AND applies the delivered values, re-delivery re-applies through the outlet's value tick, and the unfilled second use keeps the outlet's own fallback |
| `branch-fill-attr` | the attribute lift for branch-fill content (M32, ADR-0046): the same shape with `data-count={count()}`/`:data-count="count"` in the fill — the parent delivers the evaluated value as `FillVal::Num` through the same mirrors, the callback arm writes it under the bind's key (`set_attr`), re-delivery re-applies through the value tick, and the unfilled second use keeps the outlet's own fallback; class/style binds and events keep the precise denial |
| `branch-fill-class` | the class lift for branch-fill content (M33, ADR-0047): the same shape with `class={cls()}`/`:class="cls"` in the fill — the parent delivers the evaluated name as `FillVal::Str` through the same mirrors, the callback arm writes it on the fill hole (`set_class`), re-delivery re-applies through the value tick, and the unfilled second use keeps the outlet's own fallback; style binds and events keep the precise denial |
| `branch-fill-style` | the style lift for branch-fill content (M34, ADR-0048): the same shape with `style={{ color: color() }}`/`:style="{ color: color }"` in the fill — the parent delivers the evaluated value as `FillVal::Str` through the same mirrors, the callback arm writes it under the walk-derived prop id (`set_style_dyn`), re-delivery re-applies through the value tick, and the unfilled second use keeps the outlet's own fallback; whole-style binds and events keep the precise denial |
| `branch-fill-whole-style` | the whole-style delivery protocol for branch-fill content (M35, ADR-0049): the same shape with `style={theme()}`/`:style="theme"` in the fill — one string-typed expression carrying the whole style — the parent delivers the style text as `FillVal::Str` through the same mirrors, the callback arm applies it wholesale (`set_style_str`), re-delivery re-applies through the value tick, and the unfilled second use keeps the outlet's own fallback; events keep the precise denial |
| `branch-fill-event` | the event lift for branch-fill content (M40, ADR-0054): the same shape with `onClick={() => setTag("y")}`/`@click="tag = 'y'"` on the fill — the callback attaches the parent-owned record through the record channel keyed per branch mount (`Fragment::attach_forward` on the mounted fill, the parent's `HandlerId` as compile-time data), dispatch resolves through `Fragment::forward` and rides the PARENT's fire fn, the attach is idempotent per mount, and the unfilled second use keeps the outlet's own fallback; refs keep the precise denial |
| `branch-fill-html` | the html lift for branch-fill content (M47, ADR-0061): the same shape with `innerHTML={rich()}`/`v-html="rich"` in the fill — one string-typed expression whose value IS the html text — the parent delivers it as `FillVal::Str` through the same mirrors (the whole-style spelling, ADR-0049), the callback arm applies it wholesale (`Fragment::set_html`, the html run arm's spelling — the profile tier was decided at admission: web lints LIG-W105 and lowers, layout keeps LIG-E117), re-delivery re-applies through the value tick, and the unfilled second use keeps the outlet's own fallback; the ref half rides the parent-state channel (ADR-0062, `branch-fill-ref`) |
| `branch-fill-ref` | the ref lift for branch-fill content (M48, ADR-0062): the same shape with a text bind AND `ref={mark}`/`ref="mark"` in the fill — the callback's capture section records the mounted fill hole's node on the fill's own fragment (`Fragment::capture_ref`, overwrite-per-slot idempotence), the parent's own code pulls it (`Fragment::captured_ref` through the child's fill container: the build pull after the child built, the prop-pass arm's re-pull after each delivery's flush), a child-driven branch cycle re-records the capture on the fresh skeleton and the next delivery lands it in the parent's field, and the unfilled second use keeps the outlet's own fallback |
| `branch-leg-fill-ref` | the branch-leg receiver of the parent-state channel (M49, ADR-0063): the SAME ref-in-fill shape on a use that sits ON a branch leg (`<Show>`/`v-if` wraps the `Panel` use) — the mounting arm's leg walk pulls the capture guarded on the `Option` instance field right after the child's build (the M25 spelling; the build pull of the direct path has no receiver here), the delivery arm re-pulls after each flush through the guard binding, an App-driven branch cycle re-pulls AT MOUNT, a child-driven cycle leaves the field stale until the next delivery's re-pull (the ADR-0062 staleness discipline, per mount), and the direct-use twin keeps the outlet's own fallback; the per-item shapes (a list body, a branch-in-item leg, a deeper item subtree) keep one precise denial |
| `item-fill-ref` | the item-slot receiver of the parent-state channel (M50, ADR-0064): the SAME ref-in-fill shape on a use that IS a list body (`<For>` wraps the `Panel` use, `ref={mark}`/`ref="mark"` in the fill) — the M13 store gains its ref contract (a per-item `Vec<Option<NodeId>>` keyed per use site, `ref_{name}_f{owner}_d{dyn}`), the reconcile's mirrors keep it in lockstep with the instance store (insert sizes the slot and pulls through the fresh instance's fill container, move repositions with the LIS-stable instance, remove drops the entry), the replay re-pulls per reconcile, and the deeper per-item shapes (a branch-in-item leg, a nested item subtree) keep one precise denial |
| `nested-item-fill-ref` | the nested item-slot receiver of the parent-state channel (M51, ADR-0065): the SAME ref-in-fill shape on a use that IS a NESTED list's body (`<For>` inside the `For` body wraps the `Panel` use, `ref={mark}`/`ref="mark"` in the fill) — the M13 store squared (`Vec<Vec<Option<Child>>>`, outer index × inner index) gains its ref contract (`Vec<Vec<Option<NodeId>>>`), the outer reconcile's plan ops mirror the outer dimension (insert sizes the inner vec, move repositions it whole, remove drains it with the item), the inner reconcile takes the per-outer-item slices as params (the M27 plumbing), and the inner replay re-pulls per inner item; the branch-in-item leg's receiver and the cube-deeper item subtree keep one precise denial each |
| `item-branch-component` | the branch-in-item component lift (M52, ADR-0066): a use on EACH leg of an item branch (`<Show when={n.length > 1} fallback={<Badge/>}><Panel/></Show>` inside the `For` body / `v-for` + `v-if` + `v-else` on the component elements) — the frontends lift the M13 "branch-in-item composition is the follow-up" denial, the per-item × per-mount store (`Vec<Option<Child>>` per leg use) rides the item replay's branch arm (the flip builds + attaches + stores, the transition disposes both legs' instances), the keyed plan mirrors the stores WITHOUT building (insert slots `None`, remove tears down, move repositions), and the per-item props re-apply per replay pass; state-reading props, reactive fills, slot composition, leg-of-leg subtrees, and the fill-ref receiver keep one precise denial each |
| `item-branch-fill-ref` | the branch-in-item leg's fill-ref receiver (M53, ADR-0067): a `ref="mark"`/`ref={mark}` in the `#body` fill of the then leg's `Panel` use on a keyed `v-for`/`For` body (`<Show when={n.length > 1} fallback={<Badge/>}><Panel body={<b ref={mark}>hit</b>}/></Show>` / `v-for` + `v-if` + `v-else`) — the per-item × per-mount ref store (`ref_{name}_f{leg}_d{di}`: `Vec<Option<NodeId>>`, one slot per item) mirrors the M52 instance store, the keyed plan mirrors it WITHOUT pulling (insert `None`, move repositions, remove drops), the `branch_use_build` helper pulls at the flip (the instance builds per item × per mount, not at the reconcile insert), and `branch_use_replay` re-pulls per pass; the leg surface widens by exactly the ref receiver's reach (`ref`-only fills atop statics admit, reactive binds stay denied); slot composition, reactive fills, and the cube-deeper item subtree keep one precise denial each (the composed-leg fill ref admits since M54, see `item-branch-fill-ref-composed`) |
| `item-branch-fill-ref-composed` | the branch-in-item leg's fill-ref receiver on a COMPOSED list body (M54, ADR-0068): the SAME `ref="mark"`/`ref={mark}` in the `#body` fill of the then leg's `Panel` use on a keyed `v-for`/`For` body, but the `<For>`/`v-for` lives on the mounted then-leg of an outer `Show when={on}`/`v-if="on"` (the M8 list-in-branch shape) — the composed reconcile's guard that denied non-empty `leg_refs` is lifted, the per-item × per-mount ref store threads as a `&mut Vec<Option<NodeId>>` param (the run arm passing `&mut self.#fname`), the keyed plan mirrors it WITHOUT pulling (insert `None`, move repositions, remove drops — the parity plumbing ADR-0067 scaffolded), and the shared `apply_item_f` flip arm pulls the capture at the build moment with `branch_use_replay` re-pulling per pass; the composed `legstore_params` is fixed slice→`Vec` (the M52 "direct AND composed" claim compiles for the first time); slot composition, reactive fills, the cube-deeper item subtree, and the branch-unmount drain of the leg ref store keep one precise gap each |
| `item-branch-slot` | the branch-in-item slot outlet (M55, ADR-0069): a `<Slot name="row">`/`<slot name="row">` outlet on the then leg of a `Show`/`v-if` inside a keyed `For`/`v-for` body (`<Show when={n.length > 1} fallback={<i class="mini">short</i>}><Slot name="row"><i class="row">{n}</i></Slot></Show>` / `v-for` + `v-if` + `v-else`) — the frontends lift the M14 "branch-in-item composition is the follow-up" denial, the flip mounts the leg (`mount_branch`), then mounts the outlet's own fallback onto the leg's branch fragment per item × per mount (`branch_mut().mount_slot`, idempotent) and applies the fallback's item-bound binds, the per-item replay re-applies them through `slot_fallback_mut` (`branch_slot_build`/`branch_slot_replay` helpers, keeping the shared `apply_item_f`'s cyclomatic budget untouched), and the branch unmount's `teardown` recurses into the slot (no new dispose site); the content list body's branch-in-item slot outlet, reactive fills, and the cube-deeper item subtree keep one precise denial each |

## Rules

- **Golden files**: `expected.ir.json` is regenerated only with
  `lig fixtures parity-gen` and reviewed like code — it *is* the
  executable definition of the frontend contract.
- **A new frontend feature requires a new fixture before the lowering
  merges** (draft V.6 policy, kept), on **both legs**.
- **Fail-closed**: a fixture that stops lowering (any `LIG-E001`) fails the
  harness; there is no "expected error" escape.
- **The Vue leg is not a translation of the Solid leg's text** — it is the
  idiomatic Vue spelling of the same UI, and the harness proves both spell
  the same canonical IR.
