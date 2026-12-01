//! The KR-1 demo (§17.1): Solid TSX → generated Rust renders on the mock
//! host and updates through the const schedule. Every assertion here is a
//! compile-clean fixture run end-to-end.

use compile_clean::{
    branch_fill_attr, branch_fill_child, branch_fill_class, branch_fill_event, branch_fill_html,
    branch_fill_reactive, branch_fill_ref, branch_fill_style, branch_fill_whole_style,
    branch_leg_fill_ref, component_use, counter, dynamic_style, effect_multi, event_object,
    for_composed_content, for_event, for_event_composed, for_event_cube, for_event_dec,
    for_event_dodec, for_event_hepta, for_event_hexa, for_event_item_branch, for_event_nested,
    for_event_nono, for_event_octo, for_event_penta, for_event_quad, for_event_tredec,
    for_event_undec, for_keyed, for_list, item_branch_component, item_branch_fill_ref,
    item_branch_fill_ref_composed, item_branch_slot, item_fill_ref, list_component, list_slot,
    nested_item_fill_ref, per_mount_fill_ref, per_mount_nested_fill_ref, show_else,
    slots_branch_component, slots_branch_outlet, slots_component, slots_dynamic, slots_named,
    slots_nested, slots_structural, template_ref, v_model,
};
use lig_runtime::{EvData, SlotOrigin, key_hash};
use mock_host::{Commit, MockHost};

/// The M8 structural-slot-content contract, end to end: a fill carries an If
/// branch (its bind initializes at build AND re-initializes on every late
/// mount through the mount-time marking) and a keyed For (the reconcile
/// addresses the content's own list table through the composed walk); the
/// unfilled outlet mounts the child's structural fallback, whose branch
/// initializes through the parent-driven init-flush.
#[test]
fn slots_structural_branches_and_lists_address_their_content() {
    let mut h = MockHost::new();
    let mut app = slots_structural::App::build(&mut h, slots_structural::AppProps::default());
    // The fill's branch mounted at build (on = true), its bind initialized —
    // the branch lives on the CONTENT's branch table.
    let fill = app
        .panel
        .frag
        .slot_fill(1)
        .expect("fill mounted by the parent's build");
    assert!(fill.branch_is(0), "content branch mounted at build");
    assert_eq!(
        h.text_of(fill.branch(0).expect("mounted").hole(0)),
        Some("live"),
        "branch bind initialized at build"
    );
    // The keyed list lives on the content's own list table.
    assert_eq!(fill.list_len(1), 2, "alpha/beta mounted on the content");
    // Late mount: unmount (on = false), rewrite the label while absent, and
    // flip back — the fresh branch's bind re-initializes through the
    // mount-time marking (the flush re-enters via the union).
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(
        !app.panel.frag.slot_fill(1).expect("fill").branch_is(0),
        "branch unmounted"
    );
    app.set_label("next".into());
    lig_runtime::flush(&mut app, &mut h);
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let fill = app.panel.frag.slot_fill(1).expect("fill");
    assert!(fill.branch_is(0), "branch remounted");
    assert_eq!(
        h.text_of(fill.branch(0).expect("mounted").hole(0)),
        Some("next"),
        "remounted branch re-initializes through the mount marking"
    );
    // Keyed reconcile inside the content: rotate one in, one out.
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let fill = app.panel.frag.slot_fill(1).expect("fill");
    assert_eq!(fill.list_len(1), 2, "keyed diff ran on the content's table");
    let expected = ["beta", "gamma"]
        .iter()
        .map(|s| key_hash(s))
        .collect::<Vec<_>>();
    for (i, k) in expected.iter().enumerate() {
        assert_eq!(
            fill.list_key(1, i),
            Some(*k),
            "content list key order tracks the diff at {i}"
        );
    }
    // The child's structural fallback: its branch mounted and its bind
    // initialized by the parent-driven init-flush (title == "Status" → on).
    let fb = app
        .panel
        .frag
        .slot_fallback(2)
        .expect("fallback mounted by the parent's build");
    assert!(fb.branch_is(0), "fallback branch mounted by the init-flush");
    assert_eq!(
        h.text_of(fb.branch(0).expect("mounted").hole(0)),
        Some("Status"),
        "fallback branch bind initialized by the init-flush"
    );
}

/// The M7 dynamic-slot-content contract, end to end: a fill carries a live
/// text bind + a delegated event (the handler record lands on the parent's
/// fragment across slabs), and the fallback mounts with its bind
/// initialized by the parent-driven init-flush. One addressing discipline:
/// every slot-content write goes through the mounted content.
#[test]
fn slots_dynamic_binds_and_events_address_their_content() {
    let mut h = MockHost::new();
    let mut app = slots_dynamic::App::build(&mut h, slots_dynamic::AppProps::default());
    // Origins per outlet: use 1 fills the header; the foot outlet shows the
    // child's own fallback.
    assert_eq!(
        app.panel.frag.slot_origin(1),
        Some(SlotOrigin::Fill),
        "header outlet carries the use-site fill"
    );
    assert_eq!(
        app.panel.frag.slot_origin(2),
        Some(SlotOrigin::Fallback),
        "foot outlet carries the outlet fallback"
    );
    // The fallback bind ran at mount time (the parent's init-flush), not at
    // the child's build — its text shows the prop through the content.
    let fb = app
        .panel
        .frag
        .slot_fallback(2)
        .expect("fallback mounted by the parent's build");
    assert_eq!(
        h.text_of(fb.hole(0)),
        Some("Status"),
        "fallback bind initialized by the init-flush"
    );
    // The fill's text bind ran at the parent's build: content live, "live".
    let fill = app
        .panel
        .frag
        .slot_fill(1)
        .expect("fill mounted by the parent's build");
    assert_eq!(
        h.text_of(fill.hole(1)),
        Some("live"),
        "fill text bind initialized at build"
    );
    // Dispatch the fill's click: the record lives on the parent's fragment
    // (attach_foreign across slabs); the flush rewrites the content text.
    let fill_text = fill.hole(1);
    app.fire_1(&mut h, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.label, "next", "handler wrote the setter");
    assert_eq!(
        h.text_of(fill_text),
        Some("next"),
        "slot-scoped bind rewrote the content after the event"
    );
}

