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
  const [rich, setRich] = createSignal("<b>bold</b>");
  return (
    <div>
      <Panel body={<span innerHTML={rich()} />} />
      <Panel />
    </div>
  );
}
