//! Tredec-list events, walked end to end (M46 — the per-item¹³ zone of the
//! E118 discipline): the committed `for_event_tredec` unit — the same artifact
//! the parity gate byte-pins on both frontend legs — built on the mock
//! host. A keyed `For` inside a DODECUPLY-NESTED keyed For body mounts PER
//! DODEC ITEM (the L13 reconcile addresses the dodec item fragment's own list
//! table — the per-item-tredec state is the fragment-per-item itself: one
//! outer index, one inner index, one cube index, one quad index, one penta
//! index, one hexa index, one hepta index, one octo index, one nono index,
//! one dec index, one undec index, one dodec index, one
//! inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
//! index), the L13 binds apply with all thirteen items
//! substituted, each L13 handler attaches per fresh
//! inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, and
//! dispatch rides the index-TREDEC-addressed fire fn. Pre-M46 the shape
//! denied with `LIG-E118` at the handler's own span (fail-closed —
//! per-item¹³ was the depth lineage's next level, one level per mechanism
//! milestone).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example for_event_tredec
//! ```

use compile_clean::for_event_tredec;
use lig_runtime::EvData;
use mock_host::{Commit, MockHost};

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the initial flush runs the outer keyed reconcile: one group
    //    mounts, the per-item replay calls the inner reconcile on the ITEM's
    //    own fragment, the inner replay calls the L3 reconcile on the INNER
    //    ITEM's own fragment, the cube replay calls the L4 reconcile on the
    //    CUBE ITEM's own fragment, the quad replay calls the L5 reconcile on
    //    the QUAD ITEM's own fragment, the penta replay calls the L6
    //    reconcile on the PENTA ITEM's own fragment, the hexa replay calls
    //    the L7 reconcile on the HEXA ITEM's own fragment, the hepta replay
    //    calls the L8 reconcile on the HEPTA ITEM's own fragment, the octo
    //    replay calls the L9 reconcile on the OCTO ITEM's own fragment, the
    //    nono replay calls the L10 reconcile on the NONO ITEM's own
    //    fragment, the dec replay calls the L11 reconcile on the NONO ITEM's
    //    own fragment, and the undec replay calls the L12 reconcile on the
    //    DEC ITEM's own fragment — alpha and beta mount as underline
    //    elements,
    //    each with its handler attached exactly once.
    let mut app = for_event_tredec::generated::Tredec::build(
        &mut host,
        for_event_tredec::generated::TredecProps::default(),
    );
    let outer = app.frag.list_item(0, 0).expect("the outer item mounted");
    let li = outer.list_item(0, 0).expect("the li item mounted");
    let div = li.list_item(0, 0).expect("the div item mounted");
    let p = div.list_item(0, 0).expect("the p item mounted");
    let section = p.list_item(0, 0).expect("the section item mounted");
    let span = section.list_item(0, 0).expect("the span item mounted");
    let bold = span.list_item(0, 0).expect("the b item mounted");
    let ital = bold.list_item(0, 0).expect("the i item mounted");
    let em = ital.list_item(0, 0).expect("the em item mounted");
    let u10 = em.list_item(0, 0).expect("the u item mounted");
    let u11 = u10.list_item(0, 0).expect("the underline item mounted");
    let u12 = u11.list_item(0, 0).expect("the L12 item mounted");
    assert_eq!(
        u12.list_len(0),
        2,
        "alpha/beta mounted on the L12 item fragment's own table"
    );
    let attaches = host
        .commits
        .iter()
        .filter(|c| matches!(c, Commit::Attach { .. }))
        .count();
    assert_eq!(
        attaches, 2,
        "one attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item"
    );
    println!(
        "mount: one group → one outer item → one li → one div → one p → one section → one span \
         → one b → one i → one em → one u → one underline → one L12 item → its own L13 table (alpha, beta), 2 \
         attaches (one per underline)"
    );

    // 2. Dispatch — the L13 fire fn addresses the LIVE tredec through all
    //    thirteen sources: the outer re-evaluated through `self`, the inner
    //    through the live outer item, the L3 through the live inner item,
    //    the L4 through the live cube item, the L5 through the live quad
    //    item, the L6 through the live penta item, the L7 through the live
    //    hexa item, the L8 through the live hepta item, the L9 through the
    //    live octo item, the L10 through the live nono item, the L11
    //    through the live dec item, and the L12 through the live undec
    //    item. A stale index at ANY level returns as a
    //    no-op, never a panic.
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(
        app.picked, "beta",
        "the tredec (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1) dispatched beta"
    );
    app.fire_f13_d0(
        &mut host,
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
        app.picked, "alpha",
        "the tredec (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) dispatched alpha"
    );
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale outer index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale inner index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale cube index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale quad index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale penta index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale hexa index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale hepta index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale octo index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale nono index is a no-op");
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "alpha", "a stale dec index is a no-op");
    println!(
        "dispatch: fire_f13(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1) → beta, fire_f13(0, 0, 0, 0, 0, \
         0, 0, 0, 0, 0, 0, 0, 0) → alpha, stale tredecs → no-op"
    );

    // 3. Tredec fan-out — a fresh outer item mounts its own inner list, its
    //    li, the li's L3 table, the div's L4 table, the p's L5 table, the
    //    section's L6 table, the span's L7 table, the b's L8 table, the i's
    //    L9 table, the em's L10 table, the u's L11 table, and the
    //    underline's L12 table with its own attach record (one reaction,
    //    N×M×K×J×L×I×H×G×F×E×D live items — the M14 flush-scope discipline
    //    to the thirteenth power); the L12 handler dispatches the live dodec
    //    through the same fire fn.
    app.set_groups(vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["alpha".into(), "beta".into()],
        ]]]]]]]]]]],
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec!["gamma".into()],
        ]]]]]]]]]]],
    ]);
    lig_runtime::flush(&mut app, &mut host);
    let second = app
        .frag
        .list_item(0, 1)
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
    assert_eq!(
        second.list_len(0),
        1,
        "gamma mounted on the fresh L12 item fragment's own table"
    );
    app.fire_f13_d0(
        &mut host,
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
    assert_eq!(app.picked, "gamma", "the fresh tredec dispatched");
    println!(
        "fan-out: second group mounts per level, fire_f13(1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) → gamma"
    );

    // 4. Keyed L11 move + teardown — the L11 plan repositions the SAME
    //    fragments (LIS-stable: no remount), and the outer removal disposes
    //    every level with its item (the item teardown is recursive).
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
    lig_runtime::flush(&mut app, &mut host);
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
    app.set_groups(vec![]);
    lig_runtime::flush(&mut app, &mut host);
    assert_eq!(app.frag.list_len(0), 0, "the removal disposed every level");
    println!("move + teardown: beta repositioned 1 → 0 (same fragment), removal disposes all");

    // 5. Fresh remount — a new outer item re-mounts every level and
    //    re-attaches exactly once (never the disposed nodes), and dispatch
    //    rides the same index tredec.
    app.set_groups(vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        vec![vec![vec!["again".into()]]],
    ]]]]]]]]]]);
    lig_runtime::flush(&mut app, &mut host);
    app.fire_f13_d0(
        &mut host,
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
    println!(
        "remount: fresh L12 list mounts, fire_f13(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0) → again"
    );
}
