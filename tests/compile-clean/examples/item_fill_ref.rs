//! The item-slot receiver of the parent-state channel, walked end to end
//! (ADR-0064 — the M49 report's carried bullet, quoted: "The item-slot half
//! of the protocol (refs in a list-body use's branch-fill, a branch-in-item
//! leg's, or a deeper item subtree's) keeps the precise denial — the
//! per-item parent-state protocol stays unstarted"): the committed
//! `item_fill_ref` unit — the same artifact the parity gate byte-pins on
//! both frontend legs — built on the mock host. The use IS the list body
//! (the M13 per-item instance store) and its branch-outlet fill carries
//! `ref={mark}` / `ref="mark"`: the M13 store gains its ref contract — a
//! per-item `Vec<Option<NodeId>>` the reconcile's mirrors keep in lockstep
//! with the instance store (insert sizes the slot and pulls through the
//! fresh instance's fill container, move repositions with the LIS-stable
//! instance, remove drops the entry with the item) and the replay re-pulls
//! per reconcile. The callback stays state-free (ADR-0024 §4); a
//! child-driven branch cycle leaves the item's field stale until the next
//! reconcile's re-pull lands the fresh node (the ADR-0062 staleness
//! discipline, per item). The deeper per-item shapes — a branch-in-item
//! leg, a deeper item subtree — keep their own precise denial (fail-closed
//! — one mechanism per milestone, the M27→M28→M30 recipe).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example item_fill_ref
//! ```

use compile_clean::item_fill_ref;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush ran the reconcile: alpha/beta mounted per
    //    item, each child's build-time branch mount invoked the registered
    //    callback (skeleton + capture recorded), and the insert arm's pull —
    //    guarded on the fresh instance — resolved the mirror into the item's
    //    ref slot.
    let mut app = item_fill_ref::App::build(&mut host, item_fill_ref::AppProps::default());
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
    assert_ne!(alpha_fill, beta_fill, "distinct instances, distinct holes");
    println!(
        "mount: the reconcile inserted both items, each child's build-time \
         branch mount ran the registered callback, and the insert arm's \
         pull — guarded on the fresh instance — landed each capture in \
         ref_mark_f1_d0[i]"
    );

    // 2. Keyed move — the LIS plan repositions the SAME instances (M13) and
    //    the ref entries reposition with them: the capture rides the
    //    instance's own fragment, zero rebuilds.
    let creates = host.count_kind("Create");
    app.set_rows(vec!["beta".into(), "alpha".into()]);
    lig_runtime::flush(&mut app, &mut host);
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
        host.count_kind("Create"),
        creates,
        "a keyed move rebuilds nothing"
    );
    println!(
        "move: the keyed plan repositioned the instances and the ref \
         entries moved with them — ref_mark_f1_d0[0] still names beta's \
         fill hole (0 rebuilds)"
    );

    // 3. Remove + insert — alpha (now at index 1) tears down with its ref
    //    entry; gamma's insert sizes the slot and pulls the fresh capture.
    let stale_alpha = app.ref_mark_f1_d0[1];
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut host);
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
    println!(
        "remove + insert: alpha's teardown dropped its ref entry with the \
         item, gamma's insert pulled its own capture — the ref store stays \
         in lockstep with the instance store"
    );

    // 4. Child-driven branch cycle, per item — beta's flip tears the fill
    //    (and its mirror) down with the child's branch; the remount's
    //    callback re-records the fresh hole; the item's field is stale until
    //    the next reconcile's replay re-pull lands it.
    let inst = app.panel[0].as_mut().expect("beta alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut host);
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
    lig_runtime::flush(inst, &mut host);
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
    app.set_rows(vec!["beta".into(), "gamma".into()]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        app.ref_mark_f1_d0[0],
        Some(fresh),
        "the replay's re-pull landed the fresh node in the item's field"
    );
    println!(
        "child-driven cycle: the remount re-recorded the capture on the \
         fresh skeleton; the next reconcile's replay re-pull landed it — \
         ref_mark_f1_d0[0] names the fresh node"
    );
}
