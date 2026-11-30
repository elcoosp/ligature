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

const rich = ref("<b>bold</b>");
</script>

<template>
  <div>
    <Panel>
      <template #body>
        <span v-html="rich" />
      </template>
    </Panel>
    <Panel />
  </div>
</template>
