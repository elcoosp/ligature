import { Show } from "solid-js";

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
  const [tag, setTag] = createSignal("in");
  const [on, setOn] = createSignal(true);
  let mark;
  return (
    <div>
      <Show when={on()}>
        <Panel body={<b ref={mark}>{tag()}</b>} />
      </Show>
      <Panel />
    </div>
  );
}
