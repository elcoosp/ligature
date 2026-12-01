import { For, Show } from "solid-js";

export function App() {
  const [items, setItems] = createSignal(["alpha", "b"]);
  return (
    <ul>
      <For each={items()} key={(n) => n}>
        {(n) => (
          <Show when={n.length > 1} fallback={<i class="mini">short</i>}>
            <Slot name="row"><i class="row">{n}</i></Slot>
          </Show>
        )}
      </For>
    </ul>
  );
}
