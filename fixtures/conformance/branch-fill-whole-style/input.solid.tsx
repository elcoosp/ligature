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
  const [theme, setTheme] = createSignal("color: crimson");
  return (
    <div>
      <Panel header={<b style={theme()}>tally</b>} />
      <Panel />
    </div>
  );
}
