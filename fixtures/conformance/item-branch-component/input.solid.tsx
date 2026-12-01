import { For, Show } from "solid-js";

export function App() {
  const [items, setItems] = createSignal(["alpha", "b"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1} fallback={<Badge label={n} />}>
            <Panel label={n} />
          </Show>
        )}
      </For>
    </ul>
  );
}

export function Panel({ label }) {
  return <b class="tag">{label}</b>;
}

export function Badge({ label }) {
  return <i class="mini">{label}</i>;
}
