import { For } from "solid-js";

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
