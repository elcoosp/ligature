//! Codegen contract tests: byte-reproducibility (D-8), shape checks against
//! §9.2, and the fail-closed subset boundaries.

use lig_codegen::generate_component;
use lig_parse_solid::tests_support::COUNTER_TSX;

fn counter_code() -> String {
    let module = lig_parse_solid::lower_module(COUNTER_TSX, "counter.tsx").expect("lower");
    let unit = generate_component(&module, lig_core::id::ComponentId::new(0)).expect("codegen");
    unit.text
}

#[test]
fn counter_generates_with_expected_shape() {
    let text = counter_code();
    assert!(text.contains("pub struct Counter {"), "{text}");
    assert!(text.contains("pub count: i64"));
    assert!(text.contains("pub doubled: i64"));
    assert!(text.contains("pub fn build(h: &mut dyn Host, props: CounterProps) -> Self"));
    assert!(text.contains("impl ::lig_runtime::Reactions for Counter"));
    assert!(text.contains("pub fn set_count"));
    assert!(text.contains("TPL_T"));
    assert!(text.contains("AnchorStep::Down"));
    // the memo gate (§7.2 equality-gated memos)
    assert!(text.contains("if next != self.doubled"));
}

#[test]
fn counter_codegen_is_byte_reproducible() {
    let a = counter_code();
    let b = counter_code();
    assert_eq!(a, b, "two generations must be byte-identical (D-8)");
}

#[test]
fn event_glue_dispatches_through_the_checked_flush_loop() {
    let text = counter_code();
    assert!(text.contains("pub fn fire_"), "{text}");
    assert!(text.contains("ev: &::lig_runtime::EvData"), "{text}");
    assert!(text.contains("EventKind::Click"), "{text}");
    // The generated dispatch glue is the checked front (failure as data):
    // every fire fn hands the convergence loop to `flush_checked` and
    // reports the typed LIG-E401 `CycleError` to the caller instead of
    // panicking inside the event (the M21 known gap — "rewiring the
    // generated calls is a codegen milestone coupled to a D-8 regen").
    assert!(
        text.contains(") -> Result<(), ::lig_runtime::CycleError> {"),
        "fire fns surface the checked front: {text}"
    );
    assert!(
        text.contains("::lig_runtime::flush_checked(self, h)"),
        "fire bodies call the checked path: {text}"
    );
    // The panicking free `flush` stays build-time-only: the glue never
    // calls it (the prop-pass and build arms keep the panicking front).
    let fire_block = text
        .split("pub fn fire_1(")
        .nth(1)
        .and_then(|rest| rest.split("pub fn build").next())
        .expect("fire fn emitted")
        .to_string();
    assert!(
        !fire_block.contains("::lig_runtime::flush("),
        "fire fns never call the panicking flush: {fire_block}"
    );
}

#[test]
fn schedule_is_a_program_constant() {
    let text = counter_code();
    assert!(
        text.contains("static Counter_SCHEDULE: ::lig_runtime::Schedule"),
        "{text}"
    );
    assert!(text.contains("order: &["));
    assert!(text.contains("writes: &["));
}

#[test]
fn props_generate_a_props_struct_and_setter() {
    let src = r"export function Greet({ name }: { name: string }) {
  return <p>{name}</p>;
}
";
    let module = lig_parse_solid::lower_module(src, "greet.tsx").expect("lower");
    let unit = generate_component(&module, lig_core::id::ComponentId::new(0)).expect("props (M1)");
    // §7.6: props are plain struct fields; the parent passes a <Name>Props.
    assert!(unit.text.contains("pub struct GreetProps"), "{}", unit.text);
    assert!(unit.text.contains("pub name: ::alloc::string::String"));
    assert!(unit.text.contains("props.name"));
    // §7.6: setters are the only write path.
    assert!(unit.text.contains("pub fn set_name"));
}

#[test]
fn snapshot_counter_generated_code() {
    let text = counter_code();
    insta::assert_snapshot!("counter_generated", text);
}

/// M22: the emitter records the §9.4 link table — every reaction/template
/// marker gets its exact byte offset in the final (prettyplease) text,
/// sorted by offset, one entry per recorded name. Consumers never text-scan.
#[test]
fn link_table_records_exact_marker_offsets() {
    let module = lig_parse_solid::lower_module(COUNTER_TSX, "counter.tsx").expect("lower");
    let unit = generate_component(&module, lig_core::id::ComponentId::new(0)).expect("codegen");
    assert!(
        !unit.links.links.is_empty(),
        "the recorded link table must not be empty for the counter"
    );
    assert_eq!(
        unit.links.links.len(),
        unit.links.reactions.len() + unit.links.templates.len(),
        "one recorded link per reaction and template marker"
    );
    // Strictly ascending offsets — the map's positional order.
    assert!(
        unit.links
            .links
            .windows(2)
            .all(|w| w[0].generated_offset < w[1].generated_offset),
        "recorded links must be sorted by generated offset: {:?}",
        unit.links.links
    );
    // Every offset anchors its own marker — exact, not scanned at consume time.
    for link in &unit.links.links {
        let at = &unit.text[link.generated_offset as usize..];
        assert!(
            at.starts_with("const ") || at.starts_with("static "),
            "offset {} for ordinal {} does not anchor a marker: {at:.40}",
            link.generated_offset,
            link.ir_ordinal
        );
    }
    // Reactions carry their own ids; templates ride above DYNAMIC_BASE.
    for (rx, _name) in &unit.links.reactions {
        assert!(
            unit.links.links.iter().any(|l| l.ir_ordinal == *rx),
            "reaction r{rx} missing from the recorded table"
        );
    }
    for (tid, _name) in &unit.links.templates {
        let ordinal = lig_codegen::DYNAMIC_BASE + *tid;
        assert!(
            unit.links.links.iter().any(|l| l.ir_ordinal == ordinal),
            "template t{tid} missing from the recorded table"
        );
    }
}

/// M22: module-level generation aggregates the table across components —
/// every component's markers are recorded in the one generated text.
#[test]
fn link_table_covers_every_component_marker_in_a_module() {
    let src = include_str!("../../../fixtures/conformance/slots-component/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "slots-component.tsx").expect("lower");
    let generated = lig_codegen::generate_module(&module).expect("module codegen");
    assert_eq!(
        generated.links.links.len(),
        generated.links.reactions.len() + generated.links.templates.len(),
        "one recorded link per reaction and template marker across the module"
    );
    for link in &generated.links.links {
        let at = &generated.text[link.generated_offset as usize..];
        assert!(
            at.starts_with("const ") || at.starts_with("static "),
            "module offset {} for ordinal {} does not anchor a marker: {at:.40}",
            link.generated_offset,
            link.ir_ordinal
        );
    }
}
#[test]
fn spill_path_emits_exact_per_bit_masks_and_writes_hi() {
    // A synthetic 70-reaction component: one signal read by 70 effects. The
    // init masks must be exact per bit (low word full, spill word 0b111111),
    // and the schedule carries a (zeroed) writes_hi row — the M3 dispatch
    // refinement over the former mark-everything spill path.
    use lig_ir::expr::{Expr, Lit};
    use lig_ir::fragment::{ComponentDecl, FragmentIr, StateDecl, StateKind};
    use lig_ir::module::{ReactionDecl, ReactionKind, Tier};

    let mut m = lig_ir::ViewModule::new(lig_ir::Frontend::Solid);
    let tpl = m.intern_template(lig_ir::template::TemplateIr::new(
        lig_ir::template::NodeIr::Marker,
    ));
    let name = m.strings.intern("Big");
    let root = m.push_fragment(FragmentIr {
        name,
        template: tpl,
        dynamics: vec![],
        children: vec![],
        props: vec![],
        returns: vec![],
    });
    m.components.push(ComponentDecl {
        name,
        root,
        props: vec![],
    });
    let count = m.strings.intern("count");
    let init = m.insert_expr(Expr::Lit(Lit::Int(0)));
    m.states.push(StateDecl {
        name: count,
        owner: root,
        kind: StateKind::Signal,
        ty: lig_ir::Ty::Int,
        init: Some(init),
    });
    for i in 0..70 {
        let body = m.insert_expr(Expr::Lit(Lit::Int(i)));
        m.reactions.push(ReactionDecl {
            kind: ReactionKind::Effect { tier: Tier::Post },
            reads: vec![count],
            writes: vec![],
            body,
            owner: root,
        });
    }
    let unit = generate_component(&m, lig_core::id::ComponentId::new(0)).expect("codegen");
    let text = unit.text;
    assert!(
        text.contains("const Big_N_REACTIONS: usize = 70usize;"),
        "{text}"
    );
    assert!(
        text.contains("writes_hi: &["),
        "schedule carries the spill row: {text}"
    );
    assert!(
        text.contains("mark_mask(0xffffffffffffffff)"),
        "low init word is exact: {text}"
    );
    assert!(
        text.contains("mark_spill_word(0, 0x3f)"),
        "spill init word is exact (70 − 64 bits): {text}"
    );
    assert!(text.contains("const Big_R69_FX: u8 = 69u8;"), "{text}");
}
#[test]
fn ref_captures_split_by_addressing_context() {
    // M7: a ref captures the hole NodeId of the fragment it lives on. The
    // four addressing contexts emit four capture phases: direct refs in the
    // build body, fill refs through the mounted content, fallback refs
    // through the child's outlet (the parent writes the child's `pub`
    // field), branch refs after the initial flush mounts the branch.
    let src = r#"export function Panel({ title }) {
  const [open, setOpen] = createSignal(true);
  let foot;
  let branched;
  return (
    <section>
      <Slot name="header" />
      <Slot name="foot">
        <i ref={foot}>{title}</i>
      </Slot>
      <Show when={open()}>
        <em ref={branched}>{title}</em>
      </Show>
    </section>
  );
}

export function App() {
  const [label, setLabel] = createSignal("live");
  let direct;
  let fillEl;
  return (
    <div ref={direct}>
      <Panel title="Status" header={<b ref={fillEl}>{label}</b>} />
    </div>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "refs.tsx").expect("lower");
    let unit = lig_codegen::generate_module(&module).expect("codegen");
    let text = unit.text;
    // Direct ref: the build body captures from `self.frag`.
    assert!(
        text.contains("s.ref_direct = s.frag.hole("),
        "direct ref captures in the build body: {text}"
    );
    // Fill ref: captured through the mounted content, into the parent's field.
    assert!(
        text.contains("if let Some(c) = s.panel.frag.slot_fill(0usize)"),
        "fill ref capture guards on the mounted content: {text}"
    );
    assert!(
        text.contains("s.ref_fillEl = c.hole("),
        "fill ref writes the parent's field: {text}"
    );
    // Fallback ref: the parent writes the CHILD's pub field at mount time.
    assert!(
        text.contains("if let Some(c) = s.panel.frag.slot_fallback(1usize)"),
        "fallback ref capture guards on the mounted outlet: {text}"
    );
    assert!(
        text.contains("s.panel.ref_foot = c.hole("),
        "fallback ref writes the child's field: {text}"
    );
    // Branch ref: captured after the initial flush mounts the branch.
    assert!(
        text.contains("if let Some(b) = s.frag.branch(0usize)"),
        "branch ref capture guards on the mounted branch: {text}"
    );
    assert!(
        text.contains("s.ref_branched = b.hole("),
        "branch ref writes the component's field: {text}"
    );
    // Every ref field starts as the absent sentinel.
    assert!(
        text.contains("ref_direct: ::lig_runtime::NodeId(u32::MAX)"),
        "sentinel init: {text}"
    );
}

#[test]
fn composed_contexts_address_content_branches_and_lists() {
    // M8: structural slot content composes the addressing walk. An If on a
    // fill mounts its branch ON the content (`slot_fill_mut` → the content
    // receiver), the branch's own binds walk through the composed chain
    // (`slot_fill_mut` → `branch_mut`), a For on the fill reconciles the
    // content's own list table through the associated receiver-param
    // reconcile, and the mount marks the fresh branch's binds (the flush
    // re-enters and initializes them).
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [label, setLabel] = createSignal("live");
  const [rows, setRows] = createSignal(["alpha"]);
  return (
    <Panel
      title="Status"
      header={
        <div>
          <Show when={on()}>
            <b>{label}</b>
          </Show>
          <For each={rows()} key={(t) => t}>{(t) => <li>{t}</li>}</For>
        </div>
      }
    />
  );
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "structural.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The If mount rides the content receiver, then flags the mount.
    assert!(
        text.contains("if let Some(c) = self.panel.frag.slot_fill_mut(")
            && text.contains("c.mount_branch("),
        "content If mounts through the fill content: {text}"
    );
    assert!(
        text.contains("let mut did_mount = false;") && text.contains("did_mount = true;"),
        "the mount is flagged for the init marking: {text}"
    );
    // The fresh branch's binds are marked on the component's dirty set —
    // the flush re-enters and initializes them.
    assert!(
        text.contains("if did_mount {") && text.contains("self.frag.mark_mask(0x"),
        "mount-time marking initializes the fresh branch's binds: {text}"
    );
    // The branch's own bind walks the composed chain.
    assert!(
        text.contains("if let Some(c) = self.panel.frag.slot_fill_mut(")
            && text.contains("if let Some(b) = c.branch_mut(")
            && text.contains("b.set_text(h,"),
        "branch bind addresses content → branch: {text}"
    );
    // The For reconciles the content's list table through the receiver
    // param (the associated fn takes no self).
    assert!(
        text.contains("Self::reconcile_f"),
        "composed reconcile is a receiver-param associated fn: {text}"
    );
    assert!(
        text.contains("recv: &mut ::lig_runtime::Fragment"),
        "the composed reconcile addresses its own receiver fragment: {text}"
    );
}

#[test]
fn branch_nested_branches_compose_the_walk() {
    // M8: nested Ifs compose (Branch { base: Branch { base: Direct } }) —
    // the inner bind walks branch → branch, not self.frag → branch.
    let src = r#"export function App() {
  const [a, setA] = createSignal(true);
  const [b, setB] = createSignal(true);
  const [label, setLabel] = createSignal("in");
  return (
    <div>
      <Show when={a()}>
        <span>
          <Show when={b()}>
            <em>{label}</em>
          </Show>
        </span>
      </Show>
    </div>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "nested.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The inner bind unwraps the OUTER branch first, then the inner one.
    assert!(
        text.contains("if let Some(b) = self.frag.branch_mut(")
            && text.contains("if let Some(b) = b.branch_mut("),
        "nested branch binds walk branch → branch: {text}"
    );
}

#[test]
fn content_components_insert_at_mount_and_pass_props() {
    // M9 grandchild prop-pass: a component use inside slot content keeps the
    // Direct ownership shape (the grandchild is the content author's struct
    // field), and gains a MOUNT-TIME story — the parent's slot assembly
    // inserts the grandchild's DOM root into the content's component hole
    // through the composed read walk, and the prop-pass run arm (the
    // content author's bind reaction) sets the props and flushes the
    // grandchild instance.
    let src = r#"export function App() {
  const [n, setN] = createSignal(2);
  return (
    <Panel title="x" header={<Badge count={n()} />} />
  );
}

export function Badge({ count }) {
  return <b class="badge">{count}</b>;
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "grandchild.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The grandchild is the content author's struct field.
    assert!(
        text.contains("pub badge: Badge"),
        "grandchild instance is the author's field: {text}"
    );
    // The insert rides the mounted content's component hole.
    assert!(
        text.contains("if let Some(c) = s.panel.frag.slot_fill(")
            && text.contains("h.insert(c.hole(")
            && text.contains("s.badge.frag.roots()[0]"),
        "the grandchild root inserts into the mounted content: {text}"
    );
    // The prop-pass arm writes the grandchild's setters and flushes it.
    assert!(
        text.contains("self.badge.set_count(")
            && text.contains("::lig_runtime::flush(&mut self.badge, h)"),
        "the prop-pass arm addresses the grandchild instance: {text}"
    );
}

#[test]
fn nested_outlets_mount_through_the_composed_walk() {
    // M9 composed fill contexts: a nested outlet on fill content mounts its
    // use-site fill (or its own fallback) at content-mount time through the
    // composed accessor chain, and a bind on the nested fill walks the
    // two-level `slot_fill_mut` unwrap.
    let src = r#"export function App() {
  const [tag, setTag] = createSignal("in");
  return (
    <Panel
      title="x"
      header={<div><Slot name="inner"><em>none</em></Slot></div>}
      inner={<b>{tag}</b>}
    />
  );
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "nested.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The nested fill mounts ON the mounted header fill (build body).
    assert!(
        text.contains("if let Some(c) = s.panel.frag.slot_fill_mut(0usize)")
            && text.contains("c.mount_slot("),
        "the nested outlet's fill mounts through the content walk: {text}"
    );
    // A bind on the nested fill composes the walk: content → nested fill.
    assert!(
        text.contains("if let Some(c) = self.panel.frag.slot_fill_mut(")
            && text.contains("if let Some(c) = c.slot_fill_mut(")
            && text.contains("c.set_text(h,"),
        "the nested fill bind walks content → nested fill: {text}"
    );
}

#[test]
fn unfilled_nested_outlets_mount_their_own_fallback() {
    // M9: a nested outlet the use site does not fill mounts the outlet's
    // OWN fallback (author-side statics), still through the composed walk.
    let src = r#"export function App() {
  return <Panel title="x" header={<div><Slot name="inner"><em>none</em></Slot></div>} />;
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "nested_fb.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("if let Some(c) = s.panel.frag.slot_fill_mut(0usize)")
            && text.contains("::lig_runtime::SlotOrigin::Fallback"),
        "the unfilled nested outlet mounts its own fallback: {text}"
    );
}

#[test]
fn fills_matching_no_outlet_fail_closed() {
    // M9 backstop: a fill whose name matches no outlet on the child's root
    // or fallback contents is a compile error — the M6-era silent drop
    // (the fill never mounted, nobody noticed) closes.
    let src = r#"export function App() {
  return <Panel title="x" nowhere={<b>lost</b>} />;
}

export function Panel({ title }) {
  return <section><Slot name="foot" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "lost.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module).expect_err("unmatched fill denies");
    assert!(
        matches!(err, lig_codegen::CodegenError::Unsupported(_)),
        "unmatched fill is Unsupported: {err:?}"
    );
}

#[test]
fn direct_component_uses_attach_their_root_at_the_use_hole() {
    // M10: the M2-era silent drop — a direct child's root never entered the
    // parent's tree (the commit stream had no `Host::insert` at the use
    // hole; the child's DOM floated detached). The build body now attaches
    // every direct use's root before slot assembly, so the initial flush
    // writes props onto a tree-attached child.
    let src = r#"export function App() {
  return <Panel title="Status"><p>all green</p></Panel>;
}

export function Panel({ title, children }) {
  return <section><h1>{title}</h1><Slot /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "attach.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("h.insert(s.frag.hole(0usize), s.panel.frag.roots()[0], 0);"),
        "the child root attaches at the use hole in the build body: {text}"
    );
}

