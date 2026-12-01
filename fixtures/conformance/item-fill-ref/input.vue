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

const rows = ref(["alpha", "beta"]);

let mark;
</script>

<template>
  <main>
    <Panel v-for="row in rows" :key="row">
      <template #body>
        <b ref="mark">hit</b>
      </template>
    </Panel>
  </main>
</template>
