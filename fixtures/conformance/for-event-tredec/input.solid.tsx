import { For } from "solid-js";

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
