import { For } from "solid-js";

export function Cube() {
  const [groups, setGroups] = createSignal([[["alpha", "beta"]]]);
  const [picked, setPicked] = createSignal("");
  return (
    <For each={groups()} key={(g) => g.length}>
      {(g) => (
        <ul>
          <For each={g} key={(s) => s.length}>
            {(s) => (
              <li>
                <For each={s} key={(n) => n}>
                  {(n) => <span onClick={() => setPicked(n)}>{n}</span>}
                </For>
              </li>
            )}
          </For>
        </ul>
      )}
    </For>
  );
}