#[test]
fn counter_renders_and_updates_through_the_schedule() {
    let mut h = MockHost::new();
    let mut c = counter::Counter::build(&mut h, counter::CounterProps::default());
    // initial render: count 0
    let span = *c.frag.roots().first().expect("root");
    let _ = span;
    assert_eq!(c.count, 0, "initial signal value");
    // click the Add button twice: count 0 → 2
    c.fire_1(&mut h, &EvData::new())
        .expect("the dispatch converges");
    c.fire_1(&mut h, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(c.count, 2, "setter path incremented twice");
    assert_eq!(c.doubled, 4, "memo tracks the signal");
}

#[test]
fn for_list_mounts_and_reconciles_items() {
    let mut h = MockHost::new();
    let mut app = for_list::Names::build(&mut h, for_list::NamesProps::default());
    assert_eq!(app.frag.list_len(0), 3, "alpha/beta/gamma mounted");
    app.set_names(vec![
        "alpha".into(),
        "delta".into(),
        "gamma".into(),
        "epsilon".into(),
    ]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 4, "unkeyed index diff after set");
    app.set_names(vec!["alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 1, "tails removed");
}

/// The §7.5 keyed contract, end to end: a reorder moves the existing item
/// fragments (LIS-stable shape — one host `Move`, no `Create`/`Destroy`
/// churn), keys track the new sequence, and the text binds replay.
#[test]
fn for_keyed_reorders_without_recreating_items() {
    let mut h = MockHost::new();
    let mut app = for_keyed::Tags::build(&mut h, for_keyed::TagsProps::default());
    assert_eq!(app.frag.list_len(0), 3, "alpha/beta/gamma mounted");
    let creates_before = h.count_kind("Create");
    // Rotate the tail to the front: [gamma, alpha, beta].
    app.set_tags(vec!["gamma".into(), "alpha".into(), "beta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "keyed reorder creates nothing"
    );
    assert_eq!(h.count_kind("Destroy"), 0, "keyed reorder destroys nothing");
    assert_eq!(h.count_kind("Move"), 1, "rotation is one LIS-stable move");
    let expected = ["gamma", "alpha", "beta"]
        .iter()
        .map(|s| key_hash(s))
        .collect::<Vec<_>>();
    for (i, k) in expected.iter().enumerate() {
        assert_eq!(
            app.frag.list_key(0, i),
            Some(*k),
            "key order tracks position {i}"
        );
    }
    // Removal + insertion still route through the keyed diff.
    app.set_tags(vec!["alpha".into(), "delta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 2, "one kept, one inserted");
    let expected = ["alpha", "delta"]
        .iter()
        .map(|s| key_hash(s))
        .collect::<Vec<_>>();
    for (i, k) in expected.iter().enumerate() {
        assert_eq!(
            app.frag.list_key(0, i),
            Some(*k),
            "key order after diff at {i}"
        );
    }
}

#[test]
fn event_object_flows_through_the_payload_slot() {
    let mut h = MockHost::new();
    let mut s = event_object::Search::build(&mut h, event_object::SearchProps::default());
    assert_eq!(s.query, "", "initial query");
    let ev = EvData::new().current_target_value("ligature");
    s.fire_1(&mut h, &ev).expect("the dispatch converges");
    assert_eq!(s.query, "ligature", "handler read e.currentTarget.value");
}

#[test]
fn component_use_builds_child_and_passes_props() {
    let mut h = MockHost::new();
    let app = component_use::App::build(&mut h, component_use::AppProps::default());
    assert_eq!(app.panel.title, "Status", "build-time prop pass");
    assert!(
        app.panel.frag.slot_is(1),
        "children slot filled (dynamic 1)"
    );
}

/// The §7.4 slot contract, end to end (M6): the parent's build mounts each
/// use site's fill into the child's outlet holes by name — and a use site
/// that does not fill a slot mounts the outlet's own fallback content.
/// Items are filled, not recreated: both Panel instances render in place.
#[test]
fn slots_named_mount_fills_and_fallbacks_per_use_site() {
    let mut h = MockHost::new();
    let app = slots_named::App::build(&mut h, slots_named::AppProps::default());
    // Use 1 fills the header (dynamic 1) and the default outlet (dynamic 2).
    assert!(
        app.panel.frag.slot_is(1),
        "use 1: header slot filled from the element-valued prop"
    );
    assert!(app.panel.frag.slot_is(2), "use 1: default slot filled");
    // Use 2 fills only the default outlet; the header outlet shows the
    // child's own fallback fragment (mounted from the child's statics).
    assert!(
        app.panel_2.frag.slot_is(1),
        "use 2: header slot shows the outlet's fallback content"
    );
    assert!(app.panel_2.frag.slot_is(2), "use 2: default slot filled");
    assert_eq!(app.panel.title, "Status", "props ride the use site");
    assert_eq!(app.panel_2.title, "Bare");
}

/// The §7.6 v-model sugar, end to end: the input event writes the
/// synthesized setter through the payload, and the value attr replays.
#[test]
fn v_model_writes_through_the_event_payload() {
    let mut h = MockHost::new();
    let mut s = v_model::Signup::build(&mut h, v_model::SignupProps::default());
    assert_eq!(s.email, "", "initial email");
    let ev = EvData::new().current_target_value("me@ligature.dev");
    s.fire_1(&mut h, &ev).expect("the dispatch converges");
    assert_eq!(s.email, "me@ligature.dev", "v-model wrote the setter");
}

/// The §7.1 multi-statement effect contract (M6): each statement of a block
/// body lowers to its own effect reaction, and a single setTick flush runs
/// both in schedule order.
#[test]
fn effect_multi_runs_every_statement_as_its_own_reaction() {
    let mut h = MockHost::new();
    let mut s = effect_multi::Sync::build(&mut h, effect_multi::SyncProps::default());
    // The build-time init flush runs every effect once: log = "0", count = 0.
    assert_eq!(s.log, "0", "init flush ran both statements");
    assert_eq!(s.count, 0);
    s.set_tick(7);
    lig_runtime::flush(&mut s, &mut h);
    assert_eq!(s.log, "7", "statement 1: log tracks the tick");
    assert_eq!(s.count, 14, "statement 2: count ran in the same flush");
    s.set_tick(9);
    lig_runtime::flush(&mut s, &mut h);
    assert_eq!(s.log, "9");
    assert_eq!(s.count, 18, "both reactions re-run per flush");
}

#[test]
fn dynamic_style_prev_diffs_property_updates() {
    let mut h = MockHost::new();
    let mut s = dynamic_style::Swatch::build(&mut h, dynamic_style::SwatchProps::default());
    assert_eq!(s.color, "crimson", "initial color");
    assert_eq!(h.count_kind("SetStyleDyn"), 1, "initial flush commits once");
    // Same value twice: the generated prev diff (p_0) must suppress the
    // second commit entirely — no SetStyleDyn reaches the host.
    s.set_color("crimson".into());
    lig_runtime::flush(&mut s, &mut h);
    assert_eq!(
        h.count_kind("SetStyleDyn"),
        1,
        "unchanged value suppressed by the prev diff"
    );
    // A changed value commits exactly once more.
    s.set_color("navy".into());
    lig_runtime::flush(&mut s, &mut h);
    assert_eq!(
        h.count_kind("SetStyleDyn"),
        2,
        "changed value commits exactly once"
    );
}

/// The M9 grandchild prop-pass contract, end to end: a component use inside
/// slot content builds as the content author's struct field, its DOM root
/// inserts into the mounted content's component hole at mount time, and the
/// prop-pass run arm (the content author's bind reaction) writes the
/// grandchild's setters and flushes the instance — a signal update flows
/// through the mounted content into the grandchild's own template.
#[test]
fn content_component_inserts_and_passes_props_through_the_mount() {
    let mut h = MockHost::new();
    let mut app = slots_component::App::build(&mut h, slots_component::AppProps::default());
    // The grandchild inserted into the header fill's component hole at
    // mount time; its prop initialized by the initial flush (which runs
    // after slot assembly).
    assert!(
        app.panel.frag.slot_fill(1).is_some(),
        "header fill mounted by the parent's build"
    );
    assert_eq!(
        h.text_of(app.badge.frag.hole(0)),
        Some("two"),
        "grandchild prop initialized through the initial flush"
    );
    // The signal update flows: App flush → prop-pass arm → grandchild flush
    // → the grandchild's own text bind.
    app.set_n("three".into());
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.badge.count, "three", "prop-pass wrote the instance");
    assert_eq!(
        h.text_of(app.badge.frag.hole(0)),
        Some("three"),
        "the grandchild's bind re-rendered the new prop"
    );
    // The default fill mounted on the child's default outlet.
    assert_eq!(
        app.panel.frag.slot_origin(2),
        Some(SlotOrigin::Fill),
        "default outlet carries the element-children fill"
    );
}

/// The M9 nested-outlet contract, end to end: a nested outlet on slot
/// content mounts its use-site fill (composed `slot_fill_mut` →
/// `slot_fill_mut` walk) or — when the use site does not fill it — its own
/// fallback (composed `slot_fill_mut` → `slot_fallback_mut`); binds on both
/// initialize at build through the initial flush and track updates through
/// the composed walks.
#[test]
fn nested_outlets_mount_fills_and_fallbacks_through_the_composed_walk() {
    let mut h = MockHost::new();
    let mut app = slots_nested::App::build(&mut h, slots_nested::AppProps::default());
    // Use 1 fills the nested outlet: the fill mounts ON the header fill's
    // own slot table, and its bind initialized ("in").
    let fill = app
        .panel
        .frag
        .slot_fill(1)
        .expect("header fill mounted (use 1)");
    assert!(
        fill.slot_is(0),
        "the nested outlet carries the use-site fill"
    );
    let inner = fill.slot_fill(0).expect("nested fill mounted");
    assert_eq!(
        h.text_of(inner.hole(0)),
        Some("in"),
        "nested fill bind initialized through the initial flush"
    );
    // Use 2 does not fill `inner`: the outlet's own fallback mounts.
    let fill2 = app
        .panel_2
        .frag
        .slot_fill(1)
        .expect("header fill mounted (use 2)");
    assert!(
        fill2.slot_is(0),
        "the nested outlet carries its own fallback"
    );
    let fb2 = fill2.slot_fallback(0).expect("nested fallback mounted");
    assert_eq!(
        h.text_of(fb2.hole(0)),
        Some("in"),
        "nested fallback bind initialized through the initial flush"
    );
    // Updates flow through the composed walks: fill bind (content → nested
    // fill) and fallback bind (content → nested fallback).
    app.set_tag("next".into());
    lig_runtime::flush(&mut app, &mut h);
    let fill = app.panel.frag.slot_fill(1).expect("fill");
    assert_eq!(
        h.text_of(fill.slot_fill(0).expect("nested fill").hole(0)),
        Some("next"),
        "the nested fill bind walked the composed chain"
    );
    let fill2 = app.panel_2.frag.slot_fill(1).expect("fill2");
    assert_eq!(
        h.text_of(fill2.slot_fallback(0).expect("nested fallback").hole(0)),
        Some("next"),
        "the nested fallback bind walked the composed chain"
    );
    // The origin gates hold: use 1's outlet is FILLED, so the fallback
    // accessor sees nothing — a fallback write can never cross into a fill.
    assert!(
        app.panel
            .frag
            .slot_fill(1)
            .unwrap()
            .slot_fallback(0)
            .is_none()
    );
}

/// The M10 per-mount instance identity, end to end: a component use inside a
/// branch body of slot content builds as an Option field; the mounting arm
/// rebuilds the instance, inserts its root into the branch's component hole,
/// and the mount marking initializes the fresh instance's prop-pass — a
/// signal written while the branch was absent lands on the NEXT mount. The
/// unmount arm disposes the instance (teardown + None), so a remount cycle
/// never reuses a stale instance or leaks its slab.
#[test]
fn branch_components_rebuild_and_dispose_per_mount() {
    let mut h = MockHost::new();
    let mut app =
        slots_branch_component::App::build(&mut h, slots_branch_component::AppProps::default());
    // The badge built inside the initial flush's mount arm, its root
    // inserted into the branch's component hole, its prop initialized
    // through the mount marking (initial flush, second pass).
    let badge = app.badge.as_ref().expect("instance built at mount");
    assert_eq!(badge.count, "two", "prop initialized on the fresh instance");
    assert_eq!(
        h.text_of(badge.frag.hole(0)),
        Some("two"),
        "the grandchild's bind re-rendered the prop"
    );
    // The toggle unmounts the branch AND disposes the instance.
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(
        app.badge.is_none(),
        "the unmount arm disposed the per-mount instance"
    );
    // A signal write while the branch is absent must not touch anything:
    // the prop-pass arm guards on the Option field.
    app.set_n("three".into());
    lig_runtime::flush(&mut app, &mut h);
    assert!(app.badge.is_none(), "no instance to write while absent");
    // The remount builds a FRESH instance and the mount marking re-runs the
    // prop-pass — the write made while absent lands on it.
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let badge = app.badge.as_ref().expect("fresh instance at remount");
    assert_eq!(
        badge.count, "three",
        "the late write landed on the fresh instance"
    );
    assert_eq!(
        h.text_of(badge.frag.hole(0)),
        Some("three"),
        "the fresh instance's bind re-rendered"
    );
}

/// The M13 per-item instance identity, end to end: a component use inside a
/// keyed For body builds one instance per live item — the keyed plan's
/// inserts build + attach into the item's component hole, removes take +
/// dispose the instance's slab, keyed moves reposition the SAME instance
/// (no rebuild — identity survives reorders), and the per-item replay drives
/// each instance's props.
#[test]
fn list_components_carry_per_item_identity() {
    let mut h = MockHost::new();
    let mut app = list_component::App::build(&mut h, list_component::AppProps::default());
    // Two items mounted on the initial flush → two instances, each attached
    // in its item's component hole with its prop bound by the replay.
    assert_eq!(app.badge.len(), 2, "one instance per live item");
    let alpha = app.badge[0].as_ref().expect("row 0 instance");
    let beta = app.badge[1].as_ref().expect("row 1 instance");
    assert_eq!(alpha.count, "alpha", "props initialized through the replay");
    assert_eq!(beta.count, "beta");
    let alpha_node = alpha.frag.hole(0);
    let beta_node = beta.frag.hole(0);
    assert_eq!(h.text_of(alpha_node), Some("alpha"), "the child renders");
    assert_eq!(h.text_of(beta_node), Some("beta"));

    // A keyed rotate ([beta, alpha]) MOVES the instances without rebuilding
    // them: the same node handles reappear at the new positions (a rebuild
    // would carry fresh instance-seq NodeIds).
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.badge.len(), 2, "a keyed move rebuilds nothing");
    assert_eq!(
        app.badge[0].as_ref().expect("moved beta").frag.hole(0),
        beta_node,
        "the moved item kept its instance"
    );
    assert_eq!(
        app.badge[1].as_ref().expect("stable alpha").frag.hole(0),
        alpha_node,
        "the LIS-stable item kept its instance"
    );
    assert_eq!(
        h.text_of(beta_node),
        Some("beta"),
        "the moved instance still renders at its new position"
    );

    // A removal takes + disposes the instance (the store shrinks with the
    // list, and the removed instance's node is gone from the host).
    app.set_rows(vec!["beta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.badge.len(), 1, "the removed item's instance is gone");
    assert_eq!(
        app.badge[0].as_ref().expect("beta survives").frag.hole(0),
        beta_node,
        "the surviving item kept its instance"
    );

    // A fresh key builds a FRESH instance (new slab, new node handle) with
    // its prop bound by the replay.
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let gamma = app.badge[1].as_ref().expect("fresh gamma instance");
    assert_eq!(gamma.count, "gamma", "the fresh instance's prop is bound");
    assert_ne!(
        gamma.frag.hole(0),
        alpha_node,
        "a new key builds a new instance, not the disposed one"
    );
    assert_eq!(h.text_of(gamma.frag.hole(0)), Some("gamma"));
}

/// The M14 per-item slot assembly, end to end: a slot outlet DIRECTLY on a
/// keyed For body mounts its own fallback into EVERY live item's outlet
/// hole (the per-item replay mounts idempotently and drives the fallback's
/// item-bound bind) — keyed rotations move the SAME mounted content without
/// rebuilding it (the item's `Fragment` carries its slot table), removals
/// dispose the content with the item (teardown recurses into slots), and
/// fresh keys build fresh content.
#[test]
fn list_slots_mount_their_fallback_per_item() {
    let mut h = MockHost::new();
    let mut app = list_slot::App::build(&mut h, list_slot::AppProps::default());
    // Two items → two mounted fallbacks, each bound to its item by the replay.
    assert_eq!(app.frag.list_len(0), 2, "alpha/beta mounted");
    let alpha_fb = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.slot_fallback(0))
        .expect("row 0 fallback mounted");
    let beta_fb = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.slot_fallback(0))
        .expect("row 1 fallback mounted");
    let alpha_node = alpha_fb.hole(0);
    let beta_node = beta_fb.hole(0);
    assert_eq!(
        h.text_of(alpha_node),
        Some("alpha"),
        "the fallback bind initialized through the replay"
    );
    assert_eq!(h.text_of(beta_node), Some("beta"));

    // A keyed rotate MOVES the mounted content without rebuilding it: the
    // same node handles reappear at the new positions (a rebuild would
    // carry fresh instance-seq NodeIds).
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 2, "a keyed move rebuilds nothing");
    let moved_beta = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.slot_fallback(0))
        .expect("beta at 0");
    let stable_alpha = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.slot_fallback(0))
        .expect("alpha at 1");
    assert_eq!(
        moved_beta.hole(0),
        beta_node,
        "the moved item kept its mounted content"
    );
    assert_eq!(
        stable_alpha.hole(0),
        alpha_node,
        "the LIS-stable item kept its content"
    );
    assert_eq!(
        h.text_of(beta_node),
        Some("beta"),
        "the moved content still renders at its new position"
    );

    // A removal disposes the item AND its mounted content: teardown
    // recurses into the item's slot table, so the removed content's nodes
    // leave the host.
    app.set_rows(vec!["beta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 1, "the removed item is gone");
    assert!(
        h.commits
            .iter()
            .any(|c| matches!(c, Commit::Destroy { node } if *node == alpha_node)),
        "the removed item's mounted content was torn down"
    );

    // A fresh key builds FRESH content (a new node handle) with its bind
    // driven by the replay.
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.slot_fallback(0))
        .expect("fresh gamma content");
    assert_ne!(
        fresh.hole(0),
        alpha_node,
        "a new key builds new content, not the disposed one"
    );
    assert_eq!(h.text_of(fresh.hole(0)), Some("gamma"));
}

/// The M10 branch-time slot assembly, end to end: an outlet inside a branch
/// body of slot content mounts its use-site fill (composed
/// `slot_fill_mut` → `branch_mut` → `slot_fill_mut`) or — when the use site
/// does not fill it — its own fallback (`… → slot_fallback_mut`) at
/// BRANCH-MOUNT time, and the mounted content's binds initialize through the
/// mount marking and track updates through the composed walks.
#[test]
fn branch_outlets_mount_fills_and_fallbacks_with_the_branch() {
    let mut h = MockHost::new();
    let mut app = slots_branch_outlet::App::build(&mut h, slots_branch_outlet::AppProps::default());
    // Use 1 fills the branch-internal outlet: the fill mounts ON the mounted
    // branch, its bind initialized through the mount marking.
    let fill1 = app
        .panel
        .frag
        .slot_fill(1)
        .expect("header fill mounted (use 1)");
    let branch1 = fill1.branch(0).expect("the content branch mounted");
    assert!(
        branch1.slot_is(0),
        "the branch-internal outlet carries the use-site fill"
    );
    let inner = branch1.slot_fill(0).expect("branch fill mounted");
    assert_eq!(
        h.text_of(inner.hole(0)),
        Some("in"),
        "the branch fill bind initialized at branch mount"
    );
    // Use 2 does not fill `inner`: the outlet's own fallback mounts with the
    // branch.
    let fill2 = app
        .panel_2
        .frag
        .slot_fill(1)
        .expect("header fill mounted (use 2)");
    let branch2 = fill2.branch(0).expect("the content branch mounted");
    let fb2 = branch2.slot_fallback(0).expect("branch fallback mounted");
    assert_eq!(
        h.text_of(fb2.hole(0)),
        Some("in"),
        "the branch fallback bind initialized at branch mount"
    );
    // Updates flow through the composed walks (content → branch → fill /
    // fallback).
    app.set_tag("next".into());
    lig_runtime::flush(&mut app, &mut h);
    let branch1 = app
        .panel
        .frag
        .slot_fill(1)
        .and_then(|f| f.branch(0))
        .expect("branch 1");
    assert_eq!(
        h.text_of(branch1.slot_fill(0).expect("branch fill").hole(0)),
        Some("next"),
        "the branch fill bind walked the composed chain"
    );
    let branch2 = app
        .panel_2
        .frag
        .slot_fill(1)
        .and_then(|f| f.branch(0))
        .expect("branch 2");
    assert_eq!(
        h.text_of(branch2.slot_fallback(0).expect("branch fb").hole(0)),
        Some("next"),
        "the branch fallback bind walked the composed chain"
    );
    // Unmounting the branch takes the mounted content with it.
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    let fill1 = app.panel.frag.slot_fill(1).expect("header fill stays");
    assert!(
        fill1.branch(0).is_none(),
        "the branch unmounted with its fills"
    );
}

/// The M12 template-ref contract, end to end: the Vue-leg spelling (the
/// fixture is the two-leg `template-ref` pair) rides the same Ref machinery
/// as the Solid leg — the placeholder declares no state, and the build body
/// captures the element's hole `NodeId` into the `ref_<name>` field.
#[test]
fn template_ref_captures_the_element_node() {
    let mut h = MockHost::new();
    let app = template_ref::Marked::build(&mut h, template_ref::MarkedProps::default());
    // The capture ran in the build body (Ctx::Direct): the field names the
    // mounted <input> node after build — not the `NodeId(u32::MAX)`
    // sentinel the struct initializes with.
    assert_ne!(
        app.ref_box,
        lig_runtime::NodeId(u32::MAX),
        "the build body captured the element hole"
    );
    assert!(
        h.text_of(app.ref_box).is_none(),
        "the input element carries no text — the capture addresses the element itself"
    );
}

/// The M11 else-leg contract, end to end: the else branch mounts when the
/// condition is false (the M2-era fail-open rendered nothing — the emitted
/// else template was dead), its bind initializes through the mount marking
/// and updates live, the per-mount Badge rebuilds on the else mount with its
/// prop initialized, and the whole leg disposes on the flip back.
#[test]
fn show_else_mounts_binds_and_disposes_per_mount() {
    let mut h = MockHost::new();
    let mut app = show_else::App::build(&mut h, show_else::AppProps::default());
    // on = true: the then legs are up, the else component is absent.
    assert!(
        app.badge.is_none(),
        "the else leg's component is unmounted while then is up"
    );
    let then = app.frag.branch(0).expect("then leg mounted at build");
    assert_eq!(h.text_of(then.hole(0)), Some("in"), "then bind initialized");
    assert!(
        app.frag.branch(1).is_some(),
        "the second Show's then leg mounted"
    );
    // Flip off: the else legs mount — nothing rendered here before M11.
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    let else_leg = app.frag.branch(0).expect("else leg mounted");
    assert_eq!(
        h.text_of(else_leg.hole(0)),
        Some("in"),
        "else bind initialized through the mount marking"
    );
    let badge = app.badge.as_ref().expect("else Badge rebuilt per mount");
    assert_eq!(
        h.text_of(badge.frag.hole(0)),
        Some("off"),
        "the fresh instance's prop initialized"
    );
    // The else bind is live: a late write lands while the else is mounted.
    app.set_tag("late".into());
    lig_runtime::flush(&mut app, &mut h);
    let else_leg = app.frag.branch(0).expect("else leg");
    assert_eq!(
        h.text_of(else_leg.hole(0)),
        Some("late"),
        "the else bind updates through its branch ctx"
    );
    // Flip on: the else leg (and its instance) disposes; the then leg
    // remounts fresh and re-initializes through the mount marking.
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    assert!(
        app.badge.is_none(),
        "the else instance disposed with its branch"
    );
    let then = app.frag.branch(0).expect("then leg remounted");
    assert_eq!(
        h.text_of(then.hole(0)),
        Some("late"),
        "the remounted then leg re-initializes through the mount marking"
    );
}

/// The M15 per-item event dispatch, end to end: an event handler DIRECTLY on
/// a keyed For body attaches per fresh item (one Attach commit per item, at
/// the event's hole), dispatches index-addressed through the per-item fire
/// fn (the live item's value substitutes into the handler body, and the
/// setter writes cascade through the standard flush), keyed rotations move
/// the SAME handlers with their items (no re-attach), removals dispose the
/// records with the item's slab, and a stale index dispatches as a no-op.
#[test]
fn list_events_dispatch_per_item() {
    let mut h = MockHost::new();
    let mut app = for_event::Picks::build(&mut h, for_event::PicksProps::default());
    // Two items mounted on the initial flush → two Attach commits, one per
    // item, each at that item's own button node (distinct slabs), all with
    // the same handler reaction id and delegation flag.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per live item");
    let nodes: Vec<_> = (0..2)
        .map(|i| {
            app.frag
                .list_item(0, i)
                .map(|f| f.hole(0))
                .expect("item fragment")
        })
        .collect();
    assert_ne!(nodes[0], nodes[1], "each item owns its own button node");
    assert_eq!(app.frag.list_len(0), 2, "alpha/beta mounted");

    // Dispatch: fire on the live index substitutes THAT item — item 0 is
    // alpha, item 1 is beta.
    app.fire_f1_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "item 0's handler picked alpha");
    app.fire_f1_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "item 1's handler picked beta");

    // A keyed rotate moves the SAME items without rebuilding: no new Attach
    // commits (the handler records move with their fragments), and the live
    // index now addresses the rotated item.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
        .count();
    let alpha_node = nodes[0];
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.frag
            .list_item(0, 1)
            .map(|f| f.hole(0))
            .expect("alpha moved to 1"),
        alpha_node,
        "the LIS-stable item kept its slab (and its handler record)"
    );
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
        .count();
    assert_eq!(before, after, "a keyed move re-attaches nothing");
    app.fire_f1_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "live index 0 is now beta");

    // A removal disposes the item's slab (its handler record with it); a
    // stale index dispatches as a no-op — the source no longer has the item.
    app.set_rows(vec!["beta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 1, "alpha removed");
    app.fire_f1_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "a stale index is a no-op, not a panic");

    // A fresh key mounts a fresh item and attaches ITS handler exactly once.
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = h
        .commits
        .iter()
        .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
        .count();
    assert_eq!(fresh, before + 1, "the fresh item attached once");
    app.fire_f1_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh item's handler dispatches");
}

