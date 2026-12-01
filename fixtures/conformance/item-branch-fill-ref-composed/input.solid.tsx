import { Show, For } from "solid-js";

export function App() {
  let mark;
  const [on, setOn] = createSignal(true);
  const [rows, setRows] = createSignal(["alpha", "b"]);
  return (
    <Show when={on()}>
      <ul>
        <For each={rows()} key={(n) => n}>
          {(n) => (
            <Show when={n.length > 1} fallback={<Badge label={n} />}>
              <Panel body={<b ref={mark}>hit</b>} />
            </Show>
          )}
        </For>
      </ul>
    </Show>
  );
}

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="body"><em>fallback</em></Slot>
      </section>
    </Show>
  );
}

export function Badge({ label }) {
  return <i class="mini">{label}</i>;
}
