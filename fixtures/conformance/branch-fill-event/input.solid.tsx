import { Show } from "solid-js";

export function Panel() {
  const [on, setOn] = createSignal(true);
  return (
    <Show when={on()}>
      <section>
        <Slot name="header">
          <em>fallback</em>
        </Slot>
      </section>
    </Show>
  );
}

export function App() {
  const [tag, setTag] = createSignal("x");
  return (
    <div>
      <Panel header={<b onClick={() => setTag("y")}>hit</b>} />
      <Panel />
    </div>
  );
}
