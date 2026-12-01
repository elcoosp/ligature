import { For } from "solid-js";

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body">
          <em>fallback</em>
        </Slot>
      </section>
    </Show>
  );
}

export function App() {
  let mark;
  const [rows, setRows] = createSignal([["alpha", "beta"], ["gamma"]]);
  return (
    <main>
      <For each={rows()} key={(g) => g.length}>
        {(g) => (
          <ul>
            <For each={g} key={(n) => n}>
              {(n) => <Panel body={<b ref={mark}>hit</b>} />}
            </For>
          </ul>
        )}
      </For>
    </main>
  );
}