/// The M17 composed-list event surface, end to end: the For body hangs
/// inside a Show branch, and its DIRECT handler still attaches per fresh
/// item — through the composed reconcile's receiver-parameterized insert
/// arms — and dispatches index-addressed through the same per-item fire fn
/// shape as the direct list (M15). The branch cycle mounts, disposes, and
/// remounts the records with the branch; keyed moves inside the branch carry
/// them; a stale index stays a no-op.
#[test]
fn composed_list_events_dispatch_per_item() {
    let mut h = MockHost::new();
    let mut app =
        for_event_composed::PickPanel::build(&mut h, for_event_composed::PickPanelProps::default());
    // The branch mounts on the initial flush with both items → one Attach
    // per live item, each at that item's own button node inside the branch's
    // list slot.
    let attaches = |h: &MockHost| {
        h.commits
            .iter()
            .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
            .count()
    };
    assert_eq!(
        attaches(&h),
        2,
        "one attach per live item on the branch mount"
    );
    let branch = app.frag.branch(0).expect("the then leg mounts");
    assert_eq!(
        branch.list_len(0),
        2,
        "alpha/beta mounted inside the branch"
    );
    let alpha_node = branch.list_item(0, 0).map(|f| f.hole(0)).expect("item 0");
    let beta_node = branch.list_item(0, 1).map(|f| f.hole(0)).expect("item 1");
    assert_ne!(alpha_node, beta_node, "each item owns its own button node");

    // Dispatch: index-addressed through the source, so the live item's value
    // substitutes exactly like the direct list (M15) does.
    app.fire_f2_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "item 0's handler picked alpha");
    app.fire_f2_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "item 1's handler picked beta");

    // A keyed rotation inside the branch moves the SAME handler records:
    // no re-attach, and the live index addresses the rotated item.
    let before = attaches(&h);
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let branch = app
        .frag
        .branch(0)
        .expect("the branch survives the rotation");
    assert_eq!(
        branch.list_item(0, 1).map(|f| f.hole(0)),
        Some(alpha_node),
        "the LIS-stable item kept its slab (and its handler record)"
    );
    assert_eq!(attaches(&h), before, "a keyed move re-attaches nothing");
    app.fire_f2_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "live index 0 is now beta");

    // The branch cycle: unmounting disposes the records with the branch,
    // remounting attaches fresh ones — per-mount semantics (M10) composed
    // with per-item dispatch (M15/M17).
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(app.frag.branch(0).is_none(), "the branch unmounted");
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        attaches(&h),
        before + 2,
        "the remount attached one record per fresh item"
    );
    let branch = app.frag.branch(0).expect("the then leg remounted");
    assert_ne!(
        branch.list_item(0, 0).map(|f| f.hole(0)),
        Some(alpha_node),
        "a remounted branch rebuilds fresh slabs"
    );
    app.fire_f2_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the remounted item 0 dispatches");

    // A stale index stays a no-op (source-addressed, never a panic).
    app.set_rows(vec!["beta".into()]);
    lig_runtime::flush(&mut app, &mut h);
    app.fire_f2_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "a stale index is a no-op, not a panic");
}

/// The M18 composed-content owner-direct lift, end to end: a fill carried
/// into a branch-mounted child (`Cell`) holds a keyed list whose body
/// carries BOTH the per-item handler and the per-item outlet. The fill
/// mounts into the fresh instance at branch mount (the M10 identity cycle,
/// completed by the M18 mounting-arm assembly), the handler attaches per
/// fresh item through the composed reconcile's insert arms (M17 machinery,
/// the content leg), the outlet's own fallback mounts per item through the
/// shared replay (M14 machinery, through any receiver), keyed moves carry
/// the handler records and the mounted content without rebuilds, removals
/// dispose with the item's slab, and the branch cycle rebuilds everything
/// per mount.
#[test]
fn composed_content_lists_carry_events_and_slots_per_item() {
    let mut h = MockHost::new();
    let mut app = for_composed_content::PickList::build(
        &mut h,
        for_composed_content::PickListProps::default(),
    );
    let attaches = |h: &MockHost| {
        h.commits
            .iter()
            .filter(|c| matches!(c, mock_host::Commit::Attach { .. }))
            .count()
    };
    // The branch mounted at build; the fill mounted INTO the fresh instance.
    let cell = app.cell.as_ref().expect("the branch mounted the instance");
    let fill = cell.frag.slot_fill(0).expect("the fill mounted at mount");
    assert_eq!(
        fill.list_len(0),
        2,
        "alpha/beta mounted in the content list"
    );

    // One attach per live item, and one mounted fallback per item bound to
    // its item by the replay.
    assert_eq!(attaches(&h), 2, "one attach per live item at mount");
    let alpha_fb = fill
        .list_item(0, 0)
        .and_then(|f| f.slot_fallback(1))
        .expect("row 0 fallback mounted");
    let beta_fb = fill
        .list_item(0, 1)
        .and_then(|f| f.slot_fallback(1))
        .expect("row 1 fallback mounted");
    let alpha_node = alpha_fb.hole(0);
    assert_eq!(h.text_of(alpha_node), Some("alpha"), "item bind by replay");
    assert_eq!(h.text_of(beta_fb.hole(0)), Some("beta"));

    // Dispatch: index-addressed through the source, exactly like the direct
    // and branch-owned composed lists (M15/M17).
    app.fire_f4_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "item 0's handler picked alpha");
    app.fire_f4_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "item 1's handler picked beta");

    // A keyed rotation moves the SAME slabs (handler records + mounted
    // fallbacks) without re-attaching or rebuilding.
    let before = attaches(&h);
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let cell = app.cell.as_ref().expect("the branch survives the rotation");
    let fill = cell.frag.slot_fill(0).expect("the fill survives");
    assert_eq!(
        fill.list_item(0, 1)
            .and_then(|f| f.slot_fallback(1))
            .map(|f| f.hole(0)),
        Some(alpha_node),
        "the LIS-stable item kept its slab and its mounted fallback"
    );
    assert_eq!(attaches(&h), before, "a keyed move re-attaches nothing");
    app.fire_f4_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "live index 0 is now beta");

    // The branch cycle: unmounting disposes the instance (the fill content,
    // the items, the records go with it), remounting rebuilds everything —
    // the fill mounts into the FRESH instance, the mount mark re-runs the
    // list's reconcile, and fresh records attach per fresh item.
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(app.cell.is_none(), "the unmount disposed the instance");
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let cell = app.cell.as_ref().expect("the remount rebuilt the instance");
    let fill = cell.frag.slot_fill(0).expect("the fill remounted");
    assert_eq!(fill.list_len(0), 2, "the remounted list refilled");
    assert_eq!(
        attaches(&h),
        before + 2,
        "the remount attached one record per fresh item"
    );
    assert_ne!(
        fill.list_item(0, 0)
            .and_then(|f| f.slot_fallback(1))
            .map(|f| f.hole(0)),
        Some(alpha_node),
        "a remounted branch rebuilds fresh slabs"
    );
    app.fire_f4_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "the remounted item dispatches");

    // A stale index stays a no-op (source-addressed, never a panic).
    app.set_rows(vec!["alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    app.fire_f4_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "alpha", "a stale index is a no-op, not a panic");
}

/// The checked event-dispatch contract, end to end: the glue shape every
/// generated `fire_N` now emits — mark the handler reaction, then the
/// checked flush — reports a non-converging schedule as the typed
/// `CycleError` (LIG-E401) instead of panicking inside the event. The
/// ping-pong unit mirrors `host_mount`'s failure-path walkthrough, driven
/// through the dispatch front.
#[test]
fn event_dispatch_reports_a_cycle_as_data() {
    use lig_runtime::{DirtySet, Fragment, Reactions, Schedule, TplNode};

    struct PingPong {
        frag: Fragment,
    }

    static BROKEN_TPL: &[TplNode] = &[TplNode::Element {
        tag: "div",
        attrs: &[],
        style: None,
        children: &[],
    }];

    static BROKEN_SCHEDULE: Schedule = Schedule {
        order: &[0, 1],
        writes: &[1 << 1, 1 << 0],
        writes_hi: &[],
    };

    impl PingPong {
        /// The generated `fire_N` glue shape: capture, mark, checked flush.
        fn fire_1(
            &mut self,
            h: &mut dyn lig_runtime::Host,
            _ev: &EvData,
        ) -> Result<(), lig_runtime::CycleError> {
            self.frag.mark_mask(1);
            lig_runtime::flush_checked(self, h)
        }
    }

    impl Reactions for PingPong {
        fn schedule(&self) -> &'static Schedule {
            &BROKEN_SCHEDULE
        }

        fn dirty(&mut self) -> &mut DirtySet {
            &mut self.frag.dirty
        }

        fn run(&mut self, _h: &mut dyn lig_runtime::Host, _r: u8) {}
    }

    let mut h = MockHost::new();
    let mut broken = PingPong {
        frag: Fragment::new(&mut h, BROKEN_TPL, &[], &[]),
    };
    let err = broken
        .fire_1(&mut h, &EvData::new())
        .expect_err("a ping-pong dispatch never converges");
    assert_eq!(
        err.passes,
        lig_runtime::MAX_PASSES,
        "the cap rides the error as data"
    );
}

/// The M25 per-mount fill-ref contract, end to end (the M18 gap list's
/// ref-composed guard): a ref inside the fill of a BRANCH-mounted use
/// captures at mount time — the build body has no instance to read (the
/// pre-M18 spelling would not compile on the `Option` field) — the fresh
/// capture takes the freshly mounted fill hole, and a remount cycle
/// re-captures into a fresh node, never the disposed one.
#[test]
fn per_mount_fill_refs_capture_per_mount() {
    let mut h = MockHost::new();
    let mut app = per_mount_fill_ref::App::build(&mut h, per_mount_fill_ref::AppProps::default());
    // The Panel instance built at mount; the fill content mounted into its
    // header outlet; the ref captured through the mounting arm's guarded
    // walk (the build body never read the Option field).
    let panel = app.panel.as_ref().expect("instance built at mount");
    let fill_root = panel
        .frag
        .slot_fill(1)
        .map(|c| c.roots()[0])
        .expect("the fill content mounted into the fresh instance");
    assert_ne!(
        app.ref_mark,
        lig_runtime::NodeId(u32::MAX),
        "the mount-time capture ran"
    );
    assert_eq!(
        app.ref_mark, fill_root,
        "the ref names the freshly mounted fill element"
    );
    // Flip off: the branch unmounts, the instance disposes with its fills —
    // the captured node is spent (the NodeId discipline keeps it inert).
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(app.panel.is_none(), "the unmount disposes the instance");
    // Remount: a FRESH instance and fill — the mount-time capture re-runs
    // and takes the fresh node, never the disposed one.
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let panel = app.panel.as_ref().expect("fresh instance at remount");
    let fresh_root = panel
        .frag
        .slot_fill(1)
        .map(|c| c.roots()[0])
        .expect("the fill remounted into the fresh instance");
    assert_ne!(fresh_root, fill_root, "the remount builds fresh nodes");
    assert_eq!(
        app.ref_mark, fresh_root,
        "the mount-time capture re-ran on the fresh fill"
    );
}

/// The M26 contract, end to end: a ref inside a NESTED outlet's fill of a
/// branch-mounted use captures per mount through the mount walk's recursive
/// capture walk — the nested fill itself mounts with the branch (pre-M26
/// nothing mounted it: the binds addressed content that was never
/// inserted), the PARENT's ref field names the freshly mounted nested fill
/// element, the nested bind goes live, and a remount cycle re-captures into
/// the fresh node, never the disposed one.
#[test]
fn per_mount_nested_fill_refs_walk_per_mount() {
    let mut h = MockHost::new();
    let mut app = per_mount_nested_fill_ref::App::build(
        &mut h,
        per_mount_nested_fill_ref::AppProps::default(),
    );
    // The branch mounted: the Panel instance exists, the header fill mounted
    // into it, and the NESTED fill mounted into the header content's own
    // outlet (pre-M26 nothing mounted it — the mount arms below the top
    // level did not exist).
    let (nested_root, nested_text) = app
        .panel
        .as_ref()
        .expect("instance built at mount")
        .frag
        .slot_fill(1)
        .and_then(|f| f.slot_fill(0))
        .map(|c| (c.roots()[0], c.hole(1)))
        .expect("the nested fill mounted into the fresh instance's header content");
    assert_ne!(
        app.ref_mark,
        lig_runtime::NodeId(u32::MAX),
        "the mount-time capture ran"
    );
    assert_eq!(
        app.ref_mark, nested_root,
        "the ref names the freshly mounted NESTED fill element"
    );
    // The nested bind is live against the mounted content (the pre-M26
    // fail-open left the run arm addressing unmounted content).
    assert_eq!(
        h.text_of(nested_text),
        Some("in"),
        "the nested fill's bind initialized"
    );
    app.set_tag("next".into());
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.text_of(nested_text),
        Some("next"),
        "the nested fill's bind updates through the composed chain"
    );
    // Flip off: the branch unmounts, the instance disposes with its nested
    // content — the captured node is spent (the NodeId discipline keeps it
    // inert).
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(app.panel.is_none(), "the unmount disposes the instance");
    // Remount: a FRESH instance, fill and NESTED fill — the recursive walk
    // re-mounts and re-captures per mount, never the disposed node.
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let fresh_root = app
        .panel
        .as_ref()
        .expect("fresh instance at remount")
        .frag
        .slot_fill(1)
        .and_then(|f| f.slot_fill(0))
        .map(|c| c.roots()[0])
        .expect("the nested fill remounted into the fresh instance");
    assert_ne!(
        fresh_root, nested_root,
        "the remount builds fresh nested nodes"
    );
    assert_eq!(
        app.ref_mark, fresh_root,
        "the recursive capture re-ran on the fresh nested fill"
    );
}