#[test]
fn branch_components_rebuild_per_mount() {
    // M10 per-mount instance identity: a component use inside a branch body
    // (content-rooted here) builds as an Option field; the mounting If arm
    // rebuilds the instance and inserts its root into the branch's component
    // hole; the unmount arm disposes the instance; the prop-pass arm guards
    // on the presence of the instance.
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [n, setN] = createSignal("two");
  return (
    <Panel title="x" header={<Show when={on()}><Badge count={n()} /></Show>} />
  );
}

export function Badge({ count }) {
  return <b class="badge">{count}</b>;
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "permount.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The instance field is per-mount (Option), built at mount time.
    assert!(
        text.contains("pub badge: Option<Badge>"),
        "branch components are Option fields: {text}"
    );
    assert!(
        text.contains("self.badge = Some(Badge::build(h, BadgeProps::default()));"),
        "the mounting arm rebuilds the instance: {text}"
    );
    assert!(
        text.contains("self.badge.take()"),
        "the unmount arm resets the instance: {text}"
    );
    assert!(
        text.contains("inst.frag.teardown(h);"),
        "the unmount arm disposes the instance's slab: {text}"
    );
    // The grandchild root inserts into the branch's component hole.
    assert!(
        text.contains("h.insert(n, inst.frag.roots()[0], 0);"),
        "the fresh root inserts into the branch hole: {text}"
    );
    // The prop-pass arm guards on the per-mount instance.
    assert!(
        text.contains("if let Some(c) = self.badge.as_mut()"),
        "the prop-pass arm guards on the instance: {text}"
    );
}

#[test]
fn branch_outlets_mount_fills_and_fallbacks_with_the_branch() {
    // M10 branch-time slot assembly: an outlet inside a branch body of slot
    // content mounts its use-site fill (or the outlet's own fallback) when
    // the branch mounts — through the composed walk (branch → slot_fill_mut).
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  return (
    <Panel
      title="x"
      header={<Show when={on()}><Slot name="inner"><em>none</em></Slot></Show>}
      inner={<b class="hl">{tag}</b>}
    />
  );
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchslot.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The branch-internal outlet's fill mounts through the composed walk.
    assert!(
        text.contains(".branch(0usize)") || text.contains("branch_mut(0usize)"),
        "the walk unwraps the branch: {text}"
    );
    assert!(
        text.contains("b.mount_slot(") && text.contains("::lig_runtime::SlotOrigin::Fill"),
        "the fill mounts at branch-mount time: {text}"
    );
    // The bind on the filled content walks branch → fill.
    assert!(
        text.contains("if let Some(b) =") && text.contains("if let Some(c) = b.slot_fill_mut("),
        "the fill bind walks the composed chain: {text}"
    );
}

#[test]
fn own_branch_outlets_mount_their_fallback_at_branch_mount() {
    // M10: the silent fail-open closes — an outlet inside the component's
    // OWN Show mounts its fallback when the branch mounts (child-side,
    // direct-rooted); nothing rendered there before.
    let src = r#"export function Inner({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="a"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "ownbranch.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("::lig_runtime::SlotOrigin::Fallback") && text.contains("b.mount_slot("),
        "the own-branch outlet mounts its fallback at branch mount: {text}"
    );
}

