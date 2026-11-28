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
  const [count, setCount] = createSignal(7);
  return (
    <div>
      <Panel header={<b data-count={count()}>tally</b>} />
      <Panel />
    </div>
  );
}