/// The M27 branch-in-item event contract, end to end: a `Show` inside a
/// keyed For body mounts PER ITEM (the item's own fragment carries the
/// branch slot — one item's then leg and one item's else leg mount side by
/// side), each leg's handler attaches at the mount through the item's slab,
/// dispatch rides the index-addressed leg fire fns with the live item
/// substituted, a removal disposes the records with the item's slab, and a
/// fresh item mounts a fresh leg with a fresh attach (the per-item ×
/// per-mount discipline the E118 lift admitted).
#[test]
fn item_branch_events_mount_and_dispatch_per_item() {
    let mut h = MockHost::new();
    let mut app = for_event_item_branch::generated::Rows::build(
        &mut h,
        for_event_item_branch::generated::RowsProps::default(),
    );
    // alpha (5 chars > 4) mounts the then leg; beta (4 chars) mounts the
    // else leg — the flip evaluated per item inside the replay.
    let then_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.branch(0))
        .map(|b| b.hole(0))
        .expect("item 0's then leg mounted");
    let else_node = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.branch(0))
        .map(|b| b.hole(0))
        .expect("item 1's else leg mounted");
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(
        attaches.len(),
        2,
        "one attach per item, at the branch mount: {h:?}"
    );
    // Dispatch: the leg fire fns address the LIVE item (alpha / short).
    // Canonical fragment order is the children DFS (LIFO), so the then leg
    // carries f3 and the else leg f2 — the mounts and the fire fns agree on
    // the same ids.
    app.fire_f3_d0(&mut h, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "alpha",
        "item 0's then-leg handler picked alpha"
    );
    app.fire_f2_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "short",
        "item 1's else-leg handler picked short"
    );
    // A stale index dispatches as a no-op (the source no longer has it).
    app.fire_f2_d0(&mut h, 5, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "short", "a stale index is a no-op, not a panic");
    // Removal disposes the item's slab (its leg, its handler record with
    // it); the tracker mirrors the keyed plan op.
    app.set_items(vec!["alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 1, "beta removed with its else leg");
    // A fresh item mounts a fresh leg with a fresh attach — never the
    // disposed node.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_items(vec!["alpha".into(), "longest".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh_then = app
        .frag
        .list_item(0, 1)
        .and_then(|f| f.branch(0))
        .map(|b| b.hole(0))
        .expect("the fresh item's then leg mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(after, before + 1, "the fresh leg attached exactly once");
    assert_ne!(
        fresh_then, then_node,
        "the fresh item's leg is a fresh mount, not the disposed slab"
    );
    app.fire_f3_d0(&mut h, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "longest",
        "the fresh leg's handler dispatches the live item"
    );
}

/// The M28 per-item × per-item contract, end to end: the inner list mounts
/// per OUTER item inside the replay (each item is its own fragment with its
/// own list table — the per-item-square state is the fragment-per-item
/// itself), the inner binds apply with the inner item substituted, dispatch
/// rides the index-PAIR-addressed fire fn (outer index, inner index), a
/// keyed inner diff repositions the same instances, and teardown disposes
/// the inner table with the outer item.
#[test]
fn nested_list_events_mount_and_dispatch_per_item_square() {
    let mut h = MockHost::new();
    let mut app = for_event_nested::generated::Groups::build(
        &mut h,
        for_event_nested::generated::GroupsProps::default(),
    );
    // One outer group; its item fragment carries the INNER list with both
    // items mounted and their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        2,
        "alpha/beta mounted on the item's own table"
    );
    let beta = outer
        .list_item(0, 1)
        .expect("the second inner item mounted");
    assert_eq!(
        h.text_of(beta.hole(1)),
        Some("beta"),
        "the inner bind applied"
    );
    // One attach per fresh inner item, at the inner insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh inner item: {h:?}");
    // Dispatch rides the index-PAIR-addressed fire fn: outer 0, inner 1.
    app.fire_f2_d0(&mut h, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "beta",
        "the inner handler dispatched the live pair"
    );
    // A stale outer or inner index is a no-op (the sources no longer have
    // the pair) — never a panic.
    app.fire_f2_d0(&mut h, 3, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f2_d0(&mut h, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale pairs are no-ops, not panics");
    // A fresh outer item mounts its own inner list with its own attach —
    // the replay fans out over every live item.
    app.set_groups(vec![
        vec!["alpha".into(), "beta".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second = app
        .frag
        .list_item(0, 1)
        .expect("the fresh outer item mounted");
    assert_eq!(
        second.list_len(0),
        1,
        "gamma mounted on the fresh item's table"
    );
    app.fire_f2_d0(&mut h, 1, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "gamma",
        "the fresh item's inner handler dispatches"
    );
    // The keyed inner diff repositions the SAME instances (LIS-stable — no
    // remount): reversing the first group's items moves beta 1 → 0, the same
    // fragment repositioned, never rebuilt.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec!["beta".into(), "alpha".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved item's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed inner move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner table with it (the item
    // teardown is recursive).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts its inner list and re-attaches exactly
    // once — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec!["again".into()]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .expect("the fresh outer item mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh item's inner list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner item attached exactly once"
    );
    app.fire_f2_d0(&mut h, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live pair"
    );
}

/// The M29 branch-fill coordination contract, end to end: a use-site fill
/// for an outlet inside the CHILD's own Show branch mounts at branch-mount
/// time through the registered `BranchFill` callback — the callback rides
/// the child's props (so it exists before the child's init flush), the
/// child's mounting arm invokes it INSTEAD of the fallback, a branch cycle
/// tears the fill down with the branch and re-invokes it on the fresh mount,
/// and the unfilled twin keeps the outlet's own fallback.
#[test]
fn branch_fill_child_mounts_the_fill_per_branch_mount() {
    let mut h = MockHost::new();
    let mut app = branch_fill_child::App::build(&mut h, branch_fill_child::AppProps::default());
    // Use 1 fills `header`; use 2 does not. The branch mounts at build
    // (on = true): the fill lives on the filled panel's BRANCH slot table
    // (the child mounted it through the callback during its own build), the
    // fallback on the twin's.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    assert!(
        filled.slot_fallback(0).is_none(),
        "the fallback yielded to the fill"
    );
    let bare = app.panel_2.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // The parent-authored statics rendered: one SetText per static text —
    // the fill's "filled" on the child's branch, the twin's "fallback".
    let texts = h.count_kind("SetText");
    let creates = h.count_kind("Create");
    // Branch cycle on the filled panel: the unmount disposes the branch and
    // the fill mounted into it (teardown walks the branch's slots); the
    // remount re-invokes the callback and the fill comes back on the fresh
    // branch.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed = h.count_kind("Destroy");
    assert!(
        destroyed > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    assert_eq!(
        h.count_kind("SetText"),
        texts + 1,
        "the fresh fill re-instantiated its static text"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The reactive branch-fill protocol (ADR-0045), end to end: a text bind
/// inside a branch-outlet fill COMPILES and runs — the parent evaluates the
/// bind in its prop-pass arm and delivers the value through the child's
/// per-outlet mirrors, the child's branch-mount arm mounts the fill AND
/// applies the delivered values, re-delivery re-applies through the outlet's
/// value tick without a branch flip, and a child-driven branch cycle
/// remounts the skeleton and re-applies the CURRENT mirrors synchronously.
/// (The M29/M30 reports' carried gap: "reactive content in branch-mount
/// fills … the coordination's own next protocol".)
#[test]
fn reactive_branch_fill_mounts_and_applies_delivered_values() {
    let mut h = MockHost::new();
    let mut app =
        branch_fill_reactive::App::build(&mut h, branch_fill_reactive::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the value
    // the parent's prop-pass arm delivered during the parent's init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the reactive fill mounted");
    assert_eq!(
        h.text_of(fill.hole(0)),
        Some("7"),
        "the delivered value applied into the fill's hole"
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm
    // delivers the new value, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_count(42);
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        h.text_of(fill.hole(0)),
        Some("42"),
        "the re-delivered value re-applied through the value tick"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a value re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "a value re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered value, synchronously.
    let creates = h.count_kind("Create");
    let texts = h.count_kind("SetText");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted.slot_fill(0).expect("the reactive fill remounted");
    assert_eq!(
        h.text_of(fill.hole(0)),
        Some("42"),
        "the fresh skeleton re-applied the current mirrors"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    assert_eq!(
        h.count_kind("SetText"),
        texts + 2,
        "one SetText per apply: the unmount disposal write and the remount's \
         tick re-application"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The attribute lift for branch-fill content (ADR-0046), end to end: an
/// attribute bind (`data-count={count()}`) inside a branch-outlet fill
/// compiles — the parent's prop-pass arm delivers the evaluated value as
/// `FillVal::Num`, the branch-mount arm mounts the fill AND writes the
/// attribute under its key, re-delivery re-applies through the value tick
/// with zero rebuilds, and the child-driven branch cycle re-applies the
/// CURRENT mirrors synchronously. (The M31 report's carried gap: attribute
/// binds "keep the denial … each is its own admission lift".)
#[test]
fn attribute_branch_fill_delivers_and_reapplies_the_delivered_value() {
    let mut h = MockHost::new();
    let mut app = branch_fill_attr::App::build(&mut h, branch_fill_attr::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the
    // attribute the parent's prop-pass arm delivered during the init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the attribute fill mounted");
    assert_eq!(
        h.attr_of(fill.hole(0), "data-count"),
        Some(Some("7")),
        "the delivered attribute value landed under its key"
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/M31).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm delivers
    // the new value, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_count(42);
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        h.attr_of(fill.hole(0), "data-count"),
        Some(Some("42")),
        "the re-delivered attribute value re-applied through the value tick"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "an attribute re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "an attribute re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered attribute, synchronously.
    let creates = h.count_kind("Create");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted
        .slot_fill(0)
        .expect("the attribute fill remounted");
    assert_eq!(
        h.attr_of(fill.hole(0), "data-count"),
        Some(Some("42")),
        "the fresh skeleton re-applied the current mirrors"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The class lift for branch-fill content (ADR-0047), end to end: a class
/// bind (`class={cls()}`) inside a branch-outlet fill compiles — the
/// parent's prop-pass arm delivers the evaluated name as `FillVal::Str`, the
/// branch-mount arm mounts the fill AND writes the class, re-delivery
/// re-applies through the value tick with zero rebuilds, and the
/// child-driven branch cycle re-applies the CURRENT mirrors synchronously.
/// (The M31 report's carried gap, second kind: class binds are "their own
/// admission lift".)
#[test]
fn class_branch_fill_delivers_and_reapplies_the_delivered_name() {
    let mut h = MockHost::new();
    let mut app = branch_fill_class::App::build(&mut h, branch_fill_class::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the class
    // the parent's prop-pass arm delivered during the init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the class fill mounted");
    assert_eq!(
        h.class_of(fill.hole(0)),
        Some(Some("hot")),
        "the delivered class name landed on the fill hole"
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/M31/M32).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm delivers
    // the new name, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_cls("cold".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        h.class_of(fill.hole(0)),
        Some(Some("cold")),
        "the re-delivered class name re-applied through the value tick"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a class re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "a class re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered class, synchronously.
    let creates = h.count_kind("Create");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted.slot_fill(0).expect("the class fill remounted");
    assert_eq!(
        h.class_of(fill.hole(0)),
        Some(Some("cold")),
        "the fresh skeleton re-applied the current mirrors"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The M34 style-lift contract, end to end (ADR-0048 — the M31 bullet's
/// last kind): a style-prop bind inside a branch-outlet fill compiles, the
/// parent's prop-pass arm delivers the evaluated value through the child's
/// per-outlet mirrors (`FillVal::Str`), the child's branch-mount arm mounts
/// the fill AND writes the style prop (`set_style_dyn` under the
/// walk-derived prop id), re-delivery re-applies through the value tick
/// without a branch flip, and a child-driven branch cycle remounts the
/// skeleton with the CURRENT mirrors synchronously. Pre-M34 the shape
/// denied with one precise codegen reason (fail-closed — the callback could
/// not apply style binds, ADR-0024 §4).
#[test]
fn style_branch_fill_delivers_and_reapplies_the_delivered_value() {
    let mut h = MockHost::new();
    let mut app = branch_fill_style::App::build(&mut h, branch_fill_style::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the style
    // value the parent's prop-pass arm delivered during the init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the style fill mounted");
    assert!(
        h.style_dyn_of(fill.hole(0))
            .is_some_and(|props| props.iter().any(|(_, v)| v == "crimson")),
        "the delivered style value landed on the fill hole: {:?}",
        h.style_dyn_of(fill.hole(0))
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/M31/M32).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm delivers
    // the new value, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_color("navy".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert!(
        h.style_dyn_of(fill.hole(0))
            .is_some_and(|props| props.iter().any(|(_, v)| v == "navy")),
        "the re-delivered style value re-applied through the value tick: {:?}",
        h.style_dyn_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a style re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "a style re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered value, synchronously.
    let creates = h.count_kind("Create");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted.slot_fill(0).expect("the style fill remounted");
    assert!(
        h.style_dyn_of(fill.hole(0))
            .is_some_and(|props| props.iter().any(|(_, v)| v == "navy")),
        "the fresh skeleton re-applied the current mirrors: {:?}",
        h.style_dyn_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The M35 whole-style protocol contract, end to end (ADR-0049 — the M31
/// bullet's LAST carried kind): a whole-object style bind (`style={expr}` —
/// one string-typed expression carrying the whole style) inside a
/// branch-outlet fill compiles, the parent's prop-pass arm delivers the
/// evaluated style text through the child's per-outlet mirrors
/// (`FillVal::Str` — the value IS the style text, §8.1), the child's
/// branch-mount arm mounts the fill AND applies it wholesale
/// (`set_style_str`, the whole-style run arm's spelling), re-delivery
/// re-applies through the value tick without a branch flip, and a
/// child-driven branch cycle remounts the skeleton with the CURRENT mirrors
/// synchronously. Pre-M35 the shape denied with one precise reason
/// (fail-closed — the family had no application spelling anywhere, the M2
/// rule).
#[test]
fn whole_style_branch_fill_delivers_and_reapplies_the_delivered_text() {
    let mut h = MockHost::new();
    let mut app =
        branch_fill_whole_style::App::build(&mut h, branch_fill_whole_style::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the whole
    // style the parent's prop-pass arm delivered during the init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the whole-style fill mounted");
    assert_eq!(
        h.style_str_of(fill.hole(0)),
        Some("color: crimson"),
        "the delivered whole style landed on the fill hole: {:?}",
        h.style_str_of(fill.hole(0))
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/M31-M34).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm delivers
    // the new style text, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_theme("color: navy".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        h.style_str_of(fill.hole(0)),
        Some("color: navy"),
        "the re-delivered whole style re-applied through the value tick: {:?}",
        h.style_str_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a whole-style re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "a whole-style re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered text, synchronously.
    let creates = h.count_kind("Create");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted
        .slot_fill(0)
        .expect("the whole-style fill remounted");
    assert_eq!(
        h.style_str_of(fill.hole(0)),
        Some("color: navy"),
        "the fresh skeleton re-applied the current mirrors: {:?}",
        h.style_str_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}

/// The M47 html-lift contract, end to end: a raw-html bind inside a
/// branch-mount fill delivers its string through the child's per-outlet
/// mirrors, the callback applies it through `Fragment::set_html` on the fill
/// hole (the tiered dynamic's own host commit — the profile tier was decided
/// at admission), re-delivery re-applies without rebuilding anything, and a
/// child-driven branch cycle tears the fill down and re-applies the current
/// mirrors on the fresh skeleton. The unfilled twin keeps its fallback.
/// (ADR-0061 — the M46 report's carried gap, the html half; the ref half
/// keeps its denial.)
#[test]
fn html_branch_fill_delivers_and_reapplies_the_delivered_html() {
    let mut h = MockHost::new();
    let mut app = branch_fill_html::App::build(&mut h, branch_fill_html::AppProps::default());
    // The branch mounted at build (on = true); the fill carries the html the
    // parent's prop-pass arm delivered during the init flush.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the html fill mounted");
    assert_eq!(
        h.html_of(fill.hole(0)),
        Some("<b>bold</b>"),
        "the delivered html landed on the fill hole: {:?}",
        h.html_of(fill.hole(0))
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/M31-M35).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the parent's prop-pass arm delivers
    // the new html text, the child's value tick re-applies it.
    let creates_before = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_rich("<i>tally</i>".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        h.html_of(fill.hole(0)),
        Some("<i>tally</i>"),
        "the re-delivered html re-applied through the value tick: {:?}",
        h.html_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "an html re-delivery rebuilds nothing"
    );
    assert_eq!(
        h.count_kind("Destroy"),
        destroys_before,
        "an html re-delivery disposes nothing"
    );
    // Child-driven branch cycle: the flip arm mounts the fresh skeleton,
    // hands it the CURRENT mirrors, and marks the value tick — the fill
    // comes back with the last delivered html, synchronously.
    let creates = h.count_kind("Create");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its html fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted.slot_fill(0).expect("the html fill remounted");
    assert_eq!(
        h.html_of(fill.hole(0)),
        Some("<i>tally</i>"),
        "the fresh skeleton re-applied the current mirrors: {:?}",
        h.html_of(fill.hole(0))
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}
/// REF BRANCH FILL, the whole lifecycle on the mock host: the build-time
/// branch mount runs the registered callback, whose capture section records
/// the fill hole's node on the fill's own fragment (`Fragment::capture_ref`,
/// overwrite-per-slot idempotence), and the parent's build pull resolves it
/// into `ref_mark` — the field the parent's effects read. A re-delivery
/// re-applies the text bind through the value tick AND re-pulls the capture
/// in the prop-pass arm (zero rebuilds, same node). A child-driven branch
/// cycle tears the fill (and its mirror) down with the branch, the remount's
/// callback re-records the FRESH hole's node, and the parent's field lands
/// on it at the outlet's next delivery — stale until the parent's own code
/// re-pulls, because the callback cannot touch parent state (ADR-0024 §4).
/// The unfilled twin keeps its fallback. (ADR-0062 — the M47 report's
/// carried gap, the ref half: "the parent-state channel stays a real
/// design, unstarted".)
#[test]
fn ref_branch_fill_records_and_pulls_the_capture_through_the_branch_cycle() {
    let mut h = MockHost::new();
    let mut app = branch_fill_ref::App::build(&mut h, branch_fill_ref::AppProps::default());
    // The branch mounted at build; the fill carries the text bind the
    // parent's prop-pass arm delivered during the init flush, and the
    // build pull landed the captured hole in `ref_mark`.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the ref fill mounted");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the build pull landed the captured node in the parent's field"
    );
    // The unfilled twin keeps its fallback (byte-for-behavior M29/ADR-0045+).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    // Re-delivery without a branch flip: the prop-pass arm re-applies the
    // new text AND re-pulls the capture — zero rebuilds, same node.
    let creates_before = h.count_kind("Create");
    app.set_tag("tally".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the delivery's re-pull keeps the field on the live hole"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a re-delivery rebuilds nothing"
    );
    // Child-driven branch cycle: the flip tears the fill and its mirror down
    // with the branch; the remount's callback records the FRESH hole's node;
    // the parent's field is stale until the parent's own pull runs.
    let creates = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the branch and its ref fill were torn down with it"
    );
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fresh = remounted
        .slot_fill(0)
        .expect("the ref fill remounted")
        .hole(0);
    assert_ne!(
        app.ref_mark, fresh,
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    // The next delivery: the prop-pass arm re-pulls and the field lands on
    // the fresh node — exactly the surface the unmount destroyed.
    app.set_tag("fresh".into());
    lig_runtime::flush(&mut app, &mut h);
    let filled = app.panel.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fresh fill");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the next delivery's re-pull landed the fresh node in the parent's field"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The twin rode the whole cycle untouched.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}
/// BRANCH-LEG REF FILL (ADR-0063 — the M48 report's carried bullet, the
/// branch-leg half of "a real per-item parent-state protocol stays
/// unstarted"): the use sits ON a branch leg (per-mount identity, M10/M18),
/// so the parent-state channel's pull rides its OWN two moments — the
/// mounting arm's leg walk guarded on the `Option` instance field (the M25
/// capture discipline: the pull runs after the child's build, whose
/// build-time branch mount already ran the registered callback), and the
/// delivery arm's guarded re-pull after each flush. The App-driven branch
/// cycle re-pulls AT MOUNT (the fresh node lands with the fresh instance);
/// a child-driven cycle leaves the field stale until the next delivery's
/// re-pull (the callback cannot touch parent state, ADR-0024 §4 — the
/// ADR-0062 staleness discipline, per mount). The direct-use twin keeps its
/// fallback through every phase.
#[test]
fn branch_leg_ref_fill_pulls_per_mount_through_both_moments() {
    let mut h = MockHost::new();
    let mut app = branch_leg_fill_ref::App::build(&mut h, branch_leg_fill_ref::AppProps::default());
    // Build: the Show branch mounted in the initial flush, the mounting arm
    // built the per-mount child, the child's build-time branch mount ran the
    // registered callback, and the leg walk's pull landed the capture.
    let inst = app.panel.as_ref().expect("per-mount child built at build");
    let filled = inst.frag.branch(0).expect("the child's branch mounted");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at the child's build"
    );
    let fill = filled.slot_fill(0).expect("the ref fill mounted");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the mounting arm's pull landed the captured node in the parent's field"
    );
    // The direct-use twin keeps its fallback.
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
    // Re-delivery without a flip: the delivery arm re-applies the new text
    // AND re-pulls the capture — zero rebuilds, same node.
    let creates_before = h.count_kind("Create");
    app.set_tag("tally".into());
    lig_runtime::flush(&mut app, &mut h);
    let inst = app.panel.as_ref().expect("child survives the delivery");
    let filled = inst.frag.branch(0).expect("branch still mounted");
    let fill = filled.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the delivery's re-pull keeps the field on the live hole"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates_before,
        "a re-delivery rebuilds nothing"
    );
    // The APP-driven branch cycle: the mounting arm disposes the per-mount
    // instance with the leg and rebuilds it on the flip — the fresh
    // instance's callback records the fresh capture and the leg walk's pull
    // lands it AT MOUNT (no delivery needed).
    let creates = h.count_kind("Create");
    let destroys_before = h.count_kind("Destroy");
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut h);
    assert!(
        app.panel.is_none(),
        "the per-mount child unmounted with the leg"
    );
    let destroyed_since = h.count_kind("Destroy") - destroys_before;
    assert!(
        destroyed_since > 0,
        "the leg, its child and the ref fill were torn down with it"
    );
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut h);
    let inst = app.panel.as_ref().expect("the per-mount child remounted");
    let remounted = inst.frag.branch(0).expect("the child's branch remounted");
    let fresh = remounted
        .slot_fill(0)
        .expect("the ref fill remounted")
        .hole(0);
    assert_eq!(
        app.ref_mark, fresh,
        "the mounting arm's pull landed the fresh capture at mount"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates + destroyed_since,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    // The CHILD-driven cycle: the fill (and its mirror) tear down with the
    // child's branch; the remount's callback re-records the fresh hole; the
    // parent's field is stale until the parent's own pull runs.
    let inst = app.panel.as_mut().expect("child alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut h);
    let inst = app.panel.as_ref().expect("child survives its own flip");
    assert!(
        !inst.frag.branch_is(0),
        "the child's branch unmounted (the fill and its mirror went with it)"
    );
    let inst = app.panel.as_mut().expect("child alive after the flip");
    inst.set_on(true);
    lig_runtime::flush(inst, &mut h);
    let inst = app.panel.as_ref().expect("child alive after the flip");
    let remounted = inst.frag.branch(0).expect("the child's branch remounted");
    let fresh = remounted
        .slot_fill(0)
        .expect("the ref fill remounted")
        .hole(0);
    assert_ne!(
        app.ref_mark, fresh,
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    // The next delivery: the delivery arm's re-pull lands the fresh node.
    app.set_tag("fresh".into());
    lig_runtime::flush(&mut app, &mut h);
    let inst = app.panel.as_ref().expect("child alive after the delivery");
    let remounted = inst.frag.branch(0).expect("branch still mounted");
    let fill = remounted.slot_fill(0).expect("the fresh fill");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the next delivery's re-pull landed the fresh node in the parent's field"
    );
    // The direct-use twin rode the whole cycle untouched.
    let bare = app
        .panel_2
        .frag
        .branch(0)
        .expect("twin branch still mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled twin's fallback is untouched"
    );
}
/// The item-slot receiver of the parent-state channel, end to end (ADR-0064
/// — the M49 report's carried bullet, quoted: "The item-slot half of the
/// protocol (refs in a list-body use's branch-fill, a branch-in-item leg's,
/// or a deeper item subtree's) keeps the precise denial — the per-item
/// parent-state protocol stays unstarted"): the committed `item_fill_ref`
/// unit — the same artifact the parity gate byte-pins on both frontend legs
/// — built on the mock host. The use IS the list body (the M13 per-item
/// instance store) and its branch-outlet fill carries `ref={mark}` /
/// `ref="mark"`: the M13 store gains its ref contract — a per-item
/// `Vec<Option<NodeId>>` the reconcile's mirrors keep in lockstep with the
/// instance store (insert sizes the slot and pulls through the fresh
/// instance's fill container — the build's branch mount already ran the
/// registered callback, move repositions with the LIS-stable instance,
/// remove drops the entry with the item) and the replay re-pulls per
/// reconcile. The callback stays state-free (ADR-0024 §4); a child-driven
/// branch cycle leaves the item's field stale until the next reconcile's
/// re-pull lands the fresh node (the ADR-0062 staleness discipline, per
/// item).
#[test]
fn item_fill_ref_pulls_per_item_through_the_reconcile() {
    let mut h = MockHost::new();
    let mut app = item_fill_ref::App::build(&mut h, item_fill_ref::AppProps::default());
    // Build: the first flush ran the reconcile — alpha/beta mounted per
    // item, each child's build-time branch mount ran the registered
    // callback, and the insert arm's pull landed each capture per item.
    assert_eq!(app.panel.len(), 2, "alpha/beta mounted per item at build");
    let alpha_fill = app.panel[0]
        .as_ref()
        .expect("alpha instance")
        .frag
        .branch(0)
        .expect("alpha's branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f1_d0[0],
        Some(alpha_fill),
        "the insert arm's pull landed the capture per item"
    );
    let beta_fill = app.panel[1]
        .as_ref()
        .expect("beta instance")
        .frag
        .branch(0)
        .expect("beta's branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f1_d0[1],
        Some(beta_fill),
        "each item's pull addresses its own instance"
    );
    assert_ne!(
        alpha_fill, beta_fill,
        "per-item instances capture distinct holes"
    );
    // A keyed move: the LIS plan repositions the SAME instances (M13) and
    // the ref entries reposition with them — the capture rides the
    // instance's own fragment, so the pull address moves with the item.
    let creates = h.count_kind("Create");
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.panel.len(), 2, "the move keeps both items");
    let moved = app.panel[0]
        .as_ref()
        .expect("beta repositioned to index 0")
        .frag
        .branch(0)
        .expect("beta's branch still mounted")
        .slot_fill(0)
        .expect("beta's fill survives the move")
        .hole(0);
    assert_eq!(
        app.ref_mark_f1_d0[0],
        Some(moved),
        "the move mirror repositioned the ref entry with the instance"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    // Remove + insert: alpha (at index 1) tears down with its ref entry;
    // gamma's insert sizes the slot and pulls the fresh capture.
    let stale_alpha = app.ref_mark_f1_d0[1];
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f1_d0.len(),
        2,
        "the ref store stays in lockstep with the instance store"
    );
    let gamma_fill = app.panel[1]
        .as_ref()
        .expect("gamma instance")
        .frag
        .branch(0)
        .expect("gamma's branch mounted")
        .slot_fill(0)
        .expect("gamma's ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f1_d0[1],
        Some(gamma_fill),
        "the insert arm's pull landed the fresh item's capture"
    );
    assert_ne!(
        app.ref_mark_f1_d0[1], stale_alpha,
        "the removed item's entry went with it"
    );
    // The child-driven branch cycle, per item: beta's flip tears the fill
    // (and its mirror) down with the child's branch; the remount's callback
    // re-records the fresh hole; the parent's field is stale until the
    // parent's own pull runs — the next reconcile's replay re-pull.
    let inst = app.panel[0].as_mut().expect("beta alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut h);
    assert!(
        !app.panel[0]
            .as_ref()
            .expect("beta survives its own flip")
            .frag
            .branch_is(0),
        "the child's branch unmounted (the fill and its mirror went with it)"
    );
    let inst = app.panel[0].as_mut().expect("beta alive after the flip");
    inst.set_on(true);
    lig_runtime::flush(inst, &mut h);
    let fresh = app.panel[0]
        .as_ref()
        .expect("beta alive after the flip")
        .frag
        .branch(0)
        .expect("beta's branch remounted")
        .slot_fill(0)
        .expect("the ref fill remounted")
        .hole(0);
    assert_ne!(
        app.ref_mark_f1_d0[0],
        Some(fresh),
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    // The next reconcile: the replay's re-pull lands the fresh node (zero
    // structural ops — same content, the replay alone re-pulls).
    let creates = h.count_kind("Create");
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f1_d0[0],
        Some(fresh),
        "the replay's re-pull landed the fresh node in the item's field"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "the re-pull is a read of the mirror — no rebuild"
    );
}

/// The nested item-slot receiver of the parent-state channel, driven end to
/// end (ADR-0065 — the M50 report's carried bullet, quoted: "The deeper
/// per-item shapes keep the precise denial (the branch-in-item leg's
/// receiver and the nested item subtree's — one mechanism per milestone; the
/// frontends already deny the branch-in-item leg's component uses)"). The
/// NESTED ITEM SUBTREE half lifts: the use IS a NESTED list's body (the M28
/// inner replay's shape) and its branch-outlet fill carries `ref={mark}` /
/// `ref="mark"`. The squared M13 store — `Vec<Vec<Option<Child>>>`, outer
/// index × inner index — gains the ref contract: a per-use
/// `Vec<Vec<Option<NodeId>>>` the OUTER reconcile's plan ops mirror on the
/// outer dimension (insert sizes the inner vec, move repositions it whole,
/// remove drains it with the item — tearing every inner instance down) and
/// the INNER reconcile mirrors on the inner dimension through the
/// per-outer-item slices it takes as params (the M27 leg-tracker plumbing):
/// insert sizes the slot and pulls through the fresh instance's fill
/// container, move repositions with the LIS-stable instance, remove drops
/// the entry with the item, and the inner replay's re-pull is the delivery
/// moment. The callback stays state-free (ADR-0024 §4); a child-driven
/// branch cycle leaves the item's field stale until the next reconcile's
/// re-pull lands the fresh node (the ADR-0062 staleness discipline, per
/// item × per item). The remaining deeper per-item shapes — a
/// branch-in-item leg, a cube-deeper item subtree — keep their own precise
/// denial (fail-closed — one mechanism per milestone, the M27→M28→M30
/// recipe).
#[test]
fn nested_item_fill_ref_pulls_per_item_square_through_the_reconcile() {
    let mut h = MockHost::new();
    let mut app =
        nested_item_fill_ref::App::build(&mut h, nested_item_fill_ref::AppProps::default());
    // Build: the first flush ran the OUTER reconcile (rows = [len-2,
    // len-1]); each outer item's replay ran the INNER reconcile, whose
    // insert arms built + stored the per-item² instances and pulled each
    // fresh instance's capture through its fill container.
    assert_eq!(app.panel.len(), 2, "two outer rows mounted at build");
    assert_eq!(
        app.panel[0].len(),
        2,
        "alpha/beta mounted per inner item at build"
    );
    assert_eq!(
        app.panel[1].len(),
        1,
        "gamma mounted per inner item in the second row"
    );
    let alpha_fill = app.panel[0][0]
        .as_ref()
        .expect("alpha instance")
        .frag
        .branch(0)
        .expect("alpha's branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f2_d0[0][0],
        Some(alpha_fill),
        "the inner insert arm's pull landed the capture per item × per item"
    );
    let gamma_fill = app.panel[1][0]
        .as_ref()
        .expect("gamma instance")
        .frag
        .branch(0)
        .expect("gamma's branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f2_d0[1][0],
        Some(gamma_fill),
        "each outer row's slice addresses its own instances"
    );
    assert_ne!(
        alpha_fill, gamma_fill,
        "per-item² instances capture distinct holes"
    );
    // An INNER keyed move: the inner LIS plan repositions the SAME
    // instances (M13, squared) and the ref entries reposition with them.
    let creates = h.count_kind("Create");
    app.set_rows(vec![
        vec!["beta".into(), "alpha".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app.panel[0][0]
        .as_ref()
        .expect("beta repositioned to inner index 0")
        .frag
        .branch(0)
        .expect("beta's branch still mounted")
        .slot_fill(0)
        .expect("beta's fill survives the move")
        .hole(0);
    assert_eq!(
        app.ref_mark_f2_d0[0][0],
        Some(moved),
        "the inner move mirror repositioned the ref entry with the instance"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "an inner keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    // Remove + insert (inner): alpha tears down with its ref entry; delta's
    // insert sizes the slot and pulls the fresh capture.
    let stale_alpha = app.ref_mark_f2_d0[0][1];
    app.set_rows(vec![
        vec!["beta".into(), "delta".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f2_d0[0].len(),
        2,
        "the inner ref store stays in lockstep with the instance store"
    );
    let delta_fill = app.panel[0][1]
        .as_ref()
        .expect("delta instance")
        .frag
        .branch(0)
        .expect("delta's branch mounted")
        .slot_fill(0)
        .expect("delta's ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f2_d0[0][1],
        Some(delta_fill),
        "the inner insert arm's pull landed the fresh item's capture"
    );
    assert_ne!(
        app.ref_mark_f2_d0[0][1], stale_alpha,
        "the removed inner item's entry went with it"
    );
    // A child-driven branch cycle, per item × per item: beta's flip tears
    // the fill (and its mirror) down with the child's branch; the remount's
    // callback re-records the fresh hole; the parent's field is stale until
    // the parent's own pull runs — the next reconcile's inner replay
    // re-pull.
    let inst = app.panel[0][0]
        .as_mut()
        .expect("beta alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut h);
    assert!(
        !app.panel[0][0]
            .as_ref()
            .expect("beta survives its own flip")
            .frag
            .branch_is(0),
        "the child's branch unmounted (the fill and its mirror went with it)"
    );
    let inst = app.panel[0][0].as_mut().expect("beta alive after the flip");
    inst.set_on(true);
    lig_runtime::flush(inst, &mut h);
    let fresh = app.panel[0][0]
        .as_ref()
        .expect("beta alive after the flip")
        .frag
        .branch(0)
        .expect("beta's branch remounted")
        .slot_fill(0)
        .expect("the ref fill remounted")
        .hole(0);
    assert_ne!(
        app.ref_mark_f2_d0[0][0],
        Some(fresh),
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    // The next reconcile: the inner replay's re-pull lands the fresh node
    // (zero structural ops — same content, the replay alone re-pulls).
    let creates = h.count_kind("Create");
    app.set_rows(vec![
        vec!["beta".into(), "delta".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f2_d0[0][0],
        Some(fresh),
        "the inner replay's re-pull landed the fresh node in the item's field"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "the re-pull is a read of the mirror — no rebuild"
    );
    // An OUTER keyed move: the outer plan repositions the inner Vecs WHOLE
    // (the outer dimension of the squared store) — the instances and their
    // ref entries ride, zero rebuilds.
    let creates = h.count_kind("Create");
    let row0 = app.ref_mark_f2_d0[0].clone();
    let row1 = app.ref_mark_f2_d0[1].clone();
    app.set_rows(vec![
        vec!["gamma".into()],
        vec!["beta".into(), "delta".into()],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f2_d0[0], row1,
        "the outer move repositioned the inner ref vecs with the rows"
    );
    assert_eq!(
        app.ref_mark_f2_d0[1], row0,
        "the outer move keeps every inner entry in its row"
    );
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "an outer keyed move rebuilds nothing (the inner vecs ride whole)"
    );
}
/// PER INNER ITEM through the inner replay (the L3 reconcile addresses the
/// inner item fragment's own list table — the per-item-cube state is the
/// fragment-per-item itself), the L3 binds apply with all three items
/// substituted, each L3 handler attaches per fresh inner-inner item, and
/// dispatch rides the index-TRIPLE-addressed fire fn. A branch-less keyed
/// diff at ANY level repositions the same fragments, the recursive teardown
/// disposes every level with its item, and a fresh remount re-attaches
/// exactly once. (ADR-0043, "Carried gaps unchanged": per-item³ lists —
/// the next level of the M28 mechanism.)
#[test]
fn cube_list_events_mount_and_dispatch_per_item_cube() {
    let mut h = MockHost::new();
    let mut app = for_event_cube::generated::Cube::build(
        &mut h,
        for_event_cube::generated::CubeProps::default(),
    );
    // One group [[alpha, beta]]; the outer item (the ul body fragment)
    // carries the inner table, each inner item (the li fragment) carries its
    // own L3 table, and the spans carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        2,
        "alpha/beta mounted on the li fragment's own table"
    );
    let beta = li.list_item(0, 1).expect("the second span mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L3 bind applied");
    // One attach per fresh inner-inner item, at the cube insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh span: {h:?}");
    // Dispatch rides the index-TRIPLE-addressed fire fn: outer 0, inner 0,
    // inner-inner 1.
    app.fire_f3_d0(&mut h, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live triple dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // triple) — never a panic.
    app.fire_f3_d0(&mut h, 3, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f3_d0(&mut h, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f3_d0(&mut h, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale triples are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, and the li's L3
    // list with its own attach — the replay fans out over every live item.
    app.set_groups(vec![
        vec![vec!["alpha".into(), "beta".into()]],
        vec![vec!["gamma".into()]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    // The second group's li fragment carries gamma's L3 table; the first
    // group's beta span node rides the move check below (node ids are
    // `Copy`).
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let len = second_li.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh li's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh li's own table carries gamma");
    app.fire_f3_d0(&mut h, 1, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh triple dispatches");
    // A keyed diff at the L3 level repositions the SAME fragments: the first
    // group's li reorders its spans without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec!["beta".into(), "alpha".into()]],
        vec![vec!["gamma".into()]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L3 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec!["again".into()]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh li mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L3 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner item attached exactly once"
    );
    app.fire_f3_d0(&mut h, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live triple"
    );
}

/// The M36 per-item⁴ event dispatch, end to end: a keyed For on the L3
/// (doubly-nested) body mounts per cube item inside the cube replay — the
/// L4 reconcile addresses the CUBE ITEM fragment's own list table (the
/// fragment-per-item itself), the L4 binds apply with all four items
/// substituted, each L4 handler attaches per fresh inner-inner-inner item,
/// and dispatch rides the index-QUAD-addressed fire fn. A branch-less keyed
/// diff at ANY level repositions the same fragments, the recursive teardown
/// disposes every level with its item, and a fresh remount re-attaches
/// exactly once. (docs/m30/REPORT.md, "Remaining gaps / risks":
/// "Per-item⁴ lists (a list on the L3 body) keep the precise E118 denial —
/// … the M27→M28→M30 precedent suggests one level per mechanism
/// milestone" — one level per milestone is exactly this lift.)
#[test]
fn quad_list_events_mount_and_dispatch_per_item_quad() {
    let mut h = MockHost::new();
    let mut app = for_event_quad::generated::Quad::build(
        &mut h,
        for_event_quad::generated::QuadProps::default(),
    );
    // One group [[[alpha, beta]]]; the outer item (the ul body fragment)
    // carries the inner table, each inner item (the li fragment) carries its
    // own L3 table, each cube item (the div fragment) carries its own L4
    // table, and the spans carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        2,
        "alpha/beta mounted on the div fragment's own table"
    );
    let beta = div.list_item(0, 1).expect("the second span mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L4 bind applied");
    // One attach per fresh inner-inner-inner item, at the quad insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh span: {h:?}");
    // Dispatch rides the index-QUAD-addressed fire fn: outer 0, inner 0,
    // cube 0, inner-inner-inner 1.
    app.fire_f4_d0(&mut h, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live quad dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // quad) — never a panic.
    app.fire_f4_d0(&mut h, 3, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f4_d0(&mut h, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f4_d0(&mut h, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f4_d0(&mut h, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale quads are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, and the div's L4 list with its own attach — the replay fans out
    // over every live item.
    app.set_groups(vec![
        vec![vec![vec!["alpha".into(), "beta".into()]]],
        vec![vec![vec!["gamma".into()]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let len = second_div.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh div's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh div's own table carries gamma");
    app.fire_f4_d0(&mut h, 1, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh quad dispatches");
    // A keyed diff at the L4 level repositions the SAME fragments: the first
    // group's div reorders its spans without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec!["beta".into(), "alpha".into()]]],
        vec![vec![vec!["gamma".into()]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L4 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec!["again".into()]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh div mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L4 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner item attached exactly once"
    );
    app.fire_f4_d0(&mut h, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live quad"
    );
}

/// The M37 demo: per-item⁵ list events — the depth lineage's next level.
/// The plan line this test pins (docs/m36/REPORT.md, "Remaining gaps /
/// risks"): "Per-item⁵ lists (a list on the L4 body) keep the precise E118
/// denial — the next level keeps the one-level-per-milestone recipe
/// (carried, unchanged)" — one level per milestone is exactly this lift.
#[test]
fn penta_list_events_mount_and_dispatch_per_item_penta() {
    let mut h = MockHost::new();
    let mut app = for_event_penta::generated::Penta::build(
        &mut h,
        for_event_penta::generated::PentaProps::default(),
    );
    // One group [[[[alpha, beta]]]]; the outer item (the ul body fragment)
    // carries the inner table, each inner item (the li fragment) carries its
    // own L3 table, each cube item (the div fragment) carries its own L4
    // table, each quad item (the p fragment) carries its own L5 table, and
    // the spans carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        2,
        "alpha/beta mounted on the p fragment's own table"
    );
    let beta = p.list_item(0, 1).expect("the second span mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L5 bind applied");
    // One attach per fresh inner-inner-inner-inner item, at the penta insert
    // arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh span: {h:?}");
    // Dispatch rides the index-QUINT-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, inner-inner-inner-inner 1.
    app.fire_f5_d0(&mut h, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live penta dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // quint) — never a panic.
    app.fire_f5_d0(&mut h, 3, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f5_d0(&mut h, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f5_d0(&mut h, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f5_d0(&mut h, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f5_d0(&mut h, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale quints are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, and the p's L5 list with its own attach —
    // the replay fans out over every live item.
    app.set_groups(vec![
        vec![vec![vec![vec!["alpha".into(), "beta".into()]]]],
        vec![vec![vec![vec!["gamma".into()]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let len = second_p.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh p's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh p's own table carries gamma");
    app.fire_f5_d0(&mut h, 1, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh penta dispatches");
    // A keyed diff at the L5 level repositions the SAME fragments: the first
    // group's p reorders its spans without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec!["beta".into(), "alpha".into()]]]],
        vec![vec![vec![vec!["gamma".into()]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L5 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec!["again".into()]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh p mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L5 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f5_d0(&mut h, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live penta"
    );
}

/// The M38 demo: per-item⁶ list events — the depth lineage's next level.
/// The plan line this test pins (docs/m37/REPORT.md, "Remaining gaps /
/// risks"): "Per-item⁶ lists (a list on the L5 body) keep the precise E118
/// denial — the next level keeps the one-level-per-milestone recipe
/// (carried, unchanged)" — one level per milestone is exactly this lift.
#[test]
fn hexa_list_events_mount_and_dispatch_per_item_hexa() {
    let mut h = MockHost::new();
    let mut app = for_event_hexa::generated::Hexa::build(
        &mut h,
        for_event_hexa::generated::HexaProps::default(),
    );
    // One group [[[[[alpha, beta]]]]]; the outer item (the ul body fragment)
    // carries the inner table, each inner item (the li fragment) carries its
    // own L3 table, each cube item (the div fragment) carries its own L4
    // table, each quad item (the p fragment) carries its own L5 table, each
    // penta item (the section fragment) carries its own L6 table, and the
    // spans carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        2,
        "alpha/beta mounted on the section fragment's own table"
    );
    let beta = section.list_item(0, 1).expect("the second span mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L6 bind applied");
    // One attach per fresh inner-inner-inner-inner-inner item, at the hexa
    // insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh span: {h:?}");
    // Dispatch rides the index-HEXA-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, inner-inner-inner-inner-inner 1.
    app.fire_f6_d0(&mut h, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live hexa dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // hexa) — never a panic.
    app.fire_f6_d0(&mut h, 3, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f6_d0(&mut h, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f6_d0(&mut h, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f6_d0(&mut h, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f6_d0(&mut h, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f6_d0(&mut h, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale hexas are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, and the section's L6 list
    // with its own attach — the replay fans out over every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec!["alpha".into(), "beta".into()]]]]],
        vec![vec![vec![vec![vec!["gamma".into()]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let len = second_section.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh section's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh section's own table carries gamma");
    app.fire_f6_d0(&mut h, 1, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh hexa dispatches");
    // A keyed diff at the L6 level repositions the SAME fragments: the first
    // group's section reorders its spans without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec!["beta".into(), "alpha".into()]]]]],
        vec![vec![vec![vec![vec!["gamma".into()]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved span's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L6 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec!["again".into()]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh section mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L6 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f6_d0(&mut h, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live hexa"
    );
}

/// The M39 demo: per-item⁷ list events — the depth lineage's next level.
/// The plan line this test pins (docs/m38/REPORT.md, "Remaining gaps /
/// risks"): "Per-item⁷ lists (a list on the L6 body) keep the precise E118
/// denial — the next level keeps the one-level-per-milestone recipe
/// (carried, unchanged)" — one level per milestone is exactly this lift.
#[test]
fn hepta_list_events_mount_and_dispatch_per_item_hepta() {
    let mut h = MockHost::new();
    let mut app = for_event_hepta::generated::Hepta::build(
        &mut h,
        for_event_hepta::generated::HeptaProps::default(),
    );
    // One group [[[[[[alpha, beta]]]]]]; the outer item (the ul body fragment)
    // carries the inner table, each inner item (the li fragment) carries its
    // own L3 table, each cube item (the div fragment) carries its own L4
    // table, each quad item (the p fragment) carries its own L5 table, each
    // penta item (the section fragment) carries its own L6 table, each hexa
    // item (the span fragment) carries its own L7 table, and the bolds carry
    // their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        2,
        "alpha/beta mounted on the span fragment's own table"
    );
    let beta = span.list_item(0, 1).expect("the second bold mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L7 bind applied");
    // One attach per fresh inner-inner-inner-inner-inner-inner item, at the
    // hepta insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh bold: {h:?}");
    // Dispatch rides the index-HEPTA-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0,
    // inner-inner-inner-inner-inner-inner 1.
    app.fire_f7_d0(&mut h, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live hepta dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // hepta) — never a panic.
    app.fire_f7_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f7_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale heptas are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, and
    // the span's L7 list with its own attach — the replay fans out over
    // every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec!["alpha".into(), "beta".into()]]]]]],
        vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let len = second_span.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh span's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh span's own table carries gamma");
    app.fire_f7_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh hepta dispatches");
    // A keyed diff at the L7 level repositions the SAME fragments: the first
    // group's span reorders its bolds without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec!["beta".into(), "alpha".into()]]]]]],
        vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved bold's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L7 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec!["again".into()]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh span mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L7 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f7_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live hepta"
    );
}

/// Octo-list events, end to end (M41 — the per-item⁸ zone of the E118
/// discipline): a keyed `For` inside a SEPTUPLY-NESTED keyed For body mounts
/// PER HEPTA ITEM (the L8 reconcile addresses the hepta item fragment's own
/// list table — the per-item-octo state is the fragment-per-item itself: one
/// outer index, one inner index, one cube index, one quad index, one penta
/// index, one hexa index, one hepta index, one
/// inner-inner-inner-inner-inner-inner-inner index), the L8 binds apply with
/// all eight items substituted, each L8 handler attaches per fresh
/// inner-inner-inner-inner-inner-inner-inner item, and dispatch rides the
/// index-OCT-addressed fire fn. Pre-M41 the shape denied with `LIG-E118` at
/// the handler's own span (fail-closed — per-item⁸ was the depth lineage's
/// next level, one level per mechanism milestone, the M40 report's carried
/// line: "Per-item⁸ lists (a list on the L7 body) keep the precise E118
/// denial — the next level keeps the one-level-per-milestone recipe
/// (carried, unchanged)").
#[test]
fn octo_list_events_mount_and_dispatch_per_item_octo() {
    let mut h = MockHost::new();
    let mut app = for_event_octo::generated::Octo::build(
        &mut h,
        for_event_octo::generated::OctoProps::default(),
    );
    // One group [[[[[[[alpha, beta]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, and the
    // italics carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        2,
        "alpha/beta mounted on the b fragment's own table"
    );
    let beta = bold.list_item(0, 1).expect("the second italic mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L8 bind applied");
    // One attach per fresh inner-inner-inner-inner-inner-inner-inner item,
    // at the octo insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh italic: {h:?}");
    // Dispatch rides the index-OCT-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0,
    // inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live octo dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // octo) — never a panic.
    app.fire_f8_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale octos are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, and the b's L8 list with its own attach — the replay
    // fans out over every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![
            "alpha".into(),
            "beta".into(),
        ]]]]]]],
        vec![vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let len = second_bold.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh b's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh b's own table carries gamma");
    app.fire_f8_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh octo dispatches");
    // A keyed diff at the L8 level repositions the SAME fragments: the first
    // group's b reorders its italics without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![
            "beta".into(),
            "alpha".into(),
        ]]]]]]],
        vec![vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved italic's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L8 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![
        "again".into(),
    ]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh b mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L8 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f8_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live octo"
    );
}

/// Nono-list events, end to end (M42 — the per-item⁹ zone of the E118
/// discipline): a keyed `For` inside an OCTUPLY-NESTED keyed For body mounts
/// PER OCTO ITEM (the L9 reconcile addresses the octo item fragment's own
/// list table — the per-item-nono state is the fragment-per-item itself: one
/// outer index, one inner index, one cube index, one quad index, one penta
/// index, one hexa index, one hepta index, one octo index, one
/// inner-inner-inner-inner-inner-inner-inner-inner index), the L9 binds apply
/// with all nine items substituted, each L9 handler attaches per fresh
/// inner-inner-inner-inner-inner-inner-inner-inner item, and dispatch rides
/// the index-NON-addressed fire fn. Pre-M42 the shape denied with `LIG-E118`
/// at the handler's own span (fail-closed — per-item⁹ was the depth lineage's
/// next level, one level per mechanism milestone, the M41 report's carried
/// line: "Per-item⁹ lists (a list on the L8 body) keep the precise E118
/// denial — the next level keeps the one-level-per-milestone recipe
/// (carried, unchanged)").
#[test]
fn nono_list_events_mount_and_dispatch_per_item_nono() {
    let mut h = MockHost::new();
    let mut app = for_event_nono::generated::Nono::build(
        &mut h,
        for_event_nono::generated::NonoProps::default(),
    );
    // One group [[[[[[[[alpha, beta]]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, each octo
    // item (the i fragment) carries its own L9 table, and the emphasis
    // elements carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        1,
        "the b's single octo list mounted on the b fragment's own table"
    );
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    assert_eq!(
        ital.list_len(0),
        2,
        "alpha/beta mounted on the i fragment's own table"
    );
    let beta = ital.list_item(0, 1).expect("the second emphasis mounted");
    assert_eq!(h.text_of(beta.hole(1)), Some("beta"), "the L9 bind applied");
    // One attach per fresh inner-inner-inner-inner-inner-inner-inner-inner
    // item, at the nono insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh emphasis: {h:?}");
    // Dispatch rides the index-NON-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0, octo 0,
    // inner-inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live nono dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // nono) — never a panic.
    app.fire_f9_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale nonos are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, the b's L8 list, and the i's L9 list with its own
    // attach — the replay fans out over every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![
            "alpha".into(),
            "beta".into(),
        ]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let second_ital = second_bold.list_item(0, 0).expect("the fresh i mounted");
        let len = second_ital.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh i's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh i's own table carries gamma");
    app.fire_f9_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh nono dispatches");
    // A keyed diff at the L9 level repositions the SAME fragments: the first
    // group's i reorders its emphasis elements without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![
            "beta".into(),
            "alpha".into(),
        ]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec!["gamma".into()]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved emphasis's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L9 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![
        "again".into(),
    ]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh i mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L9 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f9_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live nono"
    );
}

#[test]
fn dec_list_events_mount_and_dispatch_per_item_dec() {
    let mut h = MockHost::new();
    let mut app =
        for_event_dec::generated::Dec::build(&mut h, for_event_dec::generated::DecProps::default());
    // One group [[[[[[[[[["alpha", "beta"]]]]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, each octo
    // item (the i fragment) carries its own L9 table, each nono item (the
    // em fragment) carries its own L10 table, and the underline elements
    // carry their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        1,
        "the b's single octo list mounted on the b fragment's own table"
    );
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    assert_eq!(
        ital.list_len(0),
        1,
        "the i's single nono list mounted on the i fragment's own table"
    );
    let em = ital.list_item(0, 0).expect("the em item mounted");
    assert_eq!(
        em.list_len(0),
        2,
        "alpha/beta mounted on the em fragment's own table"
    );
    let beta = em.list_item(0, 1).expect("the second underline mounted");
    assert_eq!(
        h.text_of(beta.hole(1)),
        Some("beta"),
        "the L10 bind applied"
    );
    // One attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-
    // inner item, at the dec insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh underline: {h:?}");
    // Dispatch rides the index-DEC-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0, octo 0, nono 0,
    // inner-inner-inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live dec dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // dec) — never a panic.
    app.fire_f10_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale decs are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, the b's L8 list, the i's L9 list, and the em's L10
    // list with its own attach — the replay fans out over every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "alpha".into(),
            "beta".into(),
        ]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let second_ital = second_bold.list_item(0, 0).expect("the fresh i mounted");
        let second_em = second_ital.list_item(0, 0).expect("the fresh em mounted");
        let len = second_em.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh em's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh em's own table carries gamma");
    app.fire_f10_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh dec dispatches");
    // A keyed diff at the L10 level repositions the SAME fragments: the first
    // group's em reorders its underline elements without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "beta".into(),
            "alpha".into(),
        ]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved underline's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L10 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        "again".into(),
    ]]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh em mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L10 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f10_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live dec"
    );
}

#[test]
fn undec_list_events_mount_and_dispatch_per_item_undec() {
    let mut h = MockHost::new();
    let mut app = for_event_undec::generated::Undec::build(
        &mut h,
        for_event_undec::generated::UndecProps::default(),
    );
    // One group [[[[[[[[[[["alpha", "beta"]]]]]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, each octo
    // item (the i fragment) carries its own L9 table, each nono item (the
    // em fragment) carries its own L10 table, each dec item (the u
    // fragment) carries its own L11 table, and the underline elements carry
    // their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        1,
        "the b's single octo list mounted on the b fragment's own table"
    );
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    assert_eq!(
        ital.list_len(0),
        1,
        "the i's single nono list mounted on the i fragment's own table"
    );
    let em = ital.list_item(0, 0).expect("the em item mounted");
    assert_eq!(
        em.list_len(0),
        1,
        "the em's single dec list mounted on the em fragment's own table"
    );
    let u10 = em.list_item(0, 0).expect("the u item mounted");
    assert_eq!(
        u10.list_len(0),
        2,
        "alpha/beta mounted on the u fragment's own table"
    );
    let beta = u10.list_item(0, 1).expect("the second underline mounted");
    assert_eq!(
        h.text_of(beta.hole(1)),
        Some("beta"),
        "the L11 bind applied"
    );
    // One attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-
    // inner-inner item, at the undec insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh underline: {h:?}");
    // Dispatch rides the index-UNDEC-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0, octo 0, nono 0, dec 0,
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live undec dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // undec) — never a panic.
    app.fire_f11_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale undecs are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, the b's L8 list, the i's L9 list, the em's L10 list,
    // and the u's L11 list with its own attach — the replay fans out over
    // every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "alpha".into(),
            "beta".into(),
        ]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let second_ital = second_bold.list_item(0, 0).expect("the fresh i mounted");
        let second_em = second_ital.list_item(0, 0).expect("the fresh em mounted");
        let second_u = second_em.list_item(0, 0).expect("the fresh u item mounted");
        let len = second_u.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh u's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh u's own table carries gamma");
    app.fire_f11_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh undec dispatches");
    // A keyed diff at the L11 level repositions the SAME fragments: the first
    // group's u reorders its underline elements without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "beta".into(),
            "alpha".into(),
        ]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved underline's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L11 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        vec!["again".into()],
    ]]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh u item mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L11 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f11_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live undec"
    );
}

#[test]
fn dodec_list_events_mount_and_dispatch_per_item_dodec() {
    let mut h = MockHost::new();
    let mut app = for_event_dodec::generated::Dodec::build(
        &mut h,
        for_event_dodec::generated::DodecProps::default(),
    );
    // One group [[[[[[[[[[["alpha", "beta"]]]]]]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, each octo
    // item (the i fragment) carries its own L9 table, each nono item (the
    // em fragment) carries its own L10 table, each dec item (the u
    // fragment) carries its own L11 table, each dec item (the u fragment) carries its own L12 table, and the underline elements carry
    // their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        1,
        "the b's single octo list mounted on the b fragment's own table"
    );
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    assert_eq!(
        ital.list_len(0),
        1,
        "the i's single nono list mounted on the i fragment's own table"
    );
    let em = ital.list_item(0, 0).expect("the em item mounted");
    assert_eq!(
        em.list_len(0),
        1,
        "the em's single dec list mounted on the em fragment's own table"
    );
    let u10 = em.list_item(0, 0).expect("the u item mounted");
    let u11 = u10.list_item(0, 0).expect("the underline item mounted");
    assert_eq!(
        u11.list_len(0),
        2,
        "alpha/beta mounted on the underline fragment's own table"
    );
    let beta = u11.list_item(0, 1).expect("the second underline mounted");
    assert_eq!(
        h.text_of(beta.hole(1)),
        Some("beta"),
        "the L12 bind applied"
    );
    // One attach per fresh
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
    // item, at the dodec insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh underline: {h:?}");
    // Dispatch rides the index-UNDEC-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0, octo 0, nono 0, dec 0,
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live dodec dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // undec) — never a panic.
    app.fire_f12_d0(&mut h, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, &EvData::new())
        .expect("the dispatch converges");
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale dodecs are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, the b's L8 list, the i's L9 list, the em's L10 list,
    // the u's L11 list, and the underline's L12 list with its own attach — the replay fans out over
    // every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "alpha".into(),
            "beta".into(),
        ]]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let second_ital = second_bold.list_item(0, 0).expect("the fresh i mounted");
        let second_em = second_ital.list_item(0, 0).expect("the fresh em mounted");
        let second_u10 = second_em.list_item(0, 0).expect("the fresh u item mounted");
        let second_u11 = second_u10
            .list_item(0, 0)
            .expect("the fresh underline mounted");
        let len = second_u11.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh u's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh u's own table carries gamma");
    app.fire_f12_d0(&mut h, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh dodec dispatches");
    // A keyed diff at the L12 level repositions the SAME fragments: the first
    // group's u reorders its underline elements without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "beta".into(),
            "alpha".into(),
        ]]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            "gamma".into(),
        ]]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved underline's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L12 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        vec![vec!["again".into()]],
    ]]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh u item mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L12 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f12_d0(&mut h, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live dodec"
    );
}

#[test]
fn tredec_list_events_mount_and_dispatch_per_item_tredec() {
    let mut h = MockHost::new();
    let mut app = for_event_tredec::generated::Tredec::build(
        &mut h,
        for_event_tredec::generated::TredecProps::default(),
    );
    // One group [[[[[[[[[[["alpha", "beta"]]]]]]]]]]]]]]; the outer item (the ul body
    // fragment) carries the inner table, each inner item (the li fragment)
    // carries its own L3 table, each cube item (the div fragment) carries
    // its own L4 table, each quad item (the p fragment) carries its own L5
    // table, each penta item (the section fragment) carries its own L6
    // table, each hexa item (the span fragment) carries its own L7 table,
    // each hepta item (the b fragment) carries its own L8 table, each octo
    // item (the i fragment) carries its own L9 table, each nono item (the
    // em fragment) carries its own L10 table, each dec item (the u
    // fragment) carries its own L11 table, each dec item (the u fragment) carries its own L12 table, and the underline elements carry
    // their binds applied.
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    assert_eq!(
        outer.list_len(0),
        1,
        "the group's single inner list mounted on the item's own table"
    );
    let li = outer.list_item(0, 0).expect("the li item mounted");
    assert_eq!(
        li.list_len(0),
        1,
        "the li's single cube list mounted on the li fragment's own table"
    );
    let div = li.list_item(0, 0).expect("the div item mounted");
    assert_eq!(
        div.list_len(0),
        1,
        "the div's single quad list mounted on the div fragment's own table"
    );
    let p = div.list_item(0, 0).expect("the p item mounted");
    assert_eq!(
        p.list_len(0),
        1,
        "the p's single penta list mounted on the p fragment's own table"
    );
    let section = p.list_item(0, 0).expect("the section item mounted");
    assert_eq!(
        section.list_len(0),
        1,
        "the section's single hexa list mounted on the section fragment's own table"
    );
    let span = section.list_item(0, 0).expect("the span item mounted");
    assert_eq!(
        span.list_len(0),
        1,
        "the span's single hepta list mounted on the span fragment's own table"
    );
    let bold = span.list_item(0, 0).expect("the b item mounted");
    assert_eq!(
        bold.list_len(0),
        1,
        "the b's single octo list mounted on the b fragment's own table"
    );
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    assert_eq!(
        ital.list_len(0),
        1,
        "the i's single nono list mounted on the i fragment's own table"
    );
    let em = ital.list_item(0, 0).expect("the em item mounted");
    assert_eq!(
        em.list_len(0),
        1,
        "the em's single dec list mounted on the em fragment's own table"
    );
    let u10 = em.list_item(0, 0).expect("the u item mounted");
    let u11 = u10.list_item(0, 0).expect("the underline item mounted");
    let u12 = u11.list_item(0, 0).expect("the L12 item mounted");
    assert_eq!(
        u12.list_len(0),
        2,
        "alpha/beta mounted on the L12 item fragment's own table"
    );
    let beta = u12.list_item(0, 1).expect("the second underline mounted");
    assert_eq!(
        h.text_of(beta.hole(1)),
        Some("beta"),
        "the L13 bind applied"
    );
    // One attach per fresh
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
    // item, at the tredec insert arm.
    let attaches: Vec<_> = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .collect();
    assert_eq!(attaches.len(), 2, "one attach per fresh underline: {h:?}");
    // Dispatch rides the index-UNDEC-addressed fire fn: outer 0, inner 0,
    // cube 0, quad 0, penta 0, hexa 0, hepta 0, octo 0, nono 0, dec 0,
    // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner 1.
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "the live tredec dispatched beta");
    // A stale index at ANY level is a no-op (the sources no longer have the
    // undec) — never a panic.
    app.fire_f13_d0(
        &mut h,
        3,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        9,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    assert_eq!(app.picked, "beta", "stale tredecs are no-ops, not panics");
    // A fresh outer item mounts its own inner list, its li, the li's L3
    // list, the div's L4 list, the p's L5 list, the section's L6 list, the
    // span's L7 list, the b's L8 list, the i's L9 list, the em's L10 list,
    // the u's L11 list, the underline's L12 list, and the L12 item's L13 list with its own attach — the replay fans out over
    // every live item.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["alpha".into(), "beta".into()],
        ]]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["gamma".into()],
        ]]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let second_len = {
        let second = app
            .frag
            .list_item(0, 1)
            .expect("the fresh outer item mounted");
        let second_li = second.list_item(0, 0).expect("the fresh li mounted");
        let second_div = second_li.list_item(0, 0).expect("the fresh div mounted");
        let second_p = second_div.list_item(0, 0).expect("the fresh p mounted");
        let second_section = second_p.list_item(0, 0).expect("the fresh section mounted");
        let second_span = second_section
            .list_item(0, 0)
            .expect("the fresh span mounted");
        let second_bold = second_span.list_item(0, 0).expect("the fresh b mounted");
        let second_ital = second_bold.list_item(0, 0).expect("the fresh i mounted");
        let second_em = second_ital.list_item(0, 0).expect("the fresh em mounted");
        let second_u10 = second_em.list_item(0, 0).expect("the fresh u item mounted");
        let second_u11 = second_u10
            .list_item(0, 0)
            .expect("the fresh underline mounted");
        let second_u12 = second_u11
            .list_item(0, 0)
            .expect("the fresh L12 item mounted");
        let len = second_u12.list_len(0);
        assert_eq!(len, 1, "gamma mounted on the fresh u's own table");
        len
    };
    assert_eq!(second_len, 1, "the fresh u's own table carries gamma");
    app.fire_f13_d0(
        &mut h,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    assert_eq!(app.picked, "gamma", "the fresh tredec dispatches");
    // A keyed diff at the L13 level repositions the SAME fragments: the first
    // group's u reorders its underline elements without a rebuild.
    let beta_node = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 1))
        .map(|f| f.hole(1))
        .expect("beta's node");
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["beta".into(), "alpha".into()],
        ]]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["gamma".into()],
        ]]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut h);
    let moved = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .map(|f| f.hole(1))
        .expect("the moved underline's fragment");
    assert_eq!(
        moved, beta_node,
        "the keyed L13 move repositions the same fragment"
    );
    assert_eq!(
        app.frag
            .list_item(0, 0)
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .and_then(|f| f.list_item(0, 0))
            .map(|f| h.text_of(f.hole(1))),
        Some(Some("beta")),
        "beta now sits at index 0 with its text"
    );
    // Removing the outer item disposes its inner tables with it (the item
    // teardown is recursive — every level goes with its item).
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(app.frag.list_len(0), 0, "both outer items removed");
    // A fresh outer item re-mounts every level and re-attaches exactly once
    // — never the disposed nodes.
    let before = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        vec![vec![vec!["again".into()]]],
    ]]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut h);
    let fresh = app
        .frag
        .list_item(0, 0)
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .and_then(|f| f.list_item(0, 0))
        .expect("the fresh u item mounted");
    assert_eq!(fresh.list_len(0), 1, "the fresh L13 list mounted");
    let after = h
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        after,
        before + 1,
        "the fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item attached exactly once"
    );
    app.fire_f13_d0(
        &mut h,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        &EvData::new(),
    )
    .expect("the dispatch converges");
    assert_eq!(
        app.picked, "again",
        "the fresh item's handler dispatches the live tredec"
    );
}

/// The event lift for branch-fill content (ADR-0054), end to end: an event
/// handler inside a branch-outlet fill compiles — the parent's callback
/// mounts the fill AND attaches the parent-owned record through the record
/// channel keyed per branch mount (`Fragment::attach_forward` on the mounted
/// fill, idempotent per mount), dispatch resolves through
/// `Fragment::forward` and rides the PARENT's fire fn (the handler mutates
/// parent state through its own setter), the unfilled twin stays
/// record-free on its fallback, and a child-driven branch cycle drops the
/// record with the fill fragment and re-attaches it on the fresh mount.
/// (The M39 report's carried gap, quoted: "Events and refs in branch-mount
/// fills keep the precise denial — the callback cannot attach parent-owned
/// records or capture parent refs (ADR-0024 §4); their protocol (a record
/// channel keyed per branch mount) stays a real design, unstarted".)
#[test]
fn event_branch_fill_attaches_the_record_and_dispatches_through_the_parent() {
    let mut h = MockHost::new();
    let mut app = branch_fill_event::App::build(&mut h, branch_fill_event::AppProps::default());
    assert_eq!(app.tag, "x", "initial signal value");
    // The branch mounted at build (on = true); the callback mounted the
    // fill and attached the record on the fill's own fragment.
    let filled = app.panel.frag.branch(0).expect("branch mounted at build");
    assert_eq!(
        filled.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the registered callback mounted the fill at branch mount"
    );
    let fill = filled.slot_fill(0).expect("the event fill mounted");
    let node = fill.hole(0);
    assert_eq!(
        fill.forward(node, lig_runtime::EventKind::Click),
        Some(lig_runtime::HandlerId(2)),
        "the record channel resolves the parent-owned handler id"
    );
    // The unfilled twin keeps its fallback — and no record (byte-for-behavior
    // M29/M31-M35).
    let bare = app.panel_2.frag.branch(0).expect("twin branch mounted");
    assert_eq!(
        bare.slot_origin(0),
        Some(SlotOrigin::Fallback),
        "the unfilled outlet keeps its fallback"
    );
    assert_eq!(
        bare.slot_fallback(0).expect("fallback mounted").forward(
            bare.slot_fallback(0).expect("fallback mounted").hole(0),
            lig_runtime::EventKind::Click
        ),
        None,
        "the fallback carries no forwarded record"
    );
    // Dispatch resolves through the record channel and rides the PARENT's
    // fire fn: the parent's effect arm runs the parent's setter, and the
    // fill's node itself never marks the child's schedule.
    let fill_mut = app
        .panel
        .frag
        .branch_mut(0)
        .expect("branch mounted")
        .slot_fill_mut(0)
        .expect("the event fill mounted");
    assert!(
        !fill_mut.dispatch(node, lig_runtime::EventKind::Click),
        "the forwarded record never marks the fill's own schedule"
    );
    app.fire_2(&mut h, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.tag, "y",
        "the parent's handler dispatched through the forward"
    );
    // Child-driven branch cycle: the unmount tears the fill down (the
    // record dies with the fill fragment), the remount re-attaches through
    // the callback — the fresh record dispatches again.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut h);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut h);
    let remounted = app.panel.frag.branch(0).expect("branch remounted");
    assert_eq!(
        remounted.slot_origin(0),
        Some(SlotOrigin::Fill),
        "the callback re-mounts the fill on the fresh branch"
    );
    let fill = remounted.slot_fill(0).expect("the event fill remounted");
    let node = fill.hole(0);
    assert_eq!(
        fill.forward(node, lig_runtime::EventKind::Click),
        Some(lig_runtime::HandlerId(2)),
        "the record re-attached on the fresh mount"
    );
    app.fire_2(&mut h, &EvData::new())
        .expect("the dispatch converges");
    assert_eq!(
        app.tag, "y",
        "the fresh record dispatches through the parent after the cycle"
    );
}

/// The M52 lift end to end (docs/m51/REPORT.md, "Remaining gaps / risks",
/// first bullet: "the frontends deny its component uses outright, so the
/// receiver is unreachable until a frontend lift of its own"): the
/// committed `item_branch_component` unit — the same artifact the parity
/// gate byte-pins on both frontend legs — built on the mock host. A use on
/// EACH leg of an item branch (the then leg's `Panel`, the else leg's
/// `Badge`): the flip builds per item × per mount (the M27 arm grows the
/// M10 rebuild), the keyed plan mirrors BOTH stores without building
/// (insert slots `None`, remove tears down, move repositions), and the
/// per-item props re-apply per replay pass through the children helpers.
#[test]
fn item_branch_component_mounts_per_item_per_mount() {
    let mut h = MockHost::new();
    let mut app =
        item_branch_component::App::build(&mut h, item_branch_component::AppProps::default());
    // Build: the first flush ran the reconcile — alpha (len > 1) flipped the
    // then leg (the Panel built + stored), b flipped the else leg (the
    // Badge built + stored). Each store slots per item.
    assert_eq!(app.panel.len(), 2, "the then store stays in lockstep");
    assert_eq!(app.badge.len(), 2, "the else store stays in lockstep");
    let alpha = app.panel[0]
        .as_ref()
        .expect("alpha's flip is on: the Panel built");
    assert!(
        app.frag
            .list_item(0, 0)
            .expect("alpha's item fragment")
            .branch_is(0),
        "alpha's flip mounted the then leg on the item fragment"
    );
    let alpha_text_node = alpha.frag.hole(0);
    assert_eq!(
        h.text_of(alpha_text_node),
        Some("alpha"),
        "the then instance's per-item props applied (the children helper ran at the flip)"
    );
    assert!(
        app.panel[1].is_none(),
        "b's then slot stays empty (the flip owns the build)"
    );
    let badge_b = app.badge[1]
        .as_ref()
        .expect("b's flip is off: the Badge built");
    let badge_text_node = badge_b.frag.hole(0);
    assert_eq!(
        h.text_of(badge_text_node),
        Some("b"),
        "the else instance's per-item props applied"
    );
    assert!(app.badge[0].is_none(), "alpha's else slot stays empty");
    // A keyed move: the LIS plan repositions the SAME instances with their
    // items (M13) — zero rebuilds, the stores ride the move mirrors.
    let creates = h.count_kind("Create");
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    let alpha_moved = app.panel[1]
        .as_ref()
        .expect("alpha repositioned to index 1");
    assert_eq!(
        alpha_moved.frag.hole(0),
        alpha_text_node,
        "the move mirror repositioned the SAME instance (its own nodes rode along)"
    );
    assert_eq!(
        h.text_of(alpha_moved.frag.hole(0)),
        Some("alpha"),
        "alpha's props re-applied with the item substituted after the move"
    );
    assert_eq!(
        h.text_of(
            app.badge[0]
                .as_ref()
                .expect("b repositioned to index 0")
                .frag
                .hole(0)
        ),
        Some("b"),
        "b's else instance moved with its item"
    );
    // Remove + insert: alpha tears down with its store entries (the remove
    // mirror walks BOTH stores); "c" inserts — the plan slots `None` into
    // both stores and the replay pass's flip mounts the else leg, building
    // the Badge with the fresh item's props.
    let destroys = h.count_kind("Destroy");
    app.set_items(vec!["b".into(), "c".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert!(
        h.count_kind("Destroy") > destroys,
        "the removed item's instance tore down with the item"
    );
    assert!(
        app.panel[1].is_none(),
        "the fresh item's then slot stays empty (its flip is off)"
    );
    let badge_c = app.badge[1]
        .as_ref()
        .expect("the replay pass built c's Badge at the flip");
    assert_eq!(
        h.text_of(badge_c.frag.hole(0)),
        Some("c"),
        "the fresh item's props applied in the same replay pass that mounted its flip"
    );
    assert_eq!(
        app.panel.len(),
        2,
        "the stores stay in lockstep with the items"
    );
    assert_eq!(
        app.badge.len(),
        2,
        "the stores stay in lockstep with the items"
    );
}

#[test]
fn item_branch_fill_ref_pulls_per_item_per_mount_through_the_flip() {
    // The branch-in-item leg's fill-ref receiver (ADR-0067, M53 — the M52
    // report's "Remaining gaps / risks" first bullet: "The branch-in-item
    // leg's fill-ref receiver keeps the precise denial — the M52 lift admits
    // the uses, the per-item × per-mount store does not deliver fill refs yet
    // (the receiver is the next mechanism)"). The committed
    // `item_branch_fill_ref` unit — the same artifact the parity gate
    // byte-pins on both frontend legs — built on the mock host. A `ref` in
    // the branch-mount fill of the then leg's `Panel` use delivers per item ×
    // per mount: the flip's pull lands the capture at the build moment (the
    // instance builds per item × per mount, not at the reconcile insert), the
    // keyed plan mirrors the ref store WITHOUT pulling (insert `None`, move
    // repositions, remove drops), and the replay re-pulls per pass.
    let mut h = MockHost::new();
    let mut app =
        item_branch_fill_ref::App::build(&mut h, item_branch_fill_ref::AppProps::default());
    // Build: the first flush ran the reconcile — alpha (len > 1) flipped the
    // then leg (the Panel built + stored at index 0), b flipped the else leg
    // (the Badge built at index 1). The flip's pull landed the capture per
    // item × per mount: alpha's ref slot holds its Panel's body-fill node;
    // b's ref slot stays None (the else leg carries no Panel, no fill ref).
    assert_eq!(app.panel.len(), 2, "the then-leg store tracks both items");
    assert_eq!(app.badge.len(), 2, "the else-leg store tracks both items");
    let alpha_fill = app.panel[0]
        .as_ref()
        .expect("alpha's then leg mounted: the Panel built")
        .frag
        .branch(0)
        .expect("alpha's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f3_d0[0],
        Some(alpha_fill),
        "the flip's pull landed the capture per item × per mount (alpha)"
    );
    assert!(
        app.panel[1].is_none(),
        "b's then slot stays empty (the flip owns the build, b flipped the else leg)"
    );
    assert_eq!(
        app.ref_mark_f3_d0[1], None,
        "b's ref slot stays None (the else leg carries no fill ref)"
    );
    // A keyed move: the LIS plan repositions the SAME instance (M13) and the
    // ref entry repositions with it — the capture rides the instance's own
    // fragment, so the pull address moves with the item (zero rebuilds).
    let creates = h.count_kind("Create");
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    let alpha_moved = app.panel[1]
        .as_ref()
        .expect("alpha repositioned to index 1")
        .frag
        .branch(0)
        .expect("alpha's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(alpha_moved, alpha_fill, "the SAME instance rode the move");
    assert_eq!(
        app.ref_mark_f3_d0[1],
        Some(alpha_fill),
        "the move mirror repositioned the ref entry with the item"
    );
    assert_eq!(
        app.ref_mark_f3_d0[0], None,
        "b's ref slot stays None after the move (b's then leg never mounted)"
    );
    // Remove + insert: the outgoing item's ref entry drops with the item,
    // and the fresh item's flip pulls its own capture (per item × per mount).
    app.set_items(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f3_d0[1],
        Some(alpha_fill),
        "alpha's ref entry survived the remove + insert (keyed identity)"
    );
    let gamma_fill = app.panel[0]
        .as_ref()
        .expect("gamma's then leg mounted")
        .frag
        .branch(0)
        .expect("gamma's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f3_d0[0],
        Some(gamma_fill),
        "the fresh item's flip pulled its own capture (per item × per mount)"
    );
    assert_ne!(
        gamma_fill, alpha_fill,
        "distinct items capture distinct nodes"
    );
}

#[test]
fn composed_item_branch_fill_ref_pulls_per_item_per_mount_through_the_composed_apply() {
    // The branch-in-item leg's fill-ref receiver on a COMPOSED list body
    // (ADR-0068, M54 — the M53 report's "Remaining gaps / risks" first
    // bullet: "A `ref` in a branch-in-item leg's branch-fill on a COMPOSED
    // list body keeps the precise denial — the receiver rides the DIRECT
    // item replay's branch arm ... a composed list body's reconcile owns its
    // own apply fn ... so the pull's moment is the composed apply's flip arm
    // — a follow-up of its own"; and the CHANGELOG M53 entry's same line:
    // "the composed reconcile's own apply fn wires the pull in a follow-up").
    // The committed `item_branch_fill_ref_composed` unit — the same artifact
    // the parity gate byte-pins on both frontend legs — built on the mock
    // host. The For lives on the mounted then-leg of App's `Show when={on}`
    // (the M8 composed shape — a list-in-branch), so its reconcile is the
    // receiver-parameterized associated fn (no `self`); the per-item ×
    // per-mount ref store threads as a `&mut Vec` param, the keyed plan
    // mirrors it WITHOUT pulling (insert `None`, move repositions, remove
    // drops), and the shared `apply_item_f`'s flip arm pulls the capture per
    // item × per mount (the build moment) with the replay re-pulling per pass.
    let mut h = MockHost::new();
    let mut app = item_branch_fill_ref_composed::App::build(
        &mut h,
        item_branch_fill_ref_composed::AppProps::default(),
    );
    // Build: the first flush mounted App's Show (on=true) and ran the
    // composed For's reconcile over rows=["alpha","b"] — alpha (len > 1)
    // flipped the then leg (the Panel built + stored at index 0), b flipped
    // the else leg (the Badge built at index 1). The shared apply's flip arm
    // pulled the capture per item × per mount: alpha's ref slot holds its
    // Panel's body-fill node; b's ref slot stays None (the else leg carries
    // no Panel, no fill ref).
    assert_eq!(app.panel.len(), 2, "the then-leg store tracks both items");
    assert_eq!(app.badge.len(), 2, "the else-leg store tracks both items");
    let alpha_fill = app.panel[0]
        .as_ref()
        .expect("alpha's then leg mounted: the Panel built")
        .frag
        .branch(0)
        .expect("alpha's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f4_d0[0],
        Some(alpha_fill),
        "the composed apply's flip arm pulled the capture per item × per mount (alpha)"
    );
    assert!(
        app.panel[1].is_none(),
        "b's then slot stays empty (the flip owns the build, b flipped the else leg)"
    );
    assert_eq!(
        app.ref_mark_f4_d0[1], None,
        "b's ref slot stays None (the else leg carries no fill ref)"
    );
    // A keyed move: the LIS plan repositions the SAME instance (M13) and the
    // ref entry repositions with it — the capture rides the instance's own
    // fragment, so the pull address moves with the item (zero rebuilds).
    let creates = h.count_kind("Create");
    app.set_rows(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    let alpha_moved = app.panel[1]
        .as_ref()
        .expect("alpha repositioned to index 1")
        .frag
        .branch(0)
        .expect("alpha's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(alpha_moved, alpha_fill, "the SAME instance rode the move");
    assert_eq!(
        app.ref_mark_f4_d0[1],
        Some(alpha_fill),
        "the composed move mirror repositioned the ref entry with the item"
    );
    assert_eq!(
        app.ref_mark_f4_d0[0], None,
        "b's ref slot stays None after the move (b's then leg never mounted)"
    );
    // Remove + insert: the outgoing item's ref entry drops with the item,
    // and the fresh item's flip pulls its own capture (per item × per mount).
    app.set_rows(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        app.ref_mark_f4_d0[1],
        Some(alpha_fill),
        "alpha's ref entry survived the remove + insert (keyed identity)"
    );
    let gamma_fill = app.panel[0]
        .as_ref()
        .expect("gamma's then leg mounted")
        .frag
        .branch(0)
        .expect("gamma's Panel branch mounted")
        .slot_fill(0)
        .expect("the ref fill mounted")
        .hole(0);
    assert_eq!(
        app.ref_mark_f4_d0[0],
        Some(gamma_fill),
        "the fresh item's flip pulled its own capture (per item × per mount)"
    );
    assert_ne!(
        gamma_fill, alpha_fill,
        "distinct items capture distinct nodes"
    );
    // The composed-specific seam (the M8 list-in-branch shape): the For's
    // table hangs on the mounted then-leg of App's `Show when={on}`, so the
    // reconcile is the receiver-parameterized associated fn (no `self`) — the
    // per-item × per-mount ref store threaded as a `&mut Vec` param, the
    // shared `apply_item_f`'s flip arm pulling per item × per mount. The
    // direct M53 demo pins the same pull through the direct reconcile; this
    // composed demo pins it through the composed one. (The branch-unmount
    // drain of the leg ref store is a separate dispose-path gap — carried,
    // unchanged, see the M54 report's remaining-gaps.)
}

#[test]
fn item_branch_slot_mounts_its_fallback_per_item_per_mount() {
    // The branch-in-item slot outlet (ADR-0069, M55 — the slot-outlet
    // follow-up every milestone report since M10 named: M14 "Outlets inside
    // list-item BRANCHES stay denied … per-item × per-mount composition is
    // the follow-up"; M52/M53/M54 carried "Branch-in-item slot composition
    // keeps the sticky `LIG-E001` denial — the slot-outlet follow-up is its
    // own mechanism"). The committed `item_branch_slot` unit — the same
    // artifact the parity gate byte-pins on both frontend legs — built on
    // the mock host. A `<Slot>` outlet on the then leg of a `Show` inside a
    // keyed `For` body mounts its own fallback onto the leg's branch
    // fragment per item × per mount: the flip mounts the leg (mount_branch),
    // then mounts the fallback onto it (branch_mut().mount_slot) and applies
    // the fallback's item-bound binds; the per-item replay re-applies them
    // through slot_fallback_mut; a keyed move repositions the SAME item
    // (zero rebuilds, the fallback rides the leg fragment); remove + insert
    // drop the outgoing leg (its teardown recurses into the slot) and mount
    // the fresh item's own fallback.
    let mut h = MockHost::new();
    let mut app = item_branch_slot::App::build(&mut h, item_branch_slot::AppProps::default());
    // Build: alpha (len > 1) flipped the then leg (the slot fallback mounted
    // onto the leg's branch fragment, its text bound to "alpha"); b (len 1)
    // flipped the else leg (the `<i class="mini">b</i>`).
    let alpha_fb = app
        .frag
        .list_item(0, 0)
        .expect("alpha's item mounted")
        .branch(0)
        .expect("alpha's then leg mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback mounted")
        .hole(0);
    assert_eq!(
        h.text_of(alpha_fb),
        Some("alpha"),
        "the flip mounted the fallback and applied the item-bound bind (alpha)"
    );
    // b (len 1) flipped the else leg — a static `<i class="mini">short</i>`
    // (no slot outlet on the else leg, no item-bound bind; the static text
    // rides the template, so only the branch mount is asserted).
    assert!(
        app.frag
            .list_item(0, 1)
            .expect("b's item mounted")
            .branch(0)
            .is_some(),
        "b's else leg mounted (the flip owns the per-item × per-mount branch)"
    );
    // A keyed move: the LIS plan repositions the SAME item fragment (M13),
    // so the leg's branch fragment — and the slot fallback mounted on it —
    // rides the move (zero rebuilds).
    let creates = h.count_kind("Create");
    app.set_items(vec!["b".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    assert_eq!(
        h.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing (per-item identity survives reorders)"
    );
    let alpha_moved = app
        .frag
        .list_item(0, 1)
        .expect("alpha repositioned to index 1")
        .branch(0)
        .expect("alpha's then leg still mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback rode the move")
        .hole(0);
    assert_eq!(
        alpha_moved, alpha_fb,
        "the SAME fallback node rode the move"
    );
    // Remove + insert: the outgoing item's leg unmounts (its teardown
    // recurses into the slot — no new dispose site), and the fresh item's
    // flip mounts its own fallback.
    app.set_items(vec!["gamma".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut h);
    let alpha_kept = app
        .frag
        .list_item(0, 1)
        .expect("alpha survived the remove + insert")
        .branch(0)
        .expect("alpha's then leg still mounted")
        .slot_fallback(0)
        .expect("alpha's slot fallback survived (keyed identity)")
        .hole(0);
    assert_eq!(
        alpha_kept, alpha_fb,
        "alpha's fallback survived the remove + insert (keyed identity)"
    );
    let gamma_fb = app
        .frag
        .list_item(0, 0)
        .expect("gamma's item mounted")
        .branch(0)
        .expect("gamma's then leg mounted")
        .slot_fallback(0)
        .expect("gamma's slot fallback mounted")
        .hole(0);
    assert_eq!(
        h.text_of(gamma_fb),
        Some("gamma"),
        "the fresh item's flip mounted its own fallback (per item × per mount)"
    );
    assert_ne!(
        gamma_fb, alpha_fb,
        "distinct items mount distinct fallback nodes"
    );
}
