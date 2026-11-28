<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Panel" });

const on = ref(true);
</script>

<template>
  <section v-if="on">
    <slot name="header">
      <em>fallback</em>
    </slot>
  </section>
</template>
<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const count = ref(7);
</script>

<template>
  <div>
    <Panel>
      <template #header>
        <b :data-count="count">tally</b>
      </template>
    </Panel>
    <Panel />
  </div>
</template>
