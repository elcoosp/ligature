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
  const [cls, setCls] = createSignal("hot");
  return (
    <div>
      <Panel header={<b class={cls()}>tally</b>} />
      <Panel />
    </div>
  );
}
