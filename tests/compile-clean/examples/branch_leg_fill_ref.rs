//! The branch-leg receiver of the parent-state channel, walked end to end
//! (ADR-0063 — the M48 report's carried bullet, quoted: "Refs on per-mount
//! uses' branch-fills keep the precise denial (the pull walk has no
//! receiver for an `Option`/item-slot instance; a real per-item parent-state
//! protocol stays unstarted)"): the committed `branch_leg_fill_ref` unit —
//! the same artifact the parity gate byte-pins on both frontend legs — built
//! on the mock host. The use sits ON a branch leg (per-mount identity,
//! M10/M18) and its branch-outlet fill carries `ref={mark}` / `ref="mark"`:
//! the pull rides the parent's OWN two moments — the mounting arm's leg walk,
//! guarded on the `Option` instance field (the M25 capture discipline: the
//! pull runs after the child's build, whose build-time branch mount already
//! ran the registered callback), and the delivery arm's guarded re-pull after
//! each flush. The callback stays state-free (ADR-0024 §4); the mirror dies
//! with the fill (ADR-0062). An App-driven branch cycle re-pulls AT MOUNT; a
//! child-driven cycle leaves the field stale until the next delivery's
//! re-pull (the ADR-0062 staleness discipline, per mount). The per-item
//! shapes — a list body, a branch-in-item leg, a deeper item subtree — keep
//! their own precise denial (fail-closed — the M2 rule).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_leg_fill_ref
//! ```

use compile_clean::branch_leg_fill_ref;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the Show branch mounted in the initial flush: the mounting
    //    arm built the per-mount child, the child's build-time branch mount
    //    invoked the registered callback (skeleton + capture recorded), and
    //    the leg walk's pull — guarded on the `Option` instance — resolved
    //    the mirror into `ref_mark`.
    let mut app =
        branch_leg_fill_ref::App::build(&mut host, branch_leg_fill_ref::AppProps::default());
    let inst = app
        .panel
        .as_ref()
        .expect("the per-mount child built at build");
    let branch = inst.frag.branch(0).expect("the child's branch mounted");
    let fill = branch.slot_fill(0).expect("the ref fill mounted");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the mounting arm's pull landed the captured node in the parent's field"
    );
    println!(
        "mount: the mounting arm built the per-mount child, the callback \
         recorded the fill hole on the fill fragment, and the leg walk's \
         pull — guarded on the Option instance — resolved it into ref_mark"
    );

    // 2. Re-delivery — a parent state change delivers a new text bind; the
    //    delivery arm re-applies the value AND re-pulls the capture through
    //    the guarded instance. The skeleton survives (zero rebuilds).
    let creates = host.count_kind("Create");
    app.set_tag("tally".into());
    lig_runtime::flush(&mut app, &mut host);
    let inst = app.panel.as_ref().expect("the child survives the delivery");
    let branch = inst.frag.branch(0).expect("the branch still mounted");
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
        "re-delivery: the value crossed the props channel and the delivery \
         arm's guarded re-pull resolved the capture (0 rebuilds, same node)"
    );

    // 3. App-driven branch cycle — the leg unmounts the per-mount child and
    //    rebuilds it on the flip: the fresh instance's callback records the
    //    fresh capture and the leg walk's pull lands it AT MOUNT (no
    //    delivery needed).
    let creates = host.count_kind("Create");
    let destroys = host.count_kind("Destroy");
    app.set_on(false);
    lig_runtime::flush(&mut app, &mut host);
    assert!(
        app.panel.is_none(),
        "the per-mount child unmounted with its leg"
    );
    let destroyed = host.count_kind("Destroy") - destroys;
    assert!(destroyed > 0, "the leg tore the child and its fill down");
    app.set_on(true);
    lig_runtime::flush(&mut app, &mut host);
    let inst = app.panel.as_ref().expect("the per-mount child remounted");
    let branch = inst.frag.branch(0).expect("the child's branch remounted");
    let fresh = branch.slot_fill(0).expect("the ref fill remounted").hole(0);
    assert_eq!(
        app.ref_mark, fresh,
        "the mounting arm's pull landed the fresh capture at mount"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        destroyed,
        "the remount rebuilt exactly the surface the unmount destroyed"
    );
    println!(
        "app-driven cycle: the leg rebuilt the child and the leg walk's \
         pull landed the fresh capture at mount"
    );

    // 4. Child-driven branch cycle — the flip tears the fill (and its mirror)
    //    down with the child's branch, the remount's callback records the
    //    FRESH hole's node, and the parent's field lands on it at the
    //    outlet's next delivery: stale until the parent's own code re-pulls.
    let inst = app.panel.as_mut().expect("child alive before the flip");
    inst.set_on(false);
    lig_runtime::flush(inst, &mut host);
    let inst = app.panel.as_ref().expect("child survives its own flip");
    assert!(
        !inst.frag.branch_is(0),
        "the child's branch unmounted (the fill and its mirror went with it)"
    );
    let inst = app.panel.as_mut().expect("child alive after the flip");
    inst.set_on(true);
    lig_runtime::flush(inst, &mut host);
    let inst = app.panel.as_ref().expect("child alive after the flip");
    let branch = inst.frag.branch(0).expect("the branch remounted");
    let fresh = branch.slot_fill(0).expect("the ref fill remounted").hole(0);
    assert_ne!(
        app.ref_mark, fresh,
        "stale until the parent's own pull — the callback cannot write parent state"
    );
    app.set_tag("fresh".into());
    lig_runtime::flush(&mut app, &mut host);
    let inst = app.panel.as_ref().expect("child alive after the delivery");
    let branch = inst.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fresh fill");
    assert_eq!(
        app.ref_mark,
        fill.hole(0),
        "the next delivery's re-pull landed the fresh node in the parent's field"
    );
    println!(
        "child-driven cycle: the remount re-recorded the capture on the \
         fresh skeleton; the next delivery's re-pull landed it — ref_mark \
         names the fresh node"
    );

    // 5. The direct-use twin rode the whole story untouched — its unfilled
    //    outlet keeps its own fallback (the M29 fill-first discipline,
    //    byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
