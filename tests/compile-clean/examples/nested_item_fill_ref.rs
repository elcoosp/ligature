//! The nested item-slot receiver of the parent-state channel, walked end to
//! end (ADR-0065 — the M50 report's carried bullet, quoted: "The deeper
//! per-item shapes keep the precise denial (the branch-in-item leg's
//! receiver and the nested item subtree's — one mechanism per milestone; the
//! frontends already deny the branch-in-item leg's component uses)"): the
//! committed `nested_item_fill_ref` unit — the same artifact the parity gate
//! byte-pins on both frontend legs — built on the mock host. The use IS a
//! NESTED list's body (the M28 inner replay's shape) and its branch-outlet
//! fill carries `ref={mark}` / `ref="mark"`: the squared M13 store —
//! `Vec<Vec<Option<Child>>>`, outer index × inner index — gains the ref
//! contract, a per-use `Vec<Vec<Option<NodeId>>>` the OUTER reconcile's plan
//! ops mirror on the outer dimension and the INNER reconcile mirrors on the
//! inner dimension through the per-outer-item slices it takes as params (the
//! M27 leg-tracker plumbing). The callback stays state-free (ADR-0024 §4);
//! a child-driven branch cycle leaves the item's field stale until the next
//! reconcile's inner replay re-pull lands the fresh node (the ADR-0062
//! staleness discipline, per item × per item). The remaining deeper per-item
//! shapes — a branch-in-item leg, a cube-deeper item subtree — keep their
//! own precise denial (fail-closed — one mechanism per milestone, the
//! M27→M28→M30 recipe).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example nested_item_fill_ref
//! ```

use compile_clean::nested_item_fill_ref;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the first flush ran the OUTER reconcile (rows = [len-2,
    //    len-1]), and each outer item's replay ran the INNER reconcile: the
    //    insert arms built + stored the per-item² instances and pulled each
    //    fresh instance's capture through its fill container (the build's
    //    branch mount invoked the registered callback, skeleton + capture
    //    recorded).
    let mut app =
        nested_item_fill_ref::App::build(&mut host, nested_item_fill_ref::AppProps::default());
    println!("== build: rows = [[alpha, beta], [gamma]] ==");
    assert_eq!(app.panel.len(), 2, "two outer rows mounted at build");
    assert_eq!(app.panel[0].len(), 2, "alpha/beta mounted per inner item");
    assert_eq!(app.panel[1].len(), 1, "gamma mounted per inner item");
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
    println!(
        "   ref_mark[0][0] = {:?} (alpha's fill hole)",
        app.ref_mark_f2_d0[0][0]
    );
    println!(
        "   ref_mark[1][0] = {:?} (gamma's fill hole)",
        app.ref_mark_f2_d0[1][0]
    );

    // 2. Inner keyed move — the inner LIS plan repositions the SAME
    //    instances; the ref entries ride the instance's own fragment, so the
    //    pull address moves with the item. Zero rebuilds.
    println!("== inner keyed move: [[beta, alpha], [gamma]] ==");
    let creates = host.count_kind("Create");
    app.set_rows(vec![
        vec!["beta".into(), "alpha".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut host);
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
        host.count_kind("Create"),
        creates,
        "an inner keyed move rebuilds nothing"
    );
    println!(
        "   ref_mark[0][0] = {:?} (beta, repositioned)",
        app.ref_mark_f2_d0[0][0]
    );

    // 3. Remove + insert (inner) — alpha tears down with its ref entry;
    //    delta's insert sizes the slot and pulls the fresh capture.
    println!("== inner remove + insert: [[beta, delta], [gamma]] ==");
    app.set_rows(vec![
        vec!["beta".into(), "delta".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut host);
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
    println!(
        "   ref_mark[0][1] = {:?} (delta, fresh capture)",
        app.ref_mark_f2_d0[0][1]
    );

    // 4. Child-driven branch cycle (per item × per item) — beta's flip
    //    tears the fill (and its mirror) down with the child's branch; the
    //    remount re-records the fresh hole; the parent's field holds the
    //    STALE node until the parent's own pull runs.
    println!("== child-driven cycle: beta flips off/on ==");
    let inst = app.panel[0][0]
        .as_mut()
        .expect("beta alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut host);
    println!("   beta's branch unmounted; ref_mark[0][0] holds the stale node");
    let inst = app.panel[0][0].as_mut().expect("beta alive after the flip");
    inst.set_on(true);
    lig_runtime::flush(inst, &mut host);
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
    println!("   fresh hole {fresh:?} != stale field (fail-closed staleness)");

    // 5. The next reconcile — the inner replay's re-pull lands the fresh
    //    node (zero structural ops, zero rebuilds).
    println!("== next reconcile: the inner replay's re-pull ==");
    let creates = host.count_kind("Create");
    app.set_rows(vec![
        vec!["beta".into(), "delta".into()],
        vec!["gamma".into()],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        app.ref_mark_f2_d0[0][0],
        Some(fresh),
        "the inner replay's re-pull landed the fresh node"
    );
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "the re-pull is a pure read"
    );
    println!(
        "   ref_mark[0][0] = {:?} (fresh, landed by the re-pull)",
        app.ref_mark_f2_d0[0][0]
    );

    // 6. Outer keyed move — the outer plan repositions the inner Vecs WHOLE
    //    (the outer dimension of the squared store): the instances and their
    //    ref entries ride, zero rebuilds.
    println!("== outer keyed move: [[gamma], [beta, delta]] ==");
    let creates = host.count_kind("Create");
    let row0 = app.ref_mark_f2_d0[0].clone();
    let row1 = app.ref_mark_f2_d0[1].clone();
    app.set_rows(vec![
        vec!["gamma".into()],
        vec!["beta".into(), "delta".into()],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(
        app.ref_mark_f2_d0[0], row1,
        "the inner ref vecs ride with the rows"
    );
    assert_eq!(
        app.ref_mark_f2_d0[1], row0,
        "every inner entry stays in its row"
    );
    assert_eq!(
        host.count_kind("Create"),
        creates,
        "an outer keyed move rebuilds nothing"
    );
    println!("   ref_mark rows swapped whole: {row0:?} / {row1:?}");

    println!("\nThe nested item-slot receiver holds end to end: the squared store and the");
    println!("per-use ref fields stayed in lockstep through inner moves, removes, inserts,");
    println!("outer moves, and the child-driven staleness window.");
}
