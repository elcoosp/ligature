import { For } from "solid-js";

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
