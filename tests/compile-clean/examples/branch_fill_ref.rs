//! The ref lift for branch-fill content, walked end to end (ADR-0062 — the
//! M47 report's carried gap, quoted: "Refs in branch-mount fills keep the
//! precise denial — the callback cannot capture parent refs (ADR-0024 §4);
//! the parent-state channel stays a real design, unstarted (carried,
//! unchanged)"): the committed `branch_fill_ref` unit — the same artifact the
//! parity gate byte-pins on both frontend legs — built on the mock host. A
//! `ref={mark}` / `ref="mark"` inside a branch-outlet fill compiles: the
//! callback records the mounted fill hole's node on the fill's own fragment
//! (`Fragment::capture_ref` — the record channel's die-with-the-fill
//! discipline, ADR-0054, pointed the other way: the captured NODE is the
//! data, and it travels child → parent), and the parent's own code pulls it
//! (`Fragment::captured_ref` through the child's fill container) at build
//! and again in the prop-pass arm after each delivery's flush. The callback
//! never touches parent state (ADR-0024 §4). A child-driven branch cycle
//! re-records the capture on the fresh skeleton; the parent's field lands on
//! the fresh node at the outlet's next delivery (the stale-until-recapture
//! boundary the ADR owns). Pre-M48 the shape denied with one precise reason
//! (fail-closed — the M2 rule).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_ref
//! ```

use compile_clean::branch_fill_ref;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invoked the registered
    //    callback: the skeleton mounted and the callback recorded the fill
    //    hole's node on the fill fragment. The parent's build-time pull
    //    (after the child's field initializer) resolved the mirror into
    //    `ref_mark` — the field the parent's effects read.
    let mut app = branch_fill_ref::App::build(&mut host, branch_fill_ref::AppProps::default());
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the ref fill mounted");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the build pull landed the captured node in the parent's field"
    );
    println!(
        "mount: the callback recorded the fill hole on the fill fragment; the \
         parent's build pull resolved it into ref_mark"
    );

    // 2. Re-delivery — a parent state change delivers a new text bind; the
    //    prop-pass arm re-applies the value AND re-pulls the capture. The
    //    skeleton survives (zero rebuilds) and the capture is unchanged.
    let creates = host.count_kind("Create");
    app.set_tag("tally".into());
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the delivery's re-pull keeps the field on the live hole"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        0,
        "a re-delivery rebuilds nothing"
    );
    println!(
        "re-delivery: the value crossed the props channel and the prop-pass \
         arm re-pulled the capture (0 rebuilds, same node)"
    );

    // 3. Child-driven branch cycle — the flip tears the fill (and its mirror)
    //    down with the branch, the remount's callback records the FRESH
    //    hole's node, and the parent's field lands on it at the outlet's
    //    next delivery: stale until the parent's own code re-pulls.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fresh = branch.slot_fill(0).expect("the ref fill remounted").hole(0);
    assert_ne!(
        app.ref_mark, fresh,
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    app.set_tag("fresh".into());
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fresh fill");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the next delivery's re-pull landed the fresh node in the parent's field"
    );
    println!(
        "branch cycle: the remount re-recorded the capture on the fresh \
         skeleton; the next delivery's prop-pass arm re-pulled it — \
         ref_mark names the fresh node"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback (the M29 fill-first discipline, byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