#[test]
fn list_body_components_carry_per_item_instance_identity() {
    // M13 keyed-component story: a component use on a For-body fragment
    // lowers to a per-item instance store — a `Vec<Option<Child>>` field
    // mirrored against the keyed plan ops by the reconcile method (insert
    // builds + attaches, remove takes + tears down, move repositions
    // without rebuilding), and the per-item replay drives the child's
    // props. The branch-context backstop (component in a branch INSIDE a
    // list body) stays fail-closed.
    let src = r#"import { For } from "solid-js";
export function App() {
  const [rows, setRows] = createSignal(["alpha", "beta"]);
  return (
    <main>
      <For each={rows()} key={(t) => t}>{(t) => <Badge count={t} />}</For>
    </main>
  );
}

export function Badge({ count }) {
  return <b class="badge">{count}</b>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "listbody.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The per-item instance store replaces the eager field.
    assert!(
        text.contains("pub badge: ::alloc::vec::Vec<::core::option::Option<Badge>>"),
        "list-body components are per-item instance stores: {text}"
    );
    assert!(
        text.contains("badge: ::alloc::vec::Vec::new()"),
        "the store starts empty (items mount on the first reconcile): {text}"
    );
    // Remove: take the instance, dispose its slab, then unmount the item.
    assert!(
        text.contains("if let Some(inst) = self.badge.remove(index) {"),
        "the remove step takes the per-item instance: {text}"
    );
    assert!(
        text.contains("inst.frag.teardown(h);"),
        "the removed instance's slab disposes: {text}"
    );
    // Insert: build the instance, attach its root into the item's component
    // hole, store it at the live index.
    assert!(
        text.contains("let inst = Badge::build(h, BadgeProps::default());"),
        "the insert step builds a fresh instance: {text}"
    );
    assert!(
        text.contains("self.badge.insert(index, Some(inst));"),
        "the instance stores at the live item index: {text}"
    );
    assert!(
        text.contains("h.insert(n, inst.frag.roots()[0], 0);"),
        "the fresh root attaches at the item's component hole: {text}"
    );
    // Move (keyed): the instance repositions WITHOUT rebuilding.
    assert!(
        text.contains("let inst = self.badge.remove(from);")
            && text.contains("self.badge.insert(to, inst);"),
        "the move step repositions the same instance: {text}"
    );
    // The per-item replay drives the child's props and flushes it.
    assert!(
        text.contains("if let Some(c) = self.badge[i].as_mut() {"),
        "the replay arm guards on the per-item instance: {text}"
    );
    assert!(
        text.contains("::lig_runtime::flush(c, h);"),
        "the replay flushes the child after its prop sets: {text}"
    );
}

#[test]
fn list_body_events_dispatch_per_item() {
    // M15 per-item event dispatch: an event handler DIRECTLY on a For-body
    // fragment emits an index-addressed fire fn (`fire_f{body}_d{di}`) whose
    // handler body substitutes the item/index locals and flushes through the
    // standard pipeline; the attach rides the reconcile's INSERT arms (once
    // per fresh item — the replay must never re-attach), and the handler's
    // Effect reaction stays out of the run dispatch (item addressing has no
    // flush scope — the M13 discipline).
    let src = r#"import { For } from "solid-js";
export function App() {
  const [rows, setRows] = createSignal(["alpha", "beta"]);
  const [picked, setPicked] = createSignal("");
  return (
    <ul>
      <For each={rows()} key={(r) => r}>
        {(r) => <li><button onClick={() => setPicked(r)}>{r}</button></li>}
      </For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The dispatch glue: index-addressed, captures the payload, flushes.
    assert!(
        text.contains("pub fn fire_f1_d0(") && text.contains("index: usize,"),
        "the per-item fire fn is index-addressed: {text}"
    );
    assert!(
        text.contains("let Some(item) = items.get(index) else {"),
        "dispatch addresses the live item through the source: {text}"
    );
    assert!(
        text.contains("self.set_picked(item.clone());"),
        "the handler body substitutes the item local: {text}"
    );
    assert!(
        text.contains("::lig_runtime::flush_checked(self, h)")
            && text.contains(") -> Result<(), ::lig_runtime::CycleError> {"),
        "the handler's state writes cascade through the checked flush: {text}"
    );
    // The attach rides the KEYED INSERT arm (once per fresh item, at the
    // event's hole, with the handler reaction id) — inside the plan's
    // `list_item_mut` guard, after the item mounts.
    assert!(
        text.contains("if let Some(f) = self.frag.list_item_mut(slot, index) {"),
        "the keyed insert arm reaches the fresh item fragment: {text}"
    );
    assert!(
        text.contains("f.attach(\n                                h,\n                                0usize,\n                                ::lig_runtime::EventKind::Click,"),
        "the item event attaches at its hole with the handler reaction id: {text}"
    );
}

#[test]
fn list_body_outlets_mount_their_fallback_per_item() {
    // M14 per-item slot assembly: a slot outlet on a For-body fragment
    // mounts its OWN fallback into every live item's outlet hole — the
    // per-item replay mounts idempotently (an already-mounted item skips)
    // and applies the fallback's item-bound binds to the mounted content.
    let src = r#"import { For } from "solid-js";
export function Inner() {
  const [items, setItems] = createSignal(["alpha"]);
  return (
    <ul>
      <For each={items()}>{(item) => <Slot name="a"><em>{item}</em></Slot>}</For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "listslot.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("f.mount_slot("),
        "the item replay mounts the fallback into the item's outlet hole: {text}"
    );
    assert!(
        text.contains("::lig_runtime::SlotOrigin::Fallback"),
        "the per-item mount origin is the outlet's own fallback: {text}"
    );
    assert!(
        text.contains("slot_fallback_mut("),
        "the fallback binds address the mounted content: {text}"
    );
    assert!(
        text.contains("c.set_text(h, 0usize, &(item))"),
        "the fallback's item-bound bind substitutes the item: {text}"
    );
}

#[test]
fn item_branch_outlets_mount_their_fallback_per_item_per_mount() {
    // M55 (the slot-outlet follow-up every report since M10 named): a slot
    // outlet on a DIRECT If leg of a For body mounts its OWN fallback into
    // the leg's branch hole per item × per mount — the flip builds the leg
    // (mount_branch), then mounts the fallback onto the leg fragment
    // (branch_mut().mount_slot) and applies the fallback's item-bound binds;
    // the per-item replay re-applies the binds through slot_fallback_mut;
    // the branch unmount's teardown recurses into the slot (no new dispose).
    // Plan acceptance: M14 "Outlets inside list-item BRANCHES stay denied
    // … per-item × per-mount composition is the follow-up" — now delivered.
    let src = r#"import { For, Show } from "solid-js";
export function Inner() {
  const [items, setItems] = createSignal(["alpha", "b"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1} fallback={<i class="mini">{n}</i>}>
            <Slot name="row"><b class="row">{n}</b></Slot>
          </Show>
        )}
      </For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "item_branch_slot.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("b.mount_slot("),
        "the flip mounts the fallback onto the leg's branch fragment: {text}"
    );
    assert!(
        text.contains("::lig_runtime::SlotOrigin::Fallback"),
        "the per-item × per-mount mount origin is the outlet's own fallback: {text}"
    );
    assert!(
        text.contains("b.slot_fallback_mut("),
        "the per-replay fallback binds address the mounted content: {text}"
    );
    assert!(
        text.contains("c.set_text(h, 0usize, &(item))"),
        "the fallback's item-bound bind substitutes the item per replay pass: {text}"
    );
}

#[test]
fn list_body_outlet_state_reads_stay_fail_closed() {
    // M14 boundary: the per-item fallback's binds may read the item/index
    // only — a state read would need the flush fan-out over live items
    // (one reaction, N items), which is the follow-up.
    let src = r#"import { For } from "solid-js";
export function Inner() {
  const [rows, setRows] = createSignal(["a"]);
  const [tag, setTag] = createSignal("x");
  return (
    <ul>
      <For each={rows()}>{(item) => <Slot name="a"><em>{tag}</em></Slot>}</For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "listslot_state.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("state-reading per-item fallback binds stay denied");
    assert!(
        err.to_string().contains("per-item slot content"),
        "the precise reason names the fan-out follow-up: {err}"
    );
}

#[test]
fn list_body_outlet_fills_stay_fail_closed() {
    // M14 boundary: a use-site fill for a child's list-body outlet names no
    // outlet the parent's init walk can reach (items do not exist at build
    // time) — the M9 unmatched-fill backstop keeps it fail-closed; the
    // cross-component fill coordination is the follow-up.
    let src = r#"import { For } from "solid-js";
export function App() {
  return (
    <Panel row={<b>filled</b>} />
  );
}

export function Panel() {
  const [items, setItems] = createSignal(["a"]);
  return (
    <ul>
      <For each={items()} key={(item) => item}>{(item) => <Slot name="row" />}</For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "listslot_fill.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("fills for list-body outlets never mount — fail-closed");
    assert!(
        err.to_string().contains("the fill would never mount"),
        "the unmatched-fill backstop fires: {err}"
    );
}

#[test]
fn child_branch_outlet_fills_coordinate_at_branch_mount() {
    // M29 (the ADR-0024 §4 named follow-up; docs/m10/REPORT.md, "Known
    // gaps": "cross-component branch-mount-time fill coordination is the
    // follow-up mechanism"). A use-site fill for an outlet inside the
    // CHILD's own Show branch no longer hits the unmatched-fill backstop:
    // the parent's build registers the mount as a `BranchFill` callback on
    // the child instance (parent statics, parent prefix — the callback
    // carries no parent state), and the child's branch-mount arm invokes it
    // in place of the outlet fallback. The plan's acceptance: the fill
    // mounts AT BRANCH MOUNT, coordinated across the component boundary.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  return (
    <Panel flag={on()} header={<b>filled</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the mount callback on the child instance: the
    // `BranchFill` closure mounts the fill with Fill origin off the branch.
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::SlotOrigin::Fill"),
        "the callback mounts the fill origin: {text}"
    );
    // The child's mounting arm invokes the registered callback in place of
    // the fallback mount — with the outlet's value mirrors (ADR-0045: the
    // state-carrying signature; a static fill's mirrors stay empty).
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f"),
        "the child arm invokes the fill callback with the mirrors: {text}"
    );
    // The fill statics ride the AUTHOR's prefix (parent-authored content);
    // the fallback statics stay on the child's.
    assert!(
        text.contains("App_TPL_") && text.contains("Panel_TPL_"),
        "fill statics parent-prefixed, fallback child-prefixed: {text}"
    );
}

#[test]
fn child_branch_outlet_reactive_fill_compiles_and_delivers_values() {
    // The reactive branch-fill protocol (ADR-0045 — the M29/M30 reports'
    // carried gap: "reactive content in branch-mount fills … the
    // coordination's own next protocol (state-carrying mount callbacks …)
    // stays a real design, unstarted"). The plan's acceptance, pinned: a
    // text bind inside a branch-outlet fill COMPILES — the parent evaluates
    // the bind in its prop-pass arm and delivers the value through the
    // child's props channel (`FillVal` mirrors), and the child's
    // branch-mount arm mounts the fill AND applies the delivered values;
    // re-deliveries re-apply through the outlet's value-tick reaction
    // without a branch flip.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [count, setCount] = createSignal(7);
  return (
    <Panel flag={on()} header={<b>{count()}</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_reactive.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback: the closure mounts
    // the skeleton and applies the delivered values (the formatted Int and
    // the borrowed Str spellings).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Int("),
        "the prop-pass arm delivers the evaluated bind as an Int value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f"),
        "the child arm passes the outlet's value mirrors: {text}"
    );
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "a value-tick reaction exists for the reactive outlet: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_event_compiles_through_the_record_channel() {
    // The event lift (ADR-0054 — the M39 report's carried gap, quoted: "Events
    // and refs in branch-mount fills keep the precise denial — the callback
    // cannot attach parent-owned records or capture parent refs (ADR-0024 §4);
    // their protocol (a record channel keyed per branch mount) stays a real
    // design, unstarted (carried, unchanged)"). The plan's acceptance, pinned:
    // an event handler inside a branch-outlet fill COMPILES — the parent
    // registers the branch-fill callback whose body attaches the parent-owned
    // record through the record channel keyed per branch mount
    // (`Fragment::attach_forward` on the mounted fill's own fragment, the
    // parent's HandlerId riding as compile-time data); the parent's effect
    // run arm and dispatch glue exist, so a dispatch resolved through
    // `Fragment::forward` rides the parent's fire fn.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("x");
  return (
    <Panel flag={on()} header={<b onClick={() => setTag("y")}>hit</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_event.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("attach_forward"),
        "the callback attaches the parent-owned record through the record channel: {text}"
    );
    assert!(
        text.contains("::lig_runtime::EventKind::Click")
            && text.contains("::lig_runtime::HandlerId("),
        "the record carries the event kind and the parent's handler id: {text}"
    );
    assert!(
        text.contains("_FX =>"),
        "the parent's effect run arm exists for the fill's handler: {text}"
    );
    assert!(
        text.contains("pub fn fire_"),
        "the parent's dispatch glue exists (the forward resolves to it): {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_ref_compiles_through_the_capture_mirror() {
    // The moved boundary (ADR-0062): the M29-era pin said "ref-carrying fill
    // content for a branch outlet stays denied" — the parent-state channel
    // delivers that carried gap. The ref now COMPILES: the callback records
    // the mounted fill hole's node on the fill fragment
    // (`Fragment::capture_ref`, overwrite-per-slot idempotence) and the
    // parent's own code pulls it (`Fragment::captured_ref` through the
    // child's fill container) at build and after each delivery's flush — the
    // callback never touches parent state (ADR-0024 §4). The boundary moves,
    // it does not disappear: a ref on a per-mount use's branch-fill keeps
    // the precise denial (`ref_on_a_per_mount_use_branch_fill_stays_denied`).
    let src = r#"import { Show } from "solid-js";
export function App() {
  let box;
  const [on, setOn] = createSignal(true);
  return (
    <Panel flag={on()} header={<b ref={box}>hit</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_ref_mirror.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains(".capture_ref("),
        "the callback records the mounted hole on the fill fragment: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the parent pulls the capture through the child's fill container: {text}"
    );
    assert!(
        text.contains("pub ref_box:"),
        "the parent declares the ref field the effects read: {text}"
    );
}

#[test]
fn branch_leg_use_branch_fill_ref_compiles_and_pulls_per_mount() {
    // The plan's acceptance (the M48 report's carried bullet, the branch-leg
    // half, quoted): "Refs on per-mount uses' branch-fills keep the precise
    // denial (the pull walk has no receiver for an `Option`/item-slot
    // instance; a real per-item parent-state protocol stays unstarted)."
    // The `Option` receiver lands: the use sits on a branch leg (per-mount
    // identity, M10/M18) and its branch-outlet fill carries `ref={mark}` —
    // the parent-state channel's pull rides the MOUNTING ARM's leg walk,
    // guarded on the instance field (the M25 capture discipline: the pull
    // runs after the child's build, whose build-time branch mount already
    // ran the registered callback), and the delivery arm re-pulls after each
    // flush. The callback stays state-free (ADR-0024 §4); the mirror dies
    // with the fill (ADR-0062). The per-item shapes keep their own precise
    // denial (`ref_on_a_per_item_use_branch_fill_stays_denied`).
    let src = r#"import { Show } from "solid-js";
export function App() {
  let mark;
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <Panel flag={on()} header={<b ref={mark}>hit</b>} />
    </Show>
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_ref_branchleg.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains(".capture_ref("),
        "the callback records the mounted hole on the fill fragment: {text}"
    );
    assert!(
        text.contains("pub ref_mark:"),
        "the parent declares the ref field the mounting arm's pull writes: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the parent pulls the capture through the child's fill container: {text}"
    );
    assert!(
        text.contains("if let Some(inst) = self.panel.as_ref()"),
        "the mounting arm's pull guards on the per-mount instance field: {text}"
    );
}

#[test]
fn item_slot_use_branch_fill_ref_compiles_and_pulls_per_item() {
    // The item-slot receiver of the parent-state channel (ADR-0064 — the
    // M49 report's carried bullet, quoted: "The item-slot half of the
    // protocol (refs in a list-body use's branch-fill, a branch-in-item
    // leg's, or a deeper item subtree's) keeps the precise denial — the
    // per-item parent-state protocol stays unstarted"). The LIST-BODY half
    // lifts: the fill compiles, the callback records the mounted hole per
    // item, the parent declares the PER-ITEM ref field (the M13 store's ref
    // contract — a `Vec` mirroring the instance store, keyed per use site),
    // the reconcile's insert arm pulls through the fresh instance's fill
    // container, the move arm repositions with the instance, the remove arm
    // drops the entry with the item, and the replay re-pulls per reconcile.
    // One mechanism per milestone (the M27→M28→M30 recipe): the
    // branch-in-item leg's and deeper item subtree's halves keep their own
    // precise denial
    // (`ref_on_a_deeper_item_subtree_fill_stays_denied` — the branch-in-item
    // leg's component uses stay denied at the frontends, so the codegen
    // backstop's message names both shapes).
    let src = r#"import { For } from "solid-js";
export function App() {
  let mark;
  const [rows, setRows] = createSignal(["alpha", "beta"]);
  return (
    <main>
      <For each={rows()} key={(_row) => 0}>
        {(_row) => <Panel body={<b ref={mark}>hit</b>} />}
      </For>
    </main>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_ref_itemslot.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains(".capture_ref("),
        "the callback records the mounted hole on the fill fragment: {text}"
    );
    assert!(
        text.contains("pub ref_mark_f"),
        "the parent declares the per-item ref field keyed per use site: {text}"
    );
    assert!(
        text.contains("::core::option::Option<::lig_runtime::NodeId>"),
        "the per-item ref field is a Vec mirroring the M13 instance store: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the reconcile's pull resolves the capture through the item's fill container: {text}"
    );
    assert!(
        text.contains(".panel[index]"),
        "the insert arm's pull guards on the fresh item instance: {text}"
    );
    assert!(
        text.contains(".captured_ref(0usize)"),
        "the pull resolves the walk-derived capture slot: {text}"
    );
    assert!(
        text.contains("ref_mark_f1_d0[index]"),
        "the pull writes the per-item ref field's slot: {text}"
    );
}

#[test]
fn composed_item_slot_use_branch_fill_ref_compiles() {
    // The item-slot receiver covers the COMPOSED list too (the M8 shape —
    // a For on a mounted branch or slot content): the associated reconcile
    // takes no `self`, so the per-item ref fields ride the call as `&mut`
    // parameters (the M13 instance-store plumbing, the M27 leg-tracker
    // precedent). The M48-era pin for this shape
    // (`ref_on_a_per_item_use_branch_fill_stays_denied`) flips with the
    // boundary.
    let src = r#"import { Show, For } from "solid-js";
export function App() {
  let mark;
  const [on, setOn] = createSignal(true);
  const [rows, setRows] = createSignal(["a"]);
  return (
    <Show when={on()}>
      <For each={rows()}>
        {(_row) => (
          <Panel body={<b ref={mark}>hit</b>} />
        )}
      </For>
    </Show>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}
"#;
    let module =
        lig_parse_solid::lower_module(src, "branchfill_ref_itemslot_composed.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("pub ref_mark_f"),
        "the parent declares the per-item ref field keyed per use site: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the composed reconcile's pull resolves the capture per item: {text}"
    );
    assert!(
        text.contains("&mut ::alloc::vec::Vec<"),
        "the composed reconcile takes the ref fields as `&mut` params (the M13 store \
         plumbing): {text}"
    );
    assert!(
        text.contains("ref_mark_f2_d0"),
        "the composed reconcile names the per-item ref param (the M13 store plumbing): \
         {text}"
    );
}

#[test]
fn composed_nested_item_subtree_use_branch_fill_ref_compiles() {
    // The nested item-slot receiver covers the COMPOSED list too (the M8
    // shape — the OUTER For on a mounted branch or slot content, the inner
    // For hanging on its body): the associated reconcile takes no `self`, so
    // the squared stores and ref fields ride the call as `&mut Vec<Vec<...>>`
    // parameters (the M13 instance-store plumbing, squared — the outer plan
    // ops mirror onto the params and the replay passes the per-outer-item
    // slices to the apply, which threads them into the inner reconcile).
    let src = r#"import { Show, For } from "solid-js";
export function App() {
  let mark;
  const [on, setOn] = createSignal(true);
  const [rows, setRows] = createSignal([["a"]]);
  return (
    <Show when={on()}>
      <For each={rows()} key={(g) => g.length}>
        {(g) => (
          <For each={g} key={(_n) => 0}>
            {(_n) => <Panel body={<b ref={mark}>hit</b>} />}
          </For>
        )}
      </For>
    </Show>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_ref_nesteditem_composed.tsx")
        .expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("pub panel: ::alloc::vec::Vec<::alloc::vec::Vec<"),
        "the composed list's owner declares the squared per-item instance store: {text}"
    );
    assert!(
        text.contains("&mut ::alloc::vec::Vec<::core::option::Option<Panel>>"),
        "the inner reconcile takes the per-outer-item store slices as params: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the inner reconcile's pull resolves the capture per item × per item: {text}"
    );
    assert!(
        text.contains("ref_mark_f3_d0.remove(index)"),
        "the composed reconcile's outer plan ops mirror onto the ref params: {text}"
    );
    assert!(
        text.contains("&mut panel[i]"),
        "the composed replay passes the per-outer-item store slice to the apply: {text}"
    );
}

#[test]
fn nested_item_subtree_use_branch_fill_ref_compiles_and_pulls_per_item_square() {
    // The nested item subtree's receiver of the parent-state channel
    // (ADR-0065 — the M50 report's carried bullet, quoted: "The deeper
    // per-item shapes keep the precise denial (the branch-in-item leg's
    // receiver and the nested item subtree's — one mechanism per milestone;
    // the frontends already deny the branch-in-item leg's component uses)").
    // The NESTED ITEM SUBTREE half lifts: the use on a nested list's body
    // mounts per item × per item (the M28 inner replay), so the parent
    // addresses its instances through a squared store — a
    // `Vec<Vec<Option<Child>>>` (the M13 store, one outer index × one inner
    // index) — and its per-use ref field mirrors the same plan ops — a
    // `Vec<Vec<Option<NodeId>>>` (the ADR-0064 ref contract, squared). The
    // inner reconcile takes the per-outer-item slices as params (the M27
    // leg-tracker plumbing), the insert arm builds + attaches + stores the
    // instance and pulls the ref through the fresh instance's fill
    // container, move repositions with the instance, remove tears the
    // instance down and drops the entry, and the inner replay's re-pull is
    // the delivery moment. One mechanism per milestone (the M27→M28→M30
    // recipe): the branch-in-item leg's receiver and the cube-deeper owners
    // keep their own precise denial
    // (`ref_on_a_deeper_item_subtree_fill_stays_denied` — redrawn for the
    // shapes that remain).
    let src = r#"import { For } from "solid-js";
export function App() {
  let mark;
  const [rows, setRows] = createSignal([["a"]]);
  return (
    <main>
      <For each={rows()} key={(g) => g.length}>
        {(g) => (
          <For each={g} key={(_n) => 0}>
            {(_n) => <Panel body={<b ref={mark}>hit</b>} />}
          </For>
        )}
      </For>
    </main>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}
"#;
    let module =
        lig_parse_solid::lower_module(src, "branchfill_ref_nesteditem.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains(".capture_ref("),
        "the callback records the mounted hole on the fill fragment: {text}"
    );
    assert!(
        text.contains("pub ref_mark_f"),
        "the parent declares the per-use ref field keyed per use site: {text}"
    );
    assert!(
        text.contains("pub panel: ::alloc::vec::Vec<::alloc::vec::Vec<"),
        "the nested-body use owns a squared per-item instance store (the M13 \
         store, one outer index × one inner index): {text}"
    );
    assert!(
        text.contains("ref_mark_f2_d0: &mut ::alloc::vec::Vec<"),
        "the inner reconcile takes the per-outer-item ref slices as params (the \
         M27 leg-tracker plumbing): {text}"
    );
    assert!(
        text.contains("&mut ::alloc::vec::Vec<::core::option::Option<Panel>>"),
        "the inner reconcile takes the per-outer-item store slices as params \
         (the M27 leg-tracker plumbing): {text}"
    );
    assert!(
        text.contains(".captured_ref(0usize)"),
        "the inner insert arm's pull resolves the walk-derived capture slot: {text}"
    );
    assert!(
        text.contains(".insert(index, ::alloc::vec::Vec::new())"),
        "the outer plan's insert arm sizes the squared stores' inner vecs (the \
         flat item-slot field would insert `None`): {text}"
    );
    assert!(
        text.contains("ref_mark_f2_d0[index] = ::core::option::Option::Some(n)"),
        "the inner insert arm's pull writes the per-item ref slice: {text}"
    );
    assert!(
        text.contains("ref_mark_f2_d0[i] = ::core::option::Option::Some(n)"),
        "the inner replay's re-pull lands the fresh node per item: {text}"
    );
}

#[test]
fn ref_on_a_deeper_item_subtree_fill_stays_denied() {
    // The boundary that does NOT move (ADR-0064, one mechanism per
    // milestone — the M27→M28→M30 recipe): a use on a CUBE-DEEPER item
    // subtree — a doubly-nested list's body — mounts per item³ through the
    // cube replay, which the per-item² store does not reach. The
    // branch-in-item leg's fill-ref receiver landed at M53 (ADR-0067 —
    // `item_branch_use_branch_fill_ref_compiles_and_pulls_per_item_per_
    // mount`), so the codegen backstop's message now names only the
    // cube-deeper shape that remains. The direct list-body shape compiles
    // (`item_slot_use_branch_fill_ref_compiles_and_pulls_per_item`) and the
    // nested list-body shape compiles too
    // (`nested_item_subtree_use_branch_fill_ref_compiles_and_pulls_per_
    // item_square`).
    let src = r#"import { For } from "solid-js";
export function App() {
  let box;
  const [rows, setRows] = createSignal([[["a"]]]);
  return (
    <main>
      <For each={rows()} key={(g) => g.length}>
        {(g) => (
          <For each={g} key={(h) => h.length}>
            {(h) => (
              <For each={h} key={(_n) => 0}>
                {(_n) => <Panel body={<b ref={box}>hit</b>} />}
              </For>
            )}
          </For>
        )}
      </For>
    </main>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}
"#;
    let module =
        lig_parse_solid::lower_module(src, "branchfill_ref_deeperitem.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("a ref on a cube-deeper item subtree's branch-fill keeps the precise denial");
    assert!(
        err.to_string().contains(
            "a ref inside a cube-deeper item subtree's branch-fill keeps the precise denial",
        ),
        "the precise reason names the remaining deeper per-item boundary: {err}"
    );
}

#[test]
fn child_branch_outlet_fill_with_attribute_bind_compiles_and_delivers() {
    // The attribute lift (ADR-0046 — the M31 report's carried gap:
    // "Attribute/class/style binds in branch-fill content keep the denial
    // (the `FillVal` family does not carry their kinds; each is its own
    // admission lift)"). The plan's acceptance, pinned for the ATTRIBUTE
    // lift: an attribute bind inside a branch-outlet fill COMPILES — the
    // parent evaluates the bind in its prop-pass arm and delivers the value
    // through the child's props channel (`FillVal` mirrors), and the
    // child's branch-mount arm mounts the fill AND writes the attribute.
    // The other kinds of the same bullet (class/style binds, events, refs)
    // keep the denial until their own lift.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [count, setCount] = createSignal(7);
  return (
    <Panel flag={on()} header={<b data-count={count()}>tally</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_attr.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback and delivers the
    // evaluated attribute bind through the per-outlet mirrors (the numeric
    // attribute spelling, matching the element-attr run arm's `AttrVal::Num`).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Num("),
        "the prop-pass arm delivers the evaluated attribute bind as a Num value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's application arm writes the attribute on the fill hole
    // with its key — the same set_attr spelling the element-attr run arm uses.
    assert!(
        text.contains("::lig_runtime::AttrVal::Num("),
        "the callback arm applies the delivered value as AttrVal::Num: {text}"
    );
    assert!(
        text.contains("set_attr(") && text.contains("\"data-count\""),
        "the callback arm writes the attribute under its key: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_class_bind_compiles_and_delivers() {
    // The class lift (ADR-0047 — the M31 report's carried gap: "Attribute/
    // class/style binds in branch-fill content keep the denial … each is its
    // own admission lift"; the M32 report carries the remaining kinds). The
    // plan's acceptance, pinned for the CLASS lift: a class bind inside a
    // branch-outlet fill COMPILES — the parent evaluates the bind in its
    // prop-pass arm and delivers the value through the child's props channel
    // (`FillVal::Str` mirrors), and the child's branch-mount arm mounts the
    // fill AND writes the class. Style binds (the bullet's last kind) keep
    // the denial until their own lift.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [cls, setCls] = createSignal("hot");
  return (
    <Panel flag={on()} header={<b class={cls()}>tally</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_class.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback and delivers the
    // evaluated class bind through the per-outlet mirrors (the Str spelling).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Str("),
        "the prop-pass arm delivers the evaluated class bind as a Str value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's application arm writes the class on the fill hole —
    // the same set_class spelling the class run arm uses.
    assert!(
        text.contains("set_class("),
        "the callback arm applies the delivered value as the hole's class: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_style_prop_bind_compiles_and_delivers() {
    // The style lift (ADR-0048 — the M31 bullet's LAST kind; the M33 report
    // carries it: "Style binds in branch-fill content keep the denial …
    // their delivery spelling is its own protocol (carried, the M31
    // bullet's last kind)"). The plan's acceptance, pinned for the
    // STYLE-PROP lift: a per-property style bind inside a branch-outlet
    // fill COMPILES — the parent evaluates the bind in its prop-pass arm
    // and delivers the value through the child's per-outlet mirrors
    // (`FillVal::Str`, the class lift's spelling — a style value is a
    // string), and the child's branch-mount arm mounts the fill AND writes
    // the style prop (`set_style_dyn` under the walk-derived prop id — the
    // same spelling the style run arm writes). Style-OBJECT binds (the
    // whole-object family) keep the denial until their own delivery
    // protocol.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [color, setColor] = createSignal("crimson");
  return (
    <Panel flag={on()} header={<b style={{ color: color() }}>tally</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_style_prop.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback and delivers the
    // evaluated style value through the per-outlet mirrors (the Str
    // spelling — a style prop's value is a string, §8.1 longhand values).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Str("),
        "the prop-pass arm delivers the evaluated style value as a Str value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's application arm writes the style prop on the fill hole
    // — the same set_style_dyn spelling the style run arm uses, under the
    // walk-derived prop id.
    assert!(
        text.contains("set_style_dyn(") && text.contains("::lig_runtime::PropVal::Raw("),
        "the callback arm applies the delivered value as the hole's style prop: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_non_string_whole_style_bind_stays_denied() {
    // Boundary of the whole-style protocol (ADR-0049): a whole-object style
    // bind whose value does NOT lower to a string keeps the precise codegen
    // denial — the whole-style spelling applies CSS text (§8.1: CSS values
    // are strings; the delivered slice carries strings), and there is no
    // numeric whole-style spelling to lift into. The M34-era frontend
    // denial ("whole-style dynamics inside slot content", LIG-E001) moved
    // with the protocol: string-valued whole-style binds in slot content
    // admit (the lift above), the boundary moved, it did not disappear.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [count, setCount] = createSignal(3);
  return (
    <Panel flag={on()} header={<b style={count()}>tally</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_style_obj.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("a non-string whole-style bind keeps the precise codegen denial");
    assert!(
        err.to_string()
            .contains("whole-style binds must lower to strings in v1"),
        "the precise codegen reason names the whole-style rule: {err}"
    );
}

#[test]
fn child_branch_outlet_fill_with_whole_style_bind_compiles_and_delivers() {
    // The whole-style delivery protocol (ADR-0049 — the M31 bullet's LAST
    // carried kind; the M33 report carries it: "the `StyleProp`/`Style`
    // families write `set_style`/`set_style_dyn` against const-layout
    // tables; their delivery spelling is its own protocol (carried, the M31
    // bullet's last kind)" and ADR-0048 §1 leaves it "carried, unstarted").
    // The plan's acceptance, pinned for the WHOLE-STYLE protocol: a
    // whole-object style bind (`style={expr}` — a whole dynamic style from
    // one string-typed expression, §8.1: CSS values are strings) inside a
    // branch-outlet fill COMPILES — the parent evaluates the bind in its
    // prop-pass arm and delivers the whole style string through the child's
    // per-outlet mirrors (`FillVal::Str` — one static position, the
    // walk-derived hole carries the semantics), and the child's branch-mount
    // arm mounts the fill AND applies the whole style (`set_style_str` —
    // the new whole-style spelling, the same one the whole-style run arm
    // writes). Re-delivery re-applies through the outlet's value tick.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [theme, setTheme] = createSignal("color: crimson");
  return (
    <Panel flag={on()} header={<b style={theme()}>tally</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_whole_style.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback and delivers the
    // evaluated whole style through the per-outlet mirrors (the Str
    // spelling — the whole style's value is a string, §8.1).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Str("),
        "the prop-pass arm delivers the evaluated whole style as a Str value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's application arm writes the whole style on the fill hole
    // — the new set_style_str spelling the whole-style run arm writes.
    assert!(
        text.contains("set_style_str("),
        "the callback arm applies the delivered value as the hole's whole style: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_html_bind_compiles_and_delivers() {
    // The html lift (ADR-0061 — the M46 report's carried gap, quoted: "Refs
    // and html in branch-mount fills keep the precise denial — the callback
    // cannot capture parent refs (ADR-0024 §4) and html is a host capability
    // the record channel does not carry; their protocols stay real designs,
    // unstarted (carried, unchanged)"). The plan's acceptance, pinned for the
    // HTML half: a raw-html bind (`innerHTML={expr}` / `v-html`, §6.2/§8.2)
    // inside a branch-outlet fill COMPILES — the bind's value is a string the
    // parent evaluates in its prop-pass arm and delivers through the child's
    // per-outlet mirrors (`FillVal::Str` — the ADR-0049 spelling: the value IS
    // the html text, the walk-derived hole carries the semantics), and the
    // child's branch-mount arm mounts the fill AND applies the delivered html
    // (`Fragment::set_html` — the same tiered dynamic the html run arm
    // writes; the host capability rides the HOST trait, which has carried
    // `set_html` since M0, and the profile tier was decided at admission:
    // web profiles lint W105 and lower, layout profiles keep the LIG-E117
    // denial). Re-delivery re-applies through the outlet's value tick. The
    // REF half keeps its denial (the callback still cannot capture parent
    // state, ADR-0024 §4).
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [rich, setRich] = createSignal("<b>bold</b>");
  return (
    <Panel flag={on()} header={<span innerHTML={rich()} />} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_html.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback and delivers the
    // evaluated html through the per-outlet mirrors (the Str spelling — the
    // html value is the string the host renders, §6.2).
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("::lig_runtime::FillVal::Str("),
        "the prop-pass arm delivers the evaluated html as a Str value: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's application arm writes the html on the fill hole — the
    // same `set_html` spelling the html run arm writes (the host commit the
    // Host trait has carried since M0).
    assert!(
        text.contains(".set_html("),
        "the callback arm applies the delivered value as the hole's html: {text}"
    );
    // The child's branch-mount arm invokes the callback with the current
    // mirrors; the value-tick reaction re-applies on re-delivery.
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn child_branch_outlet_fill_with_non_string_html_bind_stays_denied() {
    // Boundary of the html lift (ADR-0061): a raw-html bind whose value does
    // NOT lower to a string keeps the precise codegen denial — the delivered
    // slice carries strings and `set_html` renders html text (§6.2), and no
    // numeric html spelling exists to lift into. The profile tier was
    // already decided at admission (web = W105 lint, layout = LIG-E117
    // deny); this boundary is the VALUE-kind one, the whole-style
    // precedent's twin. The boundary moves, it does not disappear.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [count, setCount] = createSignal(3);
  return (
    <Panel flag={on()} header={<span innerHTML={count()} />} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_html_num.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("a non-string html bind keeps the precise codegen denial");
    assert!(
        err.to_string()
            .contains("html binds must lower to strings in v1"),
        "the precise codegen reason names the html rule: {err}"
    );
}

#[test]
fn child_branch_outlet_fill_with_ref_compiles_and_pulls_the_capture() {
    // The ref lift for branch-fill content (ADR-0062 — the M47 report's
    // carried gap, quoted: "Refs in branch-mount fills keep the precise
    // denial — the callback cannot capture parent refs (ADR-0024 §4); the
    // parent-state channel stays a real design, unstarted (carried,
    // unchanged)"). The plan's acceptance, pinned: a `ref={local}` inside a
    // branch-outlet fill COMPILES — the capture is the mounted fill hole's
    // node, recorded on the mounted fill's own fragment by the callback's
    // capture section (`Fragment::capture_ref` — the record channel's
    // die-with-the-fill discipline, ADR-0054, pointed the other way: the
    // captured NODE is the data, and it travels child → parent), and the
    // parent's ref field pulls it through the child's fill container
    // (`Fragment::captured_ref` on the walk the parent addresses: the child
    // unit field's fragment, the branch, the fill) at build and again in the
    // prop-pass arm after each delivery's flush. The callback cannot write
    // parent state (ADR-0024 §4) — it never does: the mirror lives on the
    // fill fragment, and the pull is the parent's own code.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  let mark;
  return (
    <Panel flag={on()} header={<b ref={mark}>{tag()}</b>} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_ref.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The parent registers the state-carrying callback (the value half still
    // rides the mirrors) and the child exposes the per-outlet setter.
    assert!(
        text.contains("as ::lig_runtime::BranchFill"),
        "the parent registers the branch-fill callback: {text}"
    );
    assert!(
        text.contains("set_fill_vals_f"),
        "the child exposes the generic per-outlet value setter: {text}"
    );
    // The callback's capture section records the fill hole's node on the
    // mounted fill's own fragment — keyed by the walk-derived capture slot.
    assert!(
        text.contains(".capture_ref("),
        "the callback records the mounted hole on the fill fragment: {text}"
    );
    // The parent's ref field exists (the sentinel-initialized Ctx field the
    // effect arms read) and the pull resolves the capture through the child.
    assert!(
        text.contains("pub ref_mark:"),
        "the parent declares the ref field the effects read: {text}"
    );
    assert!(
        text.contains(".captured_ref("),
        "the parent pulls the capture through the child's fill container: {text}"
    );
    // The capture rides the callback next to the delivered-value arms (the
    // value tick re-runs the whole body — mount idempotence + re-record).
    assert!(
        text.contains("fill(h, b, &self.fill_vals_f") && text.contains("_BFILL_D"),
        "the value tick passes the outlet's mirrors: {text}"
    );
}

#[test]
fn unfilled_child_branch_outlets_keep_their_fallback() {
    // M29 keeps the child-side fallback mount byte-for-behavior: a use site
    // that does not fill the branch outlet registers no callback, and the
    // child's arm mounts the outlet's own fallback exactly as M10 shipped.
    let src = r#"import { Show } from "solid-js";
export function App() {
  const [on, setOn] = createSignal(true);
  return (
    <Panel flag={on()} />
  );
}

export function Panel({ flag }) {
  return (
    <Show when={flag()}>
      <Slot name="header"><em>fallback</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "branchfill_unfilled.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        !text.contains("as ::lig_runtime::BranchFill"),
        "no callback registered without a fill: {text}"
    );
    assert!(
        text.contains("::lig_runtime::SlotOrigin::Fallback") && text.contains("b.mount_slot("),
        "the own-branch outlet still mounts its fallback: {text}"
    );
}

#[test]
fn list_body_slot_content_stays_scalar() {
    // M14 boundary: per-item slot content admits scalar binds only —
    // events/refs/structural content inside it keeps the codegen backstop
    // (per-item dispatch and refs need the keyed-component follow-ups).
    let src = r#"import { For } from "solid-js";
export function Inner() {
  const [items, setItems] = createSignal(["alpha"]);
  const [tag, setTag] = createSignal("x");
  return (
    <ul>
      <For each={items()}>
        {(item) => (
          <Slot name="a">
            <em onClick={() => setTag("y")}>{item}</em>
          </Slot>
        )}
      </For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "listslot_event.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("events inside per-item slot content stay denied");
    assert!(
        err.to_string().contains("per-item slot content"),
        "the precise reason: {err}"
    );
}

#[test]
fn list_body_components_in_branches_admit_per_item_per_mount() {
    // M13 boundary, redrawn by M52: a component use inside a BRANCH hanging
    // on a list body USED to keep the per-mount backstop (per-item identity
    // covered the DIRECT item-body use; branch-in-item composition was the
    // follow-up the M13 contract named). M52 is that follow-up: the use
    // admits and compiles — the per-item × per-mount instance store rides
    // the item replay's branch arm (see
    // `item_branch_use_mounts_per_item_per_mount`). What keeps the sticky
    // denial: slot outlets inside item branches (their per-item composition
    // is the follow-up of its own) — asserted in the frontend test
    // `own_tree_item_branches_still_deny_outlets`.
    let src = r#"import { For } from "solid-js";
export function App() {
  const [rows, setRows] = createSignal(["alpha"]);
  return (
    <main>
      <For each={rows()}>
        {(t) => (
          <Show when={true}>
            <Badge count={t} />
          </Show>
        )}
      </For>
    </main>
  );
}

export function Badge({ count }) {
  return <b>{count}</b>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "branch_in_list.tsx")
        .expect("the M52 lift admits branch-context components inside list bodies");
    let text = lig_codegen::generate_module(&module)
        .expect("the branch-in-item use compiles end to end")
        .text;
    assert!(
        text.contains("pub badge: ::alloc::vec::Vec<::core::option::Option<Badge>>"),
        "the leg use owns its per-item × per-mount store: {text}"
    );
}

#[test]
fn deeper_item_branch_subtrees_stay_fail_closed() {
    // The M52 boundary (one mechanism per milestone): a component use on a
    // leg of an If INSIDE an item-branch leg — the leg-of-leg shape — keeps
    // the structural denial (the inner If stays beyond the M27 arm's
    // reach), and a state-reading prop on a leg use keeps the M14
    // state-to-per-item fan-out boundary.
    let src = r#"import { For, Show } from "solid-js";
export function App() {
  const [rows, setRows] = createSignal(["alpha"]);
  return (
    <main>
      <For each={rows()}>
        {(t) => (
          <Show when={true}>
            <Show when={true}>
              <Badge count={t} />
            </Show>
          </Show>
        )}
      </For>
    </main>
  );
}

export function Badge({ count }) {
  return <b>{count}</b>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "leg_of_leg.tsx").expect("lower");
    let err = lig_codegen::generate_module(&module)
        .expect_err("a use on a leg-of-leg keeps the structural denial");
    assert!(
        err.to_string()
            .contains("structural content inside item-branch legs"),
        "the precise reason (the inner Show's legs are children beyond the leg's          static-fill surface): {err}"
    );
}

#[test]
fn template_ref_generates_the_node_field_and_capture() {
    // M12: the Vue template-ref spelling rides the existing Ref machinery —
    // the generated unit declares the sentinel-initialized `ref_<name>`
    // field and captures the element's hole NodeId in the build body.
    let src = r#"<script setup lang="ts">
defineOptions({ name: "Marked" });

let box;
</script>

<template>
  <section>
    <input ref="box" />
    <p>static</p>
  </section>
</template>
"#;
    let module = lig_parse_vue::lower_module(src, "template-ref.vue").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert!(
        text.contains("pub ref_box: ::lig_runtime::NodeId"),
        "{text}"
    );
    assert!(
        text.contains("ref_box: ::lig_runtime::NodeId(u32::MAX)"),
        "the field starts as the absent sentinel: {text}"
    );
    assert!(
        text.contains("s.ref_box = s.frag.hole("),
        "the build body captures the element hole: {text}"
    );
}

#[test]
fn template_ref_codegen_matches_the_solid_leg() {
    // The two spellings ride one Ref contract — the generated text is the
    // same modulo the source-file identity the doc comment carries.
    let vue = r#"<script setup lang="ts">
defineOptions({ name: "Marked" });

let box;
</script>

<template>
  <section>
    <input ref="box" />
  </section>
</template>
"#;
    let solid = r"export function Marked() {
  let box;
  return <section><input ref={box} /></section>;
}
";
    let vue_module = lig_parse_vue::lower_module(vue, "template-ref.vue").expect("lower");
    let solid_module = lig_parse_solid::lower_module(solid, "template-ref.tsx").expect("lower");
    let vue_text = lig_codegen::generate_module(&vue_module)
        .expect("codegen")
        .text;
    let solid_text = lig_codegen::generate_module(&solid_module)
        .expect("codegen")
        .text;
    let source_line = |t: &str| {
        t.lines()
            .filter(|l| l.contains("template-ref."))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let strip = |t: &str| t.replace(&source_line(t), "");
    assert_eq!(
        strip(&vue_text),
        strip(&solid_text),
        "one Ref contract, one generated shape"
    );
}

#[test]
fn else_branch_mounts_unmounts_and_swaps() {
    // M11 — the else leg: a Show with a fallback emits BOTH legs' mount
    // statics and a leg tracker; the cond arm mounts the else branch when
    // the condition is false (the M2-era fail-open mounted `then` only and
    // left the emitted else template dead). The then-only shape stays
    // byte-stable; the else shape carries one `mount_branch` per leg.
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  return (
    <Show when={on()} fallback={<i class="off">{tag}</i>}>
      <b class="on">{tag}</b>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "else.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert_eq!(
        text.matches(".mount_branch(").count(),
        2,
        "one mount per leg (then + else): {text}"
    );
    assert!(
        text.contains("leg_f"),
        "the else shape tracks the mounted leg: {text}"
    );
}

#[test]
fn else_bind_arms_address_their_branch() {
    // M11: a bind on the else branch walks the branch ctx like its then
    // twin — `branch_owner_of` must classify else fragments as branches, or
    // the else bind mis-addresses `self.frag` (the Direct mis-classification
    // that made dynamic else content corrupt instead of render).
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  return (
    <Show when={on()} fallback={<i class="off">{tag}</i>}>
      <b class="on">{tag}</b>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "elsebind.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert_eq!(
        text.matches("if let Some(b) = self.frag.branch_mut(0usize)")
            .count(),
        2,
        "both legs' binds guard on the mounted branch: {text}"
    );
    assert_eq!(
        text.matches("b.set_text(h, 0usize").count(),
        2,
        "both legs' binds write through the branch: {text}"
    );
}

#[test]
fn else_branch_components_rebuild_per_mount() {
    // M11: M10 per-mount identity generalizes to the else leg — a component
    // use on the else branch builds as an Option field, rebuilds when the
    // else branch mounts, disposes when it unmounts, and the prop-pass arm
    // guards on the instance. Distinct child types keep the two legs'
    // fields unambiguous (a shared child would make the field naming
    // decide the test).
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("two");
  return (
    <div>
      <Show when={on()} fallback={<Tag note="off" />}>
        <Badge note={tag} />
      </Show>
    </div>
  );
}

export function Badge({ note }) {
  return <em class="badge">{note}</em>;
}

export function Tag({ note }) {
  return <i class="tag">{note}</i>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "elsecomp.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The else-branch use is a per-mount Option field (eager today — the
    // else use classifies Direct and builds at build time, the M10
    // stale-eager-instance shape in a new location).
    assert!(
        text.contains("pub tag: Option<Tag>"),
        "the else-branch use is a per-mount Option field: {text}"
    );
    assert!(
        text.contains("self.tag = Some(Tag::build(h, TagProps::default()));"),
        "the else mount rebuilds the instance: {text}"
    );
    assert!(
        text.contains("self.tag.take()"),
        "the unmount path resets the else instance: {text}"
    );
    assert!(
        text.contains("if let Some(c) = self.tag.as_mut()"),
        "the prop-pass arm guards on the else instance: {text}"
    );
    // The then use stays eager-Direct-free: the THEN branch's use is a
    // Branch-ctx Option too (M10), with its own rebuild arm.
    assert!(
        text.contains("pub badge: Option<Badge>")
            && text.contains("self.badge = Some(Badge::build(h, BadgeProps::default()));"),
        "the then-branch use keeps its M10 per-mount shape: {text}"
    );
}

#[test]
fn else_branch_outlets_mount_fills_with_the_branch() {
    // M11: the M10 branch-time slot assembly generalizes to the else leg —
    // an outlet inside the else branch mounts its use-site fill when the
    // else branch mounts (author-side content; the ctx map already walked
    // else branches, only the mounting arm ignored them).
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  return (
    <Panel
      title="x"
      header={
        <Show when={on()} fallback={<Slot name="inner"><em>off</em></Slot>}>
          <Slot name="inner"><em class="none">{tag}</em></Slot>
        </Show>
      }
      inner={<b class="hl">{tag}</b>}
    />
  );
}

export function Panel({ title }) {
  return <section><Slot name="header" /></section>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "elseslot.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // 3 = the build-time header fill mount + one branch-time mount per leg.
    assert_eq!(
        text.matches("b.mount_slot(").count(),
        2,
        "the assembly runs per leg (plus the build-time fill mount): {text}"
    );
    assert_eq!(
        text.matches("::lig_runtime::SlotOrigin::Fill").count(),
        3,
        "both legs mount their use-site fill (plus the build-time mount): {text}"
    );
}

#[test]
fn own_else_branch_outlets_mount_their_fallback() {
    // M11: the child-side mirror of M10's own-branch fallback mount — an
    // outlet inside the component's OWN else branch mounts its fallback
    // when the else branch mounts.
    let src = r#"export function Inner({ flag }) {
  return (
    <Show when={flag()} fallback={<Slot name="a"><em>off</em></Slot>}>
      <Slot name="a"><em>on</em></Slot>
    </Show>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "ownelse.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    assert_eq!(
        text.matches("b.mount_slot(").count(),
        2,
        "fallback mounts on both legs: {text}"
    );
    assert_eq!(
        text.matches("::lig_runtime::SlotOrigin::Fallback").count(),
        2,
        "both legs mount their own fallback: {text}"
    );
}

#[test]
fn per_mount_fill_refs_capture_at_mount_time() {
    // M18's named follow-up (docs/m18/REPORT.md, Known gaps): "Ref captures
    // inside fills carried into branch-mounted instances: the
    // `content_ref_inits` build-body emission assumes a plain instance field
    // — the same M10-family shape the fill assembly fixed, fail-loud (the
    // generated unit refuses to compile); the ref-composed guard is the
    // named follow-up." A ref inside the fill of a BRANCH-mounted use (the
    // per-mount identity) must capture at MOUNT time, guarded on the
    // `Option<Child>` field — the build body runs before any branch mounts,
    // and the pre-M18 spelling would not even compile (`Option<Panel>` has
    // no `frag`). M18 fixed the binds and events for per-mount fills; this
    // pins the ref front riding the same guard.
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  let mark;
  return (
    <Show when={on()}>
      <Panel title="x" header={<b ref={mark}>in</b>} />
    </Show>
  );
}

export function Panel({ title }) {
  return (
    <section>
      <h2>{title}</h2>
      <Slot name="header" />
    </section>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "permount-ref.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module).expect("codegen").text;
    // The use is per-mount: an Option field built in the mounting arm.
    assert!(
        text.contains("pub panel: Option<Panel>"),
        "the branch-mounted use is an Option field: {text}"
    );
    // The build body must NOT carry the pre-M18 spelling: the instance does
    // not exist at build time and `Option<Panel>` has no `frag`.
    assert!(
        !text.contains("s.panel.frag.slot_fill("),
        "the build body never reads a per-mount instance's fill directly: {text}"
    );
    // The mounting arm captures through the guarded per-mount spelling
    // (M18's fill-mount guard), reading the freshly mounted fill content
    // and writing the PARENT's ref field — the fill ref ownership rule.
    assert!(
        text.contains("if let Some(inst) = self.panel.as_ref()"),
        "the mount-time capture guards on the instance: {text}"
    );
    assert!(
        text.contains("if let Some(c) = inst.frag.slot_fill(1usize)"),
        "the mount-time capture reads the fresh instance's fill: {text}"
    );
    assert!(
        text.contains("self.ref_mark = c.hole("),
        "the mount-time capture writes the parent's field: {text}"
    );
}

#[test]
fn per_mount_nested_fill_refs_walk_at_mount_time() {
    // The M25 report's named follow-up (docs/m25/REPORT.md, "Remaining gaps
    // / risks"): "Refs inside nested slot content of a branch-mounted use
    // keep the new fail-closed codegen denial until the mount walk grows a
    // recursive capture walk (the same recursion the M9 nested-outlet
    // mounts gained)." A ref inside a NESTED outlet's fill — the fill of an
    // outlet the author spelled INSIDE the branch-mounted use's own fill —
    // must capture at MOUNT time through the guarded per-mount chain and
    // write the PARENT's field (the M7 fill-ref ownership, per mount), and
    // the nested fill itself must mount with the branch (today the nested
    // fill never mounts — the mount arms address content that was never
    // inserted, the M6-era fail-open in a new location). The acceptance
    // line this test pins: the denial lifts and the mount walk captures
    // per mount, exactly like the M9 nested-outlet mounts recurse.
    let src = r#"export function App() {
  const [on, setOn] = createSignal(true);
  const [tag, setTag] = createSignal("in");
  let mark;
  return (
    <Show when={on()}>
      <Panel
        title="x"
        header={<div><Slot name="inner"><em class="none">{tag}</em></Slot></div>}
        inner={<b ref={mark}>{tag}</b>}
      />
    </Show>
  );
}

export function Panel({ title }) {
  return (
    <section>
      <h2>{title}</h2>
      <Slot name="header" />
    </section>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "permount-nested-ref.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: nested slot content of a branch-mounted use compiles (the M25 \
                 denial lifts once the mount walk grows the recursive capture walk)",
        )
        .text;
    // The use is per-mount: an Option field built in the mounting arm.
    assert!(
        text.contains("pub panel: Option<Panel>"),
        "the branch-mounted use is an Option field: {text}"
    );
    // The build body never reads the per-mount instance (it does not exist
    // until the branch mounts).
    assert!(
        !text.contains("s.panel.frag.slot_fill("),
        "the build body never reads a per-mount instance's fill directly: {text}"
    );
    // The nested fill mounts per mount, through the guarded chain: the
    // fresh header content's nested outlet takes the use site's `inner`
    // fill (the M9 nested-outlet mount, per-mount-guarded).
    assert!(
        text.matches("::lig_runtime::SlotOrigin::Fill").count() >= 2,
        "both the top-level fill and the nested fill mount per mount: {text}"
    );
    // The nested ref captures at mount time through the composed read
    // chain: the fresh header content's nested fill hole, into the
    // PARENT's ref field. The chain unwraps the instance (`as_ref`), the
    // fresh header fill (`slot_fill(1)` — the child's outlet), and the
    // nested fill (`slot_fill(0)` — the outlet the author spelled inside
    // the fill). The bind arms read the same chain with the `_mut`
    // accessors, so the non-mut `slot_fill(0usize)` step is unique to the
    // capture.
    assert!(
        text.contains(".slot_fill(0usize)"),
        "the nested capture reads through the composed guarded chain: {text}"
    );
    assert!(
        text.contains("self.ref_mark = c.hole(0usize)"),
        "the nested capture writes the parent's field: {text}"
    );
}

#[test]
fn for_event_item_branch_attaches_per_mount() {
    // The E118 foundation follow-up, zone one (docs/errors/LIG-E118.md,
    // "explanation"): "What stays denied is everything BEYOND the body
    // fragment itself — events inside list-item branches (branch-in-item
    // composition) and events inside nested list bodies (per-item ×
    // per-item). Each needs per-item control flow." M27 grows the per-item
    // control flow for the branch-in-item zone: the branch mounts PER ITEM
    // inside the per-item replay (the replay loop re-runs the item apply
    // over every live item, so the flip evaluation fans out with the
    // reconcile), the leg's handler attaches at the branch mount (per
    // fresh mount, the M15 attach discipline in a new location), and
    // dispatch rides the item-index-addressed fire fn unchanged. The
    // acceptance line this test pins: the branch-in-item denial lifts and
    // the leg's events attach per mount through the item replay.
    let src = r#"import { For, Show } from "solid-js";

export function Rows() {
  const [items, setItems] = createSignal(["alpha", "beta"]);
  const [picked, setPicked] = createSignal("");
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1}>
            <li onClick={() => setPicked(n)}>{n}</li>
          </Show>
        )}
      </For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-item-branch.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list-item branch compiles — the branch-in-item \
                 zone of the E118 discipline lifts with per-item control flow",
        )
        .text;
    // The leg mounts per item, inside the per-item replay (the apply fn),
    // guarded on the item fragment's own branch slot so a replay never
    // re-mounts a mounted leg.
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the per-item apply fn is emitted")
        .to_string();
    assert!(
        apply.contains(".mount_branch("),
        "the item branch mounts inside the per-item replay: {apply}"
    );
    assert!(
        apply.contains(".branch_is("),
        "the mount is guarded on the item's own branch slot: {apply}"
    );
    // The leg's handler attaches at the mount, per fresh mount (the M15
    // attach discipline, per mount): one attach_foreign at the leg's hole.
    assert!(
        apply.contains("attach_foreign"),
        "the leg event attaches at the branch mount: {apply}"
    );
    // The leg's bind re-applies with the item substituted on every replay
    // pass (the M14 per-item slot-bind discipline — mount once, bind per
    // replay).
    assert!(
        apply.contains(".set_text("),
        "the leg's item-bound text re-applies per replay: {apply}"
    );
    // Dispatch rides the item-index-addressed fire fn (the M15 addressing,
    // one fire fn per leg event dynamic).
    assert!(
        text.contains("pub fn fire_f"),
        "a fire fn is emitted for the leg's handler: {text}"
    );
    assert!(
        text.contains("index: usize,") && text.contains("ev: &::lig_runtime::EvData,"),
        "the leg fire fn stays index-addressed (the M15 dispatch contract): {text}"
    );
    // The leg's own reactions never join the component schedule (one
    // reaction, N live items — the M14 flush-scope discipline): no run arm
    // addresses the leg fragment.
    assert!(
        !text.contains("LEG_FRAGS"),
        "no leg addressing leaks into the component scope: {text}"
    );
}

#[test]
fn for_event_nested_list_compiles_per_item_square() {
    // The E118 foundation follow-up, zone two (docs/errors/LIG-E118.md,
    // "explanation"): "events inside nested list bodies (per-item ×
    // per-item). Each needs per-item control flow … the named foundation
    // follow-up, its own mechanism milestone, not a codegen flag." M28
    // grows the per-item control flow for the nested-list zone: the INNER
    // list mounts per OUTER item inside the per-item replay (the inner
    // reconcile addresses the ITEM fragment's own list table — one outer
    // index, one inner index), the inner handler attaches per fresh inner
    // item, and dispatch rides index-PAIR-addressed fire fns. The
    // acceptance line this test pins: the nested-list denial lifts and the
    // inner list reconciles per item inside the replay.
    let src = r#"import { For } from "solid-js";

export function Groups() {
  const [groups, setGroups] = createSignal([["alpha", "beta"]]);
  const [picked, setPicked] = createSignal("");
  return (
    <ul>
      <For each={groups()} key={(g) => g.length}>
        {(g) => (
          <For each={g} key={(n) => n}>
            {(n) => <li onClick={() => setPicked(n)}>{n}</li>}
          </For>
        )}
      </For>
    </ul>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-nested.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a nested list body compiles — the nested-list \
                 zone of the E118 discipline lifts with per-item × per-item control flow",
        )
        .text;
    // The inner reconcile is a free fn called INSIDE the outer per-item
    // apply — the fan-out rides the outer replay (one outer index, one
    // inner index).
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the outer per-item apply fn is emitted")
        .to_string();
    assert!(
        apply.contains("reconcile_item_f"),
        "the inner list reconciles inside the per-item replay: {apply}"
    );
    // The inner reconcile addresses the ITEM fragment's own list table
    // (the per-item-square state): keyed plan, list_insert with the inner
    // body template, and the attach per fresh inner item.
    let inner = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the nested-list reconcile fn is emitted")
        .to_string();
    assert!(
        inner.contains("list_insert("),
        "the inner list mounts on the item fragment's table: {inner}"
    );
    assert!(
        inner.contains(".attach("),
        "the inner handler attaches per fresh inner item: {inner}"
    );
    // The inner apply substitutes BOTH items (the outer item rides the
    // inner binds' closure).
    let inner_apply = text
        .split("fn apply_item_f")
        .nth(2)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the inner per-item apply fn is emitted")
        .to_string();
    assert!(
        inner_apply.contains("outer_item"),
        "the inner apply carries the outer item (the per-item-square surface): {inner_apply}"
    );
    // Dispatch rides the index-PAIR-addressed fire fn (the M15 addressing,
    // squared: one outer index, one inner index).
    assert!(
        text.contains("pub fn fire_f") && text.contains("outer_index: usize,"),
        "the inner fire fn stays index-pair-addressed: {text}"
    );
    // The inner body's reactions never join the component schedule (one
    // reaction, N×M live items — the M14 flush-scope discipline squared):
    // no run arm addresses the inner body.
    assert!(
        !text.contains("INNER_BODY_RX"),
        "no inner-body addressing leaks into the component scope: {text}"
    );
}

#[test]
fn for_event_doubly_nested_list_compiles_per_item_cube() {
    // The M29 report's "Remaining gaps / risks": "Per-item³ lists
    // (doubly-nested — the next level of the M28 mechanism)" — the cube
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the NESTED body compiles, the L3 list mounts per
    // inner item inside the inner replay (the L3 reconcile addresses the
    // INNER ITEM fragment's own list table — one outer index, one inner
    // index, one inner-inner index), and dispatch rides
    // index-TRIPLE-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Cube() {
  const [groups, setGroups] = createSignal([[["alpha", "beta"]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(n) => n}>
                  {(n) => <span onClick={() => setPicked(n)}>{n}</span>}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-cube.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a doubly-nested list body compiles — the per-item³ \
                 zone of the E118 discipline lifts with the M28 mechanism one level deeper",
        )
        .text;
    // The L3 reconcile rides the INNER apply — the fan-out rides the inner
    // replay (one outer index, one inner index, one inner-inner index),
    // the M28 single-mechanism discipline one level deeper.
    let inner_apply = text
        .split("fn apply_item_f")
        .nth(2)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the inner per-item apply fn is emitted")
        .to_string();
    assert!(
        inner_apply.contains("reconcile_item_f"),
        "the L3 list reconciles inside the inner replay: {inner_apply}"
    );
    // The L3 reconcile addresses the INNER ITEM fragment's own list table
    // (the per-item-cube state): keyed plan, list_insert with the L3 body
    // template, and the attach per fresh inner-inner item. The cube trio
    // precedes the L2 reconcile in emission order (the cube fns join the
    // free-fn set first), so nth(1) is the L3 reconcile.
    let cube = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the cube reconcile fn is emitted")
        .to_string();
    assert!(
        cube.contains("list_insert("),
        "the L3 list mounts on the inner item fragment's table: {cube}"
    );
    assert!(
        cube.contains(".attach("),
        "the L3 handler attaches per fresh inner-inner item: {cube}"
    );
    assert!(
        cube.contains("inner_item"),
        "the L3 reconcile carries the inner item (the per-item-cube surface): {cube}"
    );
    // Dispatch rides the index-TRIPLE-addressed fire fn: one outer index,
    // one inner index, one inner-inner index (prettyplease puts each param
    // on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,"),
        "the L3 fire fn stays index-triple-addressed: {text}"
    );
}

#[test]
fn for_event_quad_nested_list_compiles_per_item_quad() {
    // The M30 report's "Remaining gaps / risks": "Per-item⁴ lists (a list
    // on the L3 body) keep the precise E118 denial — … the M27→M28→M30
    // precedent suggests one level per mechanism milestone" — the quad
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L3 body compiles, the L4 list mounts per
    // inner-inner item inside the cube replay (the L4 reconcile addresses
    // the CUBE ITEM fragment's own list table — one outer index, one inner
    // index, one cube index, one inner-inner-inner index), and dispatch
    // rides index-QUAD-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Quad() {
  const [groups, setGroups] = createSignal([[[["alpha", "beta"]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(n) => n}>
                        {(n) => <span onClick={() => setPicked(n)}>{n}</span>}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-quad.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L3 body compiles — the per-item⁴ \
                 zone of the E118 discipline lifts with the M30 mechanism one level deeper",
        )
        .text;
    // The L4 reconcile rides the CUBE apply — the fan-out rides the cube
    // replay (one outer index, one inner index, one cube index, one
    // inner-inner-inner index), the M30 single-mechanism discipline one
    // level deeper.
    let cube_apply = text
        .split("fn apply_item_f")
        .nth(3)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the cube per-item apply fn is emitted")
        .to_string();
    assert!(
        cube_apply.contains("reconcile_item_f"),
        "the L4 list reconciles inside the cube replay: {cube_apply}"
    );
    // The L4 reconcile addresses the CUBE ITEM fragment's own list table
    // (the per-item⁴ state): keyed plan, list_insert with the L4 body
    // template, and the attach per fresh inner-inner-inner item. The quad
    // trio precedes the L3 reconcile in emission order (the quad fns join
    // the free-fn set first), so nth(1) is the L4 reconcile.
    let quad = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the quad reconcile fn is emitted")
        .to_string();
    assert!(
        quad.contains("list_insert("),
        "the L4 list mounts on the cube item fragment's table: {quad}"
    );
    assert!(
        quad.contains(".attach("),
        "the L4 handler attaches per fresh inner-inner-inner item: {quad}"
    );
    assert!(
        quad.contains("cube_item"),
        "the L4 reconcile carries the cube item (the per-item⁴ surface): {quad}"
    );
    // Dispatch rides the index-QUAD-addressed fire fn: one outer index, one
    // inner index, one cube index, one inner-inner-inner index
    // (prettyplease puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,"),
        "the L4 fire fn stays index-quad-addressed: {text}"
    );
}

#[test]
fn for_event_penta_nested_list_compiles_per_item_penta() {
    // The M36 report's "Remaining gaps / risks": "Per-item⁵ lists (a list
    // on the L4 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the penta
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L4 body compiles, the L5 list mounts per
    // inner-inner-inner item inside the quad replay (the L5 reconcile
    // addresses the QUAD ITEM fragment's own list table — one outer index,
    // one inner index, one cube index, one quad index, one
    // inner-inner-inner-inner index), and dispatch rides
    // index-QUINT-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Penta() {
  const [groups, setGroups] = createSignal([[[[["alpha", "beta"]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(n) => n}>
                              {(n) => <span onClick={() => setPicked(n)}>{n}</span>}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-penta.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L4 body compiles — the per-item⁵ \
                 zone of the E118 discipline lifts with the M36 mechanism one level deeper",
        )
        .text;
    // The L5 reconcile rides the QUAD apply — the fan-out rides the quad
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one inner-inner-inner-inner index), the M36 single-mechanism
    // discipline one level deeper.
    let quad_apply = text
        .split("fn apply_item_f")
        .nth(4)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the quad per-item apply fn is emitted")
        .to_string();
    assert!(
        quad_apply.contains("reconcile_item_f"),
        "the L5 list reconciles inside the quad replay: {quad_apply}"
    );
    // The L5 reconcile addresses the QUAD ITEM fragment's own list table
    // (the per-item⁵ state): keyed plan, list_insert with the L5 body
    // template, and the attach per fresh inner-inner-inner-inner item. The
    // penta trio precedes the L4 reconcile in emission order (the penta fns
    // join the free-fn set first), so nth(1) is the L5 reconcile.
    let penta = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the penta reconcile fn is emitted")
        .to_string();
    assert!(
        penta.contains("list_insert("),
        "the L5 list mounts on the quad item fragment's table: {penta}"
    );
    assert!(
        penta.contains(".attach("),
        "the L5 handler attaches per fresh inner-inner-inner-inner item: {penta}"
    );
    assert!(
        penta.contains("quad_item"),
        "the L5 reconcile carries the quad item (the per-item⁵ surface): {penta}"
    );
    // Dispatch rides the index-QUINT-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one
    // inner-inner-inner-inner index (prettyplease puts each param on its
    // own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,"),
        "the L5 fire fn stays index-quint-addressed: {text}"
    );
}

#[test]
fn for_event_hexa_nested_list_compiles_per_item_hexa() {
    // The M37 report's "Remaining gaps / risks": "Per-item⁶ lists (a list
    // on the L5 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the hexa
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L5 body compiles, the L6 list mounts per
    // inner-inner-inner-inner item inside the penta replay (the L6
    // reconcile addresses the PENTA ITEM fragment's own list table — one
    // outer index, one inner index, one cube index, one quad index, one
    // penta index, one inner-inner-inner-inner-inner index), and dispatch
    // rides index-HEXA-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Hexa() {
  const [groups, setGroups] = createSignal([[[[[["alpha", "beta"]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n}>
                                    {(n) => <span onClick={() => setPicked(n)}>{n}</span>}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-hexa.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L5 body compiles — the per-item⁶ \
                 zone of the E118 discipline lifts with the M37 mechanism one level deeper",
        )
        .text;
    // The L6 reconcile rides the PENTA apply — the fan-out rides the penta
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one inner-inner-inner-inner-inner index), the
    // M36 single-mechanism discipline two lists deeper.
    let penta_apply = text
        .split("fn apply_item_f")
        .nth(5)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the penta per-item apply fn is emitted")
        .to_string();
    assert!(
        penta_apply.contains("reconcile_item_f"),
        "the L6 list reconciles inside the penta replay: {penta_apply}"
    );
    // The L6 reconcile addresses the PENTA ITEM fragment's own list table
    // (the per-item⁶ state): keyed plan, list_insert with the L6 body
    // template, and the attach per fresh inner-inner-inner-inner-inner
    // item. The hexa trio precedes the L5 reconcile in emission order (the
    // hexa fns join the free-fn set first), so nth(1) is the L6 reconcile.
    let hexa = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the hexa reconcile fn is emitted")
        .to_string();
    assert!(
        hexa.contains("list_insert("),
        "the L6 list mounts on the penta item fragment's table: {hexa}"
    );
    assert!(
        hexa.contains(".attach("),
        "the L6 handler attaches per fresh inner-inner-inner-inner-inner item: {hexa}"
    );
    assert!(
        hexa.contains("penta_item"),
        "the L6 reconcile carries the penta item (the per-item⁶ surface): {hexa}"
    );
    // Dispatch rides the index-HEXA-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one penta index, one
    // inner-inner-inner-inner-inner index (prettyplease puts each param on
    // its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,"),
        "the L6 fire fn stays index-hexa-addressed: {text}"
    );
}

#[test]
fn for_event_hepta_nested_list_compiles_per_item_hepta() {
    // The M38 report's "Remaining gaps / risks": "Per-item⁷ lists (a list
    // on the L6 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the hepta
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L6 body compiles, the L7 list mounts per
    // inner-inner-inner-inner-inner item inside the hexa replay (the L7
    // reconcile addresses the HEXA ITEM fragment's own list table — one
    // outer index, one inner index, one cube index, one quad index, one
    // penta index, one hexa index, one
    // inner-inner-inner-inner-inner-inner index), and dispatch rides
    // index-HEPTA-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Hepta() {
  const [groups, setGroups] = createSignal([[[[[[["alpha", "beta"]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w}>
                                          {(w) => <b onClick={() => setPicked(w)}>{w}</b>}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-hepta.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L6 body compiles — the per-item⁷ \
                 zone of the E118 discipline lifts with the M38 mechanism one level deeper",
        )
        .text;
    // The L7 reconcile rides the HEXA apply — the fan-out rides the hexa
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one
    // inner-inner-inner-inner-inner-inner index), the M38 single-mechanism
    // discipline one list deeper.
    let hexa_apply = text
        .split("fn apply_item_f")
        .nth(6)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the hexa per-item apply fn is emitted")
        .to_string();
    assert!(
        hexa_apply.contains("reconcile_item_f"),
        "the L7 list reconciles inside the hexa replay: {hexa_apply}"
    );
    // The L7 reconcile addresses the HEXA ITEM fragment's own list table
    // (the per-item⁷ state): keyed plan, list_insert with the L7 body
    // template, and the attach per fresh inner-inner-inner-inner-inner
    // item. The hepta trio precedes the L6 reconcile in emission order (the
    // hepta fns join the free-fn set first), so nth(1) is the L7 reconcile.
    let hepta = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the hepta reconcile fn is emitted")
        .to_string();
    assert!(
        hepta.contains("list_insert("),
        "the L7 list mounts on the hexa item fragment's table: {hepta}"
    );
    assert!(
        hepta.contains(".attach("),
        "the L7 handler attaches per fresh inner-inner-inner-inner-inner-inner item: {hepta}"
    );
    assert!(
        hepta.contains("hexa_item"),
        "the L7 reconcile carries the hexa item (the per-item⁷ surface): {hepta}"
    );
    // Dispatch rides the index-HEPTA-addressed fire fn: one outer index,
    // one inner index, one cube index, one quad index, one penta index,
    // one hexa index, one inner-inner-inner-inner-inner-inner index
    // (prettyplease puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,"),
        "the L7 fire fn stays index-hepta-addressed: {text}"
    );
}

#[test]
fn for_event_octo_nested_list_compiles_per_item_octo() {
    // The M40 report's "Remaining gaps / risks": "Per-item⁸ lists (a list
    // on the L7 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the octo
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L7 body compiles, the L8 list mounts per
    // inner-inner-inner-inner-inner-inner item inside the hepta replay (the
    // L8 reconcile addresses the HEPTA ITEM fragment's own list table — one
    // outer index, one inner index, one cube index, one quad index, one
    // penta index, one hexa index, one hepta index, one
    // inner-inner-inner-inner-inner-inner-inner index), and dispatch rides
    // index-OCT-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Octo() {
  const [groups, setGroups] = createSignal([[[[[[[["alpha", "beta"]]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w.length}>
                                          {(w) => (
                                            <b>
                                              <For each={w} key={(x) => x}>
                                                {(x) => <i onClick={() => setPicked(x)}>{x}</i>}
                                              </For>
                                            </b>
                                          )}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-octo.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L7 body compiles — the per-item⁸ \
                 zone of the E118 discipline lifts with the M39 mechanism one level deeper",
        )
        .text;
    // The L8 reconcile rides the HEPTA apply — the fan-out rides the hepta
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one
    // inner-inner-inner-inner-inner-inner-inner index), the M39
    // single-mechanism discipline one list deeper.
    let hepta_apply = text
        .split("fn apply_item_f")
        .nth(7)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the hepta per-item apply fn is emitted")
        .to_string();
    assert!(
        hepta_apply.contains("reconcile_item_f"),
        "the L8 list reconciles inside the hepta replay: {hepta_apply}"
    );
    // The L8 reconcile addresses the HEPTA ITEM fragment's own list table
    // (the per-item⁸ state): keyed plan, list_insert with the L8 body
    // template, and the attach per fresh inner-inner-inner-inner-inner-
    // inner item. The octo trio precedes the L7 reconcile in emission order
    // (the octo fns join the free-fn set first), so nth(1) is the L8
    // reconcile.
    let octo = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the octo reconcile fn is emitted")
        .to_string();
    assert!(
        octo.contains("list_insert("),
        "the L8 list mounts on the hepta item fragment's table: {octo}"
    );
    assert!(
        octo.contains(".attach("),
        "the L8 handler attaches per fresh inner-inner-inner-inner-inner-inner-inner item: {octo}"
    );
    assert!(
        octo.contains("hepta_item"),
        "the L8 reconcile carries the hepta item (the per-item⁸ surface): {octo}"
    );
    // Dispatch rides the index-OCT-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one penta index, one
    // hexa index, one hepta index, one
    // inner-inner-inner-inner-inner-inner-inner index (prettyplease puts
    // each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,")
            && text.contains("hepta_index: usize,"),
        "the L8 fire fn stays index-oct-addressed: {text}"
    );
}

#[test]
fn for_event_nono_nested_list_compiles_per_item_nono() {
    // The M41 report's "Remaining gaps / risks": "Per-item⁹ lists (a list
    // on the L8 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the nono
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L8 body compiles, the L9 list mounts per
    // inner-inner-inner-inner-inner-inner-inner item inside the octo replay (the
    // L9 reconcile addresses the OCTO ITEM fragment's own list table — one
    // outer index, one inner index, one cube index, one quad index, one
    // penta index, one hexa index, one hepta index, one octo index, one
    // inner-inner-inner-inner-inner-inner-inner-inner index), and dispatch rides
    // index-NON-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Nono() {
  const [groups, setGroups] = createSignal([[[[[[[[["alpha", "beta"]]]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w.length}>
                                          {(w) => (
                                            <b>
                                              <For each={w} key={(x) => x.length}>
                                                {(x) => (
                                                  <i>
                                                    <For each={x} key={(y) => y}>
                                                      {(y) => <em onClick={() => setPicked(y)}>{y}</em>}
                                                    </For>
                                                  </i>
                                                )}
                                              </For>
                                            </b>
                                          )}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-nono.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L8 body compiles — the per-item⁹ \
                 zone of the E118 discipline lifts with the M41 mechanism one level deeper",
        )
        .text;
    // The L9 reconcile rides the OCTO apply — the fan-out rides the octo
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one octo
    // index, one inner-inner-inner-inner-inner-inner-inner-inner index), the
    // M41 single-mechanism discipline one list deeper.
    let octo_apply = text
        .split("fn apply_item_f")
        .nth(8)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the octo per-item apply fn is emitted")
        .to_string();
    assert!(
        octo_apply.contains("reconcile_item_f"),
        "the L9 list reconciles inside the octo replay: {octo_apply}"
    );
    // The L9 reconcile addresses the OCTO ITEM fragment's own list table
    // (the per-item⁹ state): keyed plan, list_insert with the L9 body
    // template, and the attach per fresh inner-inner-inner-inner-inner-
    // inner-inner item. The nono trio precedes the L8 reconcile in emission
    // order (the nono fns join the free-fn set first), so nth(1) is the L9
    // reconcile.
    let nono = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the nono reconcile fn is emitted")
        .to_string();
    assert!(
        nono.contains("list_insert("),
        "the L9 list mounts on the octo item fragment's table: {nono}"
    );
    assert!(
        nono.contains(".attach("),
        "the L9 handler attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner item: {nono}"
    );
    assert!(
        nono.contains("octo_item"),
        "the L9 reconcile carries the octo item (the per-item⁹ surface): {nono}"
    );
    // Dispatch rides the index-NON-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one penta index, one
    // hexa index, one hepta index, one octo index, one
    // inner-inner-inner-inner-inner-inner-inner-inner index (prettyplease
    // puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,")
            && text.contains("hepta_index: usize,")
            && text.contains("octo_index: usize,"),
        "the L9 fire fn stays index-non-addressed: {text}"
    );
}

#[test]
fn for_event_dec_nested_list_compiles_per_item_dec() {
    // The M42 report's "Remaining gaps / risks": "Per-item¹⁰ lists (a list
    // on the L9 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the dec
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L9 body compiles, the L10 list mounts per
    // inner-inner-inner-inner-inner-inner-inner-inner item inside the nono
    // replay (the L10 reconcile addresses the NONO ITEM fragment's own list
    // table — one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one octo
    // index, one nono index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner index), and
    // dispatch rides index-DEC-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Dec() {
  const [groups, setGroups] = createSignal([[[[[[[[[["alpha", "beta"]]]]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w.length}>
                                          {(w) => (
                                            <b>
                                              <For each={w} key={(x) => x.length}>
                                                {(x) => (
                                                  <i>
                                                    <For each={x} key={(y) => y.length}>
                                                      {(y) => (
                                                        <em>
                                                          <For each={y} key={(z) => z}>
                                                            {(z) => <u onClick={() => setPicked(z)}>{z}</u>}
                                                          </For>
                                                        </em>
                                                      )}
                                                    </For>
                                                  </i>
                                                )}
                                              </For>
                                            </b>
                                          )}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-dec.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L9 body compiles — the per-item¹⁰ \
                 zone of the E118 discipline lifts with the M42 mechanism one level deeper",
        )
        .text;
    // The L10 reconcile rides the NONO apply — the fan-out rides the nono
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one octo
    // index, one nono index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner index), the
    // M42 single-mechanism discipline one list deeper.
    let nono_apply = text
        .split("fn apply_item_f")
        .nth(9)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the nono per-item apply fn is emitted")
        .to_string();
    assert!(
        nono_apply.contains("reconcile_item_f"),
        "the L10 list reconciles inside the nono replay: {nono_apply}"
    );
    // The L10 reconcile addresses the NONO ITEM fragment's own list table
    // (the per-item¹⁰ state): keyed plan, list_insert with the L10 body
    // template, and the attach per fresh inner-inner-inner-inner-inner-
    // inner-inner-inner item. The dec trio precedes the L9 reconcile in
    // emission order (the dec fns join the free-fn set first), so nth(1) is
    // the L10 reconcile.
    let dec = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the dec reconcile fn is emitted")
        .to_string();
    assert!(
        dec.contains("list_insert("),
        "the L10 list mounts on the nono item fragment's table: {dec}"
    );
    assert!(
        dec.contains(".attach("),
        "the L10 handler attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner item: {dec}"
    );
    assert!(
        dec.contains("nono_item"),
        "the L10 reconcile carries the nono item (the per-item¹⁰ surface): {dec}"
    );
    // Dispatch rides the index-DEC-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one penta index, one
    // hexa index, one hepta index, one octo index, one nono index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner index
    // (prettyplease puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,")
            && text.contains("hepta_index: usize,")
            && text.contains("octo_index: usize,")
            && text.contains("nono_index: usize,"),
        "the L10 fire fn stays index-dec-addressed: {text}"
    );
}

#[test]
fn for_event_undec_nested_list_compiles_per_item_undec() {
    // The M43 report's "Remaining gaps / risks": "Per-item¹¹ lists (a list
    // on the L10 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the undec
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L10 body compiles, the L11 list mounts per
    // inner-inner-inner-inner-inner-inner-inner-inner-inner item inside the
    // dec replay (the L11 reconcile addresses the DEC ITEM fragment's own
    // list table — one outer index, one inner index, one cube index, one
    // quad index, one penta index, one hexa index, one hepta index, one
    // octo index, one nono index, one dec index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner index),
    // and dispatch rides index-UNDEC-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Undec() {
  const [groups, setGroups] = createSignal([[[[[[[[[[["alpha", "beta"]]]]]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w.length}>
                                          {(w) => (
                                            <b>
                                              <For each={w} key={(x) => x.length}>
                                                {(x) => (
                                                  <i>
                                                    <For each={x} key={(y) => y.length}>
                                                      {(y) => (
                                                        <em>
                                                          <For each={y} key={(z) => z.length}>
                                                            {(z) => (
                                                              <u>
                                                                <For each={z} key={(q) => q}>
                                                                  {(q) => <u onClick={() => setPicked(q)}>{q}</u>}
                                                                </For>
                                                              </u>
                                                            )}
                                                          </For>
                                                        </em>
                                                      )}
                                                    </For>
                                                  </i>
                                                )}
                                              </For>
                                            </b>
                                          )}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-undec.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L10 body compiles — the per-item¹¹ \
                 zone of the E118 discipline lifts with the M43 mechanism one level deeper",
        )
        .text;
    // The L11 reconcile rides the DEC apply — the fan-out rides the dec
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one octo
    // index, one nono index, one dec index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner index),
    // the M43 single-mechanism discipline one list deeper.
    let dec_apply = text
        .split("fn apply_item_f")
        .nth(10)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the dec per-item apply fn is emitted")
        .to_string();
    assert!(
        dec_apply.contains("reconcile_item_f"),
        "the L11 list reconciles inside the dec replay: {dec_apply}"
    );
    // The L11 reconcile addresses the DEC ITEM fragment's own list table
    // (the per-item¹¹ state): keyed plan, list_insert with the L11 body
    // template, and the attach per fresh inner-inner-inner-inner-inner-
    // inner-inner-inner-inner item. The undec trio precedes the L10
    // reconcile in emission order (the undec fns join the free-fn set
    // first), so nth(1) is the L11 reconcile.
    let undec = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the undec reconcile fn is emitted")
        .to_string();
    assert!(
        undec.contains("list_insert("),
        "the L11 list mounts on the dec item fragment's table: {undec}"
    );
    assert!(
        undec.contains(".attach("),
        "the L11 handler attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner item: {undec}"
    );
    assert!(
        undec.contains("dec_item"),
        "the L11 reconcile carries the dec item (the per-item¹¹ surface): {undec}"
    );
    // Dispatch rides the index-UNDEC-addressed fire fn: one outer index, one
    // inner index, one cube index, one quad index, one penta index, one
    // hexa index, one hepta index, one octo index, one nono index, one dec
    // index, one inner-inner-inner-inner-inner-inner-inner-inner-inner-
    // inner index (prettyplease puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,")
            && text.contains("hepta_index: usize,")
            && text.contains("octo_index: usize,")
            && text.contains("nono_index: usize,")
            && text.contains("dec_index: usize,"),
        "the L11 fire fn stays index-undec-addressed: {text}"
    );
}

#[test]
fn for_event_tredec_nested_list_compiles_per_item_tredec() {
    // The M45 report's "Remaining gaps / risks": "Per-item¹³ lists (a list
    // on the L12 body) keep the precise E118 denial — the next level keeps
    // the one-level-per-milestone recipe (carried, unchanged)" — the tredec
    // zone of the E118 discipline lifts. The acceptance line this test
    // pins: a For on the L12 body compiles, the L13 list mounts per
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item
    // inside the dodec replay (the L13 reconcile addresses the DODEC ITEM
    // fragment's own list table — one outer index, one inner index, one
    // cube index, one quad index, one penta index, one hexa index, one
    // hepta index, one octo index, one nono index, one dec index, one
    // undec index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
    // index), and dispatch rides index-TREDEC-addressed fire fns.
    let src = r#"import { For } from "solid-js";

export function Tredec() {
  const [groups, setGroups] = createSignal([[[[[[[[[[[[["alpha", "beta"]]]]]]]]]]]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(t) => t.length}>
                  {(t) => (
                    <div>
                      <For each={t} key={(u) => u.length}>
                        {(u) => (
                          <p>
                            <For each={u} key={(v) => v.length}>
                              {(v) => (
                                <section>
                                  <For each={v} key={(n) => n.length}>
                                    {(n) => (
                                      <span>
                                        <For each={n} key={(w) => w.length}>
                                          {(w) => (
                                            <b>
                                              <For each={w} key={(x) => x.length}>
                                                {(x) => (
                                                  <i>
                                                    <For each={x} key={(y) => y.length}>
                                                      {(y) => (
                                                        <em>
                                                          <For each={y} key={(z) => z.length}>
                                                            {(z) => (
                                                              <u>
                                                                <For each={z} key={(q) => q.length}>
                                                                  {(q) => (
                                                                    <u>
                                                                      <For each={q} key={(r) => r.length}>
                                                                        {(r) => (
                                                                          <u>
                                                                            <For each={r} key={(s2) => s2}>
                                                                              {(s2) => <u onClick={() => setPicked(s2)}>{s2}</u>}
                                                                            </For>
                                                                          </u>
                                                                        )}
                                                                      </For>
                                                                    </u>
                                                                  )}
                                                                </For>
                                                              </u>
                                                            )}
                                                          </For>
                                                        </em>
                                                      )}
                                                    </For>
                                                  </i>
                                                )}
                                              </For>
                                            </b>
                                          )}
                                        </For>
                                      </span>
                                    )}
                                  </For>
                                </section>
                              )}
                            </For>
                          </p>
                        )}
                      </For>
                    </div>
                  )}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
"#;
    let module = lig_parse_solid::lower_module(src, "for-event-tredec.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: an event inside a list on the L11 body compiles — the per-item¹² \
                 zone of the E118 discipline lifts with the M44 mechanism one level deeper",
        )
        .text;
    // The L12 reconcile rides the UNDEC apply — the fan-out rides the undec
    // replay (one outer index, one inner index, one cube index, one quad
    // index, one penta index, one hexa index, one hepta index, one octo
    // index, one nono index, one dec index, one undec index, one dodec index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-
    // inner index), the M44 single-mechanism discipline one list deeper.
    let undec_apply = text
        .split("fn apply_item_f")
        .nth(11)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the undec per-item apply fn is emitted")
        .to_string();
    assert!(
        undec_apply.contains("reconcile_item_f"),
        "the L12 list reconciles inside the undec replay: {undec_apply}"
    );
    // The L13 reconcile addresses the DODEC ITEM fragment's own list table
    // (the per-item¹³ state): keyed plan, list_insert with the L13 body
    // template, and the attach per fresh inner-inner-inner-inner-inner-
    // inner-inner-inner-inner-inner-inner item. The tredec trio precedes
    // the L12 reconcile in emission order (the tredec fns join the free-fn
    // set first), so nth(1) is the L13 reconcile.
    let tredec = text
        .split("fn reconcile_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the tredec reconcile fn is emitted")
        .to_string();
    assert!(
        tredec.contains("list_insert("),
        "the L13 list mounts on the dodec item fragment's table: {tredec}"
    );
    assert!(
        tredec.contains(".attach("),
        "the L13 handler attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item: {tredec}"
    );
    assert!(
        tredec.contains("dodec_item"),
        "the L13 reconcile carries the dodec item (the per-item¹³ surface): {tredec}"
    );
    // Dispatch rides the index-TREDEC-addressed fire fn: one outer index,
    // one inner index, one cube index, one quad index, one penta index, one
    // hexa index, one hepta index, one octo index, one nono index, one dec
    // index, one undec index, one dodec index, one
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-
    // inner index (prettyplease puts each param on its own line).
    assert!(
        text.contains("pub fn fire_f")
            && text.contains("outer_index: usize,")
            && text.contains("inner_index: usize,")
            && text.contains("cube_index: usize,")
            && text.contains("quad_index: usize,")
            && text.contains("penta_index: usize,")
            && text.contains("hexa_index: usize,")
            && text.contains("hepta_index: usize,")
            && text.contains("octo_index: usize,")
            && text.contains("nono_index: usize,")
            && text.contains("dec_index: usize,")
            && text.contains("undec_index: usize,")
            && text.contains("dodec_index: usize,"),
        "the L13 fire fn stays index-tredec-addressed: {text}"
    );
}

#[test]
fn item_branch_use_mounts_per_item_per_mount() {
    // The branch-in-item component lift (docs/m51/REPORT.md, "Remaining
    // gaps / risks", first bullet): "The branch-in-item leg's receiver
    // keeps the precise denial — the frontends deny its component uses
    // outright, so the receiver is unreachable until a frontend lift of
    // its own (one mechanism per milestone)." M52 is that frontend lift of
    // its own: a component use inside a list-item branch ADMITS — the use
    // mounts per item × per mount through the item replay's branch arm
    // (the M27 arm grows the build: `build` + attach + store at the flip,
    // take + teardown at the unmount), the leg's per-item props re-apply
    // per replay pass through the M13 children-fn discipline, and the
    // per-item × per-mount instance store mirrors the keyed plan ops
    // WITHOUT building (the flip builds, the plan mirrors). The fill-ref
    // receiver keeps its precise denial (the next mechanism).
    let src = r#"import { For, Show } from "solid-js";
export function App() {
  const [items, setItems] = createSignal(["alpha", "beta"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1}>
            <Panel label={n} />
          </Show>
        )}
      </For>
    </ul>
  );
}

export function Panel({ label }) {
  return <b class="tag">{label}</b>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "item-branch-use.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: a component use inside a list-item branch compiles — the frontend \
                 lift of its own (M52) makes the branch-in-item component surface reachable",
        )
        .text;
    // The per-item × per-mount instance store (the M13 element shape, the
    // M10 Option identity, keyed per item by the reconcile's mirrors).
    assert!(
        text.contains("pub panel: ::alloc::vec::Vec<::core::option::Option<Panel>>"),
        "the leg use owns a per-item × per-mount instance store: {text}"
    );
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the per-item apply fn is emitted")
        .to_string();
    // The flip builds per item × per mount: the flip arm calls the per-use
    // build helper inside the mounting arm (the M10 spelling, decomposed
    // one fn per moment to keep the §9.3 cyclomatic budget of the apply
    // untouched — the M51 module-level trio's discipline).
    assert!(
        text.contains("fn branch_use_build_f")
            && text.contains("fn branch_use_dispose_f")
            && text.contains("fn branch_use_replay_f"),
        "the flip helpers exist (build / dispose / replay, one per use site): {text}"
    );
    assert!(
        text.contains("Panel::build(h, PanelProps::default())"),
        "the flip build creates the child instance per item × per mount: {text}"
    );
    assert!(
        text.contains("h.insert(n, inst.frag.roots()[0], 0)"),
        "the fresh instance attaches at the leg's use hole: {text}"
    );
    assert!(
        text.contains("*s = ::core::option::Option::Some(inst)"),
        "the instance stores at the item slot: {text}"
    );
    assert!(
        apply.contains("branch_use_build_f")
            && apply.contains("branch_use_dispose_f")
            && apply.contains("branch_use_replay_f"),
        "the flip arm drives the helpers per item (build at the mount, dispose at the          transition, replay per pass): {apply}"
    );
    // The unmount disposes with the branch (the M10 total-teardown
    // discipline, per item): the item slot's instance is taken and torn
    // down when the flip mounts the other state.
    assert!(
        text.contains("s.take()") && text.contains("inst.frag.teardown(h)"),
        "the unmount takes and tears the instance down per item: {text}"
    );
    // The leg's per-item props re-apply per replay pass through the M13
    // children-fn discipline (mounted-guarded by the instance itself).
    assert!(
        text.contains("fn children_f"),
        "the leg use's children fn exists (the per-item props re-application): {text}"
    );
    let reconcile = text
        .split("fn reconcile_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the keyed reconcile fn is emitted")
        .to_string();
    // The keyed plan mirrors the store WITHOUT building (the flip builds,
    // the plan mirrors): insert slots `None` (the instance mounts only if
    // the item's flip is on), remove tears down, move repositions.
    assert!(
        reconcile.contains("self.panel.insert(index, ::core::option::Option::None)"),
        "the insert arm slots None (the flip owns the build): {reconcile}"
    );
    assert!(
        !reconcile.contains("Panel::build"),
        "the reconcile never builds the leg store (the flip owns it): {reconcile}"
    );
    assert!(
        reconcile.contains("self.panel.remove(index)")
            && reconcile.contains("inst.frag.teardown(h)"),
        "the remove arm tears the item's instance down with the item: {reconcile}"
    );
}

#[test]
fn item_branch_use_branch_fill_ref_compiles_and_pulls_per_item_per_mount() {
    // The branch-in-item leg's fill-ref receiver (ADR-0066 §4, "Decision 4":
    // "a fill ref on a leg use keeps the receiver denial — the M51 backstop
    // redrawn: the M52 lift admits the uses, the per-item × per-mount store
    // does not deliver fill refs yet (the receiver is the next mechanism)";
    // and docs/m52/REPORT.md, "Remaining gaps / risks", first bullet, the
    // same line). M53 is that receiver: a `ref` in the branch-mount fill of
    // a component use on a DIRECT If leg of a For body ADMITS — the parent
    // declares a per-item × per-mount ref store (`ref_{name}_f{leg}_d{di}`:
    // `Vec<Option<NodeId>>`, one slot per item — the leg mounts at most
    // once per item), the keyed plan mirrors it WITHOUT pulling (insert
    // slots `None`, move repositions, remove drops), and the `branch_use_build`
    // helper pulls at the flip (the instance builds per item × per mount,
    // not at the reconcile insert) with `branch_use_replay` re-pulling per
    // replay pass. The capture rides the existing fill callback
    // (`Fragment::capture_ref` on the mounted fill, unchanged since ADR-0062).
    let src = r#"import { For, Show } from "solid-js";
export function App() {
  let mark;
  const [items, setItems] = createSignal(["alpha", "b"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1} fallback={<Badge label={n} />}>
            <Panel body={<b ref={mark}>hit</b>} />
          </Show>
        )}
      </For>
    </ul>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}

export function Badge({ label }) {
  return <i class="mini">{label}</i>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "item-branch-fill-ref.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: a ref in a leg use's branch-fill compiles — the branch-in-item leg's \
             fill-ref receiver (M53) delivers the capture per item × per mount through the \
             item replay's branch arm",
        )
        .text;
    // The per-item × per-mount ref store (the M13 element shape, one slot
    // per item — keyed per use site by the `legs_f{body}_d{di}` discipline).
    assert!(
        text.contains("pub ref_mark_f")
            && text.contains(
                "::alloc::vec::Vec<\n            ::core::option::Option<::lig_runtime::NodeId>,\n        >"
            ),
        "the leg use owns a per-item ref store (`ref_mark_f{{leg}}_d{{di}}: Vec<Option<NodeId>>`): {text}"
    );
    // The keyed plan mirrors the ref store WITHOUT pulling (insert slots
    // `None`, move repositions, remove drops — the capture rides the
    // instance's own fragment, M13-stable moves reposition it).
    let reconcile = text
        .split("fn reconcile_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the reconcile is emitted")
        .to_string();
    assert!(
        reconcile.contains("ref_mark_f")
            && reconcile.contains(".insert(index, ::core::option::Option::None)"),
        "the insert arm slots `None` into the ref store (the flip pulls later): {reconcile}"
    );
    assert!(
        reconcile.contains(".remove(index)"),
        "the remove arm drops the ref entry with the item: {reconcile}"
    );
    // The flip helpers exist (build / dispose / replay — the M52 trio).
    assert!(
        text.contains("fn branch_use_build_f")
            && text.contains("fn branch_use_dispose_f")
            && text.contains("fn branch_use_replay_f"),
        "the flip helpers exist (the M52 per-use trio): {text}"
    );
    // The capture records on the mounted fill (ADR-0062, unchanged) and the
    // pull resolves it through the child's fill container — both the flip's
    // build moment and the replay's re-pull land the node in the per-item
    // ref slot.
    assert!(
        text.contains("f.capture_ref(0usize, n)"),
        "the fill callback records the capture (ADR-0062, unchanged): {text}"
    );
    assert!(
        text.contains(".and_then(|f| f.captured_ref(0usize))"),
        "the pull resolves the recorded capture through the child's fill container: {text}"
    );
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the per-item apply fn is emitted")
        .to_string();
    assert!(
        apply.contains("ref_mark_f") && apply.contains("[ix] = ::core::option::Option::Some(n)"),
        "the apply writes the pulled node into the per-item ref slot (the flip + the replay re-pull): {apply}"
    );
}

#[test]
fn composed_item_branch_use_branch_fill_ref_compiles_and_pulls_per_item_per_mount() {
    // The branch-in-item leg's fill-ref receiver on a COMPOSED list body
    // (ADR-0067 §4's named follow-up — docs/m53/REPORT.md, "Remaining gaps /
    // risks", first bullet: "A `ref` in a branch-in-item leg's branch-fill on
    // a COMPOSED list body keeps the precise denial — the receiver rides the
    // DIRECT item replay's branch arm (the `branch_use_build`/`replay` helpers
    // the direct `emit_item_method` emits); a composed list body's reconcile
    // owns its own apply fn (the receiver-parameterized shape), so the pull's
    // moment is the composed apply's flip arm — a follow-up of its own"; and
    // the CHANGELOG M53 entry's same line: "A COMPOSED list body's leg-use
    // fill ref keeps the precise denial (the receiver rides the DIRECT item
    // replay's branch arm; the composed reconcile's own apply fn wires the
    // pull in a follow-up)"). The composed reconcile already threads the
    // leg-ref mirrors + apply args for parity (emit_list_method_composed);
    // `emit_item_method` — shared across the direct and composed reconciles —
    // already emits `apply_item_f` with the `branch_use_build` pull and the
    // `branch_use_replay` re-pull for the leg refs. The follow-up is lifting
    // the composed denial guard so the per-item × per-mount ref store flows
    // through the composed apply's flip arm unchanged.
    let src = r#"import { Show, For } from "solid-js";
export function App() {
  let mark;
  const [on, setOn] = createSignal(true);
  const [rows, setRows] = createSignal(["alpha", "b"]);
  return (
    <Show when={on()}>
      <ul>
        <For each={rows()} key={(n) => n}>
          {(n) => (
            <Show when={n.length > 1} fallback={<Badge label={n} />}>
              <Panel body={<b ref={mark}>hit</b>} />
            </Show>
          )}
        </For>
      </ul>
    </Show>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}

export function Badge({ label }) {
  return <i class="mini">{label}</i>;
}
"#;
    let module =
        lig_parse_solid::lower_module(src, "item-branch-fill-ref-composed.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect(
            "codegen: a ref in a leg use's branch-fill on a COMPOSED list body compiles — the \
             branch-in-item leg's fill-ref receiver (ADR-0067 §4's follow-up) delivers the capture \
             per item × per mount through the composed apply's flip arm",
        )
        .text;
    // The per-item × per-mount ref store (the M13 element shape, one slot per
    // item — keyed per use site by the `legs_f{body}_d{di}` discipline). The
    // composed reconcile threads the ref field as a `&mut Vec` param (the M13
    // store plumbing, the M27 leg-tracker precedent — the receiver-parameterized
    // associated fn takes no `self`).
    assert!(
        text.contains("pub ref_mark_f") && text.contains("&mut ::alloc::vec::Vec<"),
        "the leg use owns a per-item ref store threaded through the composed reconcile as a `&mut \
         Vec` param (`ref_mark_f{{leg}}_d{{di}}: Vec<Option<NodeId>>`): {text}"
    );
    // The composed keyed plan mirrors the ref store WITHOUT pulling (insert
    // slots `None`, move repositions, remove drops — the capture rides the
    // instance's own fragment, M13-stable moves reposition it).
    let reconcile = text
        .split("fn reconcile_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the composed reconcile is emitted")
        .to_string();
    assert!(
        reconcile.contains("ref_mark_f")
            && reconcile.contains(".insert(index, ::core::option::Option::None)"),
        "the composed insert arm slots `None` into the ref store (the flip pulls later): {reconcile}"
    );
    assert!(
        reconcile.contains(".remove(index)"),
        "the composed remove arm drops the ref entry with the item: {reconcile}"
    );
    // The flip helpers exist (build / dispose / replay — the M52 trio,
    // emitted by the shared `emit_item_method` for both reconciles).
    assert!(
        text.contains("fn branch_use_build_f")
            && text.contains("fn branch_use_dispose_f")
            && text.contains("fn branch_use_replay_f"),
        "the flip helpers exist (the M52 per-use trio, shared across both reconciles): {text}"
    );
    // The capture records on the mounted fill (ADR-0062, unchanged) and the
    // pull resolves it through the child's fill container — both the flip's
    // build moment and the replay's re-pull land the node in the per-item
    // ref slot (the composed apply's flip arm + the shared replay re-pull).
    assert!(
        text.contains("f.capture_ref(0usize, n)"),
        "the fill callback records the capture (ADR-0062, unchanged): {text}"
    );
    assert!(
        text.contains(".and_then(|f| f.captured_ref(0usize))"),
        "the pull resolves the recorded capture through the child's fill container: {text}"
    );
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the per-item apply fn is emitted")
        .to_string();
    assert!(
        apply.contains("ref_mark_f") && apply.contains("[ix] = ::core::option::Option::Some(n)"),
        "the composed apply writes the pulled node into the per-item ref slot (the flip + the \
         replay re-pull ride the shared `apply_item_f`): {apply}"
    );
}

#[test]
fn item_branch_use_with_else_leg_mounts_both_ways() {
    // The else-leg half of the lift (the M11 tracked-leg discipline): both
    // legs may carry their own component uses — the transition disposes
    // the outgoing leg's instances (the M10 both-legs dispose-list
    // discipline, per item) and the mounting leg builds fresh. The
    // per-item leg tracker keeps the two legs apart.
    let src = r#"import { For, Show } from "solid-js";
export function App() {
  const [items, setItems] = createSignal(["alpha", "b"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1} fallback={<Badge label={n} />}>
            <Panel label={n} />
          </Show>
        )}
      </For>
    </ul>
  );
}

export function Panel({ label }) {
  return <b class="tag">{label}</b>;
}

export function Badge({ label }) {
  return <i class="mini">{label}</i>;
}
"#;
    let module = lig_parse_solid::lower_module(src, "item-branch-use-else.tsx").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect("codegen: a use on each leg of an item branch compiles")
        .text;
    assert!(
        text.contains("pub panel: ::alloc::vec::Vec<::core::option::Option<Panel>>"),
        "the then leg's use owns its per-item store: {text}"
    );
    assert!(
        text.contains("pub badge: ::alloc::vec::Vec<::core::option::Option<Badge>>"),
        "the else leg's use owns its per-item store: {text}"
    );
    assert!(
        text.contains("legs_f1_d0: ::alloc::vec::Vec<u8>"),
        "the else leg keeps its per-item tracker (the M11 discipline): {text}"
    );
    assert!(
        text.contains("Panel::build(h, PanelProps::default())")
            && text.contains("Badge::build(h, BadgeProps::default())"),
        "each leg builds its own use at the flip: {text}"
    );
    let apply = text
        .split("fn apply_item_f")
        .nth(1)
        .and_then(|rest| rest.split("fn ").next())
        .expect("the per-item apply fn is emitted")
        .to_string();
    assert!(
        apply.contains("branch_use_build_f") && apply.contains("branch_use_dispose_f"),
        "the flip drives both legs' helpers (the transition disposes both, the mounting          leg builds): {apply}"
    );
}

#[test]
fn item_branch_use_compiles_on_the_vue_leg() {
    // The Vue leg of the lift (ADR-014 parity): `v-for` + `v-if` on a
    // component element lowers to the same branch-in-item shape and
    // compiles byte-consistently — the store, the flip build, and the
    // mirrors match the Solid leg.
    let src = r#"<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const items = ref(["alpha", "beta"]);
</script>

<template>
  <ul>
    <Panel v-for="n in items" :key="n" v-if="n.length > 1" :label="n" />
  </ul>
</template>
<script setup lang="ts">
defineOptions({ name: "Panel" });
const { label } = defineProps<{ label: string }>();
</script>
<template><b class="tag">{{ label }}</b></template>
"#;
    let module = lig_parse_vue::lower_module(src, "item-branch-use.vue").expect("lower");
    let text = lig_codegen::generate_module(&module)
        .expect("codegen: the Vue leg of the branch-in-item component lift compiles")
        .text;
    assert!(
        text.contains("pub panel: ::alloc::vec::Vec<::core::option::Option<Panel>>"),
        "the Vue leg's leg use owns the per-item × per-mount store: {text}"
    );
    assert!(
        text.contains("Panel::build(h, PanelProps::default())"),
        "the Vue leg's flip builds per item × per mount: {text}"
    );
}

#[test]
fn module_template_ordinals_are_module_global() {
    // The M50 drift review's open finding (docs/m50/REPORT.md, "Remaining
    // gaps / risks"): "`lig build` on the committed `branch-leg-fill-ref`
    // fixture fails the chained map's own anchor check — the module link
    // table keys per-component template ids (`DYNAMIC_BASE + tid`) and two
    // components' `TPL_T1` statics collide on one ordinal, so the second
    // component's template link anchors against the first's offset." The
    // fix: `generate_module` remaps every component's template ids onto the
    // module-global space (component order, running index), so every
    // recorded template ordinal is unique and anchors its own marker.
    let src = include_str!("../../../fixtures/conformance/branch-leg-fill-ref/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "branch-leg-fill-ref.tsx").expect("lower");
    let generated = lig_codegen::generate_module(&module).expect("module codegen");
    let mut ordinals: Vec<u32> = generated.links.links.iter().map(|l| l.ir_ordinal).collect();
    let recorded = ordinals.len();
    ordinals.sort_unstable();
    ordinals.dedup();
    assert_eq!(
        ordinals.len(),
        recorded,
        "every module ordinal is unique: {ordinals:?}"
    );
    for (tid, name) in &generated.links.templates {
        let ordinal = lig_codegen::DYNAMIC_BASE + tid;
        let link = generated
            .links
            .links
            .iter()
            .find(|l| l.ir_ordinal == ordinal)
            .unwrap_or_else(|| panic!("template {name}: ordinal {ordinal} recorded"));
        let at = &generated.text[link.generated_offset as usize..];
        assert!(
            at.starts_with(&format!("static {name}:")),
            "ordinal {ordinal} anchors its own marker ({name}): {:.40}",
            &generated.text[link.generated_offset as usize..]
        );
    }
}
