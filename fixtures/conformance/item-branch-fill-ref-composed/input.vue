<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const on = ref(true);
const rows = ref(["alpha", "b"]);

let mark;
</script>

<template>
  <ul v-if="on">
    <Panel v-for="n in rows" :key="n" v-if="n.length > 1">
      <template #body>
        <b ref="mark">hit</b>
      </template>
    </Panel>
    <Badge v-else :label="n" />
  </ul>
</template>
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
defineOptions({ name: "Badge" });

const { label } = defineProps<{ label: string }>();
</script>
<template><i class="mini">{{ label }}</i></template>
