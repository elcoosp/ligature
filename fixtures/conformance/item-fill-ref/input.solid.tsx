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
  const [rows, setRows] = createSignal(["alpha", "beta"]);
  return (
    <main>
      <For each={rows()} key={(row) => row}>
        {(row) => <Panel body={<b ref={mark}>hit</b>} />}
      </For>
    </main>
  );
}
