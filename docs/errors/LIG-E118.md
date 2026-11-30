# LIG-E118 — Event handler beyond the list item body

Status: deny (M1; narrowed by M15, by M17, by M18, by M27, by M28, by M30, then by M36, then by M37, then by M38, then by M39, then by M41, then by M42, then by M43, then by M44, then by M45, then by M46)

## message
Event handler beyond the list item body, its branch legs, and tredecuply-nested list bodies

## explanation
Per-item dispatch for events DIRECTLY on a `For`/`v-for` body is the M15
surface: the handler attaches per fresh item, and dispatch goes through the
index-addressed fire fn with the item/index substituted. Since M17 that
extends to COMPOSED bodies whose owner hangs on a branch, and since M18 to
composed bodies inside slot CONTENT — a `For`/`v-for` inside a fill or a
fallback admits its own direct handler too: the composed reconcile's insert
arms attach through the receiver, and the fire fns address items through
the source, so the composition is invisible to dispatch (M17's documented
"branch- or slot-owned" contract, completed on the content leg). Since M27
the zone narrows once more: events on the DIRECT branch legs of a list item
body admit (per-item × per-mount composition — the branch mounts per item
inside the per-item replay, the leg's handler attaches at the mount, and
dispatch rides the same index-addressed fire fns; an else leg adds a
per-item leg tracker mirrored by the keyed plan ops). Since M28 the zone
narrows a fifth time: events on the body's DIRECT nested list bodies admit
(per-item × per-item composition — the inner list mounts per outer item
inside the replay, the inner reconcile addresses the ITEM fragment's own
list table so the per-item-square state is the fragment-per-item itself,
the inner handler attaches per fresh inner item, and dispatch rides the
index-PAIR-addressed fire fns: outer index, inner index). Since M30 the
zone narrows a sixth time: events on the nested bodies' DIRECT nested list
bodies admit (per-item³ composition — the L3 list mounts per inner item
inside the inner replay, the cube reconcile addresses the INNER ITEM
fragment's own list table so the per-item-cube state is the
fragment-per-item itself, the L3 handler attaches per fresh inner-inner
item, and dispatch rides the index-TRIPLE-addressed fire fns: outer index,
inner index, inner-inner index). What stays denied is everything BEYOND
that surface — events inside the legs' own branches and subtrees, events
inside the nested bodies' own branches, and events inside quadruply-nested
lists. The remainder needs composition the cube replay cannot reach
(per-item⁵ and the state-reading fan-out are carried boundaries, not
codegen flags). Since M36 the zone narrows a seventh time: events on the
doubly-nested bodies' DIRECT nested list bodies admit (per-item⁴
composition — the L4 list mounts per cube item inside the cube replay, the
L4 reconcile addresses the CUBE ITEM fragment's own list table so the
per-item-quad state is the fragment-per-item itself, the L4 handler
attaches per fresh inner-inner-inner item, and dispatch rides the
index-QUAD-addressed fire fns: outer index, inner index, cube index,
inner-inner-inner index). Since M37 the zone narrows an eighth time: events
on the quadruply-nested bodies' DIRECT nested list bodies admit (per-item⁵
composition — the L5 list mounts per quad item inside the quad replay, the
L5 reconcile addresses the QUAD ITEM fragment's own list table so the
per-item-penta state is the fragment-per-item itself, the L5 handler
attaches per fresh inner-inner-inner-inner item, and dispatch rides the
index-QUINT-addressed fire fns: outer index, inner index, cube index, quad
index, inner-inner-inner-inner index). Since M38 the zone narrows a ninth
time: events on the quintuply-nested bodies' DIRECT nested list bodies
admit (per-item⁶ composition — the L6 list mounts per penta item inside
the penta replay, the L6 reconcile addresses the PENTA ITEM fragment's own
list table so the per-item-hexa state is the fragment-per-item itself, the
L6 handler attaches per fresh inner-inner-inner-inner-inner item, and
dispatch rides the index-HEXA-addressed fire fns: outer index, inner
index, cube index, quad index, penta index,
inner-inner-inner-inner-inner index). Since M39 the zone narrows a tenth
time: events on the sextuply-nested bodies' DIRECT nested list bodies
admit (per-item⁷ composition — the L7 list mounts per hexa item inside
the hexa replay, the L7 reconcile addresses the HEXA ITEM fragment's own
list table so the per-item-hepta state is the fragment-per-item itself,
the L7 handler attaches per fresh inner-inner-inner-inner-inner-inner
item, and dispatch rides the index-HEPTA-addressed fire fns: outer index,
inner index, cube index, quad index, penta index, hexa index,
inner-inner-inner-inner-inner-inner index). Since M41 the zone narrows an
eleventh time: events on the septuply-nested bodies' DIRECT nested list
bodies admit (per-item⁸ composition — the L8 list mounts per hepta item
inside the hepta replay, the L8 reconcile addresses the HEPTA ITEM
fragment's own list table so the per-item-octo state is the
fragment-per-item itself, the L8 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner item, and dispatch rides the
index-OCT-addressed fire fns: outer index, inner index, cube index, quad
index, penta index, hexa index, hepta index,
inner-inner-inner-inner-inner-inner-inner index). Since M42 the zone narrows a
twelfth time: events on the octuply-nested bodies' DIRECT nested list
bodies admit (per-item⁹ composition — the L9 list mounts per octo item
inside the octo replay, the L9 reconcile addresses the OCTO ITEM
fragment's own list table so the per-item-nono state is the
fragment-per-item itself, the L9 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner-inner item, and dispatch rides the
index-NON-addressed fire fns: outer index, inner index, cube index, quad
index, penta index, hexa index, hepta index, octo index,
inner-inner-inner-inner-inner-inner-inner-inner index). Since M43 the zone
narrows a thirteenth time: events on the nonuply-nested bodies' DIRECT
nested list bodies admit (per-item¹⁰ composition — the L10 list mounts per
nono item inside the nono replay, the L10 reconcile addresses the NONO ITEM
fragment's own list table so the per-item-dec state is the
fragment-per-item itself, the L10 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner-inner-inner item, and dispatch
rides the index-DEC-addressed fire fns: outer index, inner index, cube
index, quad index, penta index, hexa index, hepta index, octo index, nono
index, inner-inner-inner-inner-inner-inner-inner-inner-inner index). Since
M44 the zone narrows a fourteenth time: events on the decuply-nested
bodies' DIRECT nested list bodies admit (per-item¹¹ composition — the L11
list mounts per dec item inside the dec replay, the L11 reconcile addresses
the DEC ITEM fragment's own list table so the per-item-undec state is the
fragment-per-item itself, the L11 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, and
dispatch rides the index-UNDEC-addressed fire fns: outer index, inner
index, cube index, quad index, penta index, hexa index, hepta index, octo
index, nono index, dec index,
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner index). Since
M45 the zone narrows a fifteenth time: events on the undecuply-nested
bodies' DIRECT nested list bodies admit (per-item¹² composition — the L12
list mounts per undec item inside the undec replay, the L12 reconcile
addresses the UNDEC ITEM fragment's own list table so the per-item-dodec
state is the fragment-per-item itself, the L12 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item,
and dispatch rides the index-DODEC-addressed fire fns: outer index, inner
index, cube index, quad index, penta index, hexa index, hepta index, octo
index, nono index, dec index, undec index,
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner index).
Since M46 the zone narrows a sixteenth time: events on the dodecuply-nested
bodies' DIRECT nested list bodies admit (per-item¹³ composition — the L13
list mounts per dodec item inside the dodec replay, the L13 reconcile
addresses the DODEC ITEM fragment's own list table so the per-item-tredec
state is the fragment-per-item itself, the L13 handler attaches per fresh
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
item, and dispatch rides the index-TREDEC-addressed fire fns: outer index,
inner index, cube index, quad index, penta index, hexa index, hepta index,
octo index, nono index, dec index, undec index, dodec index,
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
index). What stays denied is everything BEYOND that surface — events
inside the legs' own branches and subtrees, events inside the nested
bodies' own branches, and events inside tredecuply-nested lists. The
remainder needs composition the dodec replay cannot reach (per-item¹⁴ and
the state-reading fan-out are carried boundaries, not codegen flags).

## suggestion
Hoist the handler to the list body level (direct, branch-composed, or
content-composed — all admit), onto a direct branch leg of the item body
(admitted since M27), onto a nested list body one level down (admitted
since M28), onto a doubly-nested list body two levels down (admitted since
M30), onto a triply-nested list body three levels down (admitted since
M36), onto a quadruply-nested list body four levels down (admitted since
M37), onto a quintuply-nested list body five levels down (admitted since
M38), onto a sextuply-nested list body six levels down (admitted since
M39), onto a septuply-nested list body seven levels down (admitted since
M41), onto an octuply-nested list body eight levels down (admitted since
M42), onto a nonuply-nested list body nine levels down (admitted since
M43), onto a decuply-nested list body ten levels down (admitted since
M44), onto an undecuply-nested list body eleven levels down (admitted
since M45), onto a dodecuply-nested list body twelve levels down (admitted
since M46), or extract the row into a keyed component (M13 per-item
instance identity carries the handler per item).
