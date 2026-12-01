<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Panel" });

const on = ref(true);
</script>

<template>
  <section v-if="on">
    <slot name="body">
      <em>fallback</em>
    </slot>
  </section>
</template>
<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const rows = ref([["alpha", "beta"], ["gamma"]]);

let mark;
</script>

<template>
  <main>
    <ul v-for="g in rows" :key="g.length">
      <Panel v-for="n in g" :key="n">
        <template #body>
          <b ref="mark">hit</b>
        </template>
      </Panel>
    </ul>
  </main>
</template>
