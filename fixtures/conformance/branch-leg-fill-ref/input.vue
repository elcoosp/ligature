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

const tag = ref("in");
const on = ref(true);

let mark;
</script>

<template>
  <div>
    <Panel v-if="on">
      <template #body>
        <b ref="mark">{{ tag }}</b>
      </template>
    </Panel>
    <Panel />
  </div>
</template>
