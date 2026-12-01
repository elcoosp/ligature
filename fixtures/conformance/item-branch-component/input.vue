<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const items = ref(["alpha", "b"]);
</script>

<template>
  <ul>
    <Panel v-for="n in items" :key="n" v-if="n.length > 1" :label="n" />
    <Badge v-else :label="n" />
  </ul>
</template>
<script setup lang="ts">
defineOptions({ name: "Panel" });
const { label } = defineProps<{ label: string }>();
</script>
<template><b class="tag">{{ label }}</b></template>
<script setup lang="ts">
defineOptions({ name: "Badge" });
const { label } = defineProps<{ label: string }>();
</script>
<template><i class="mini">{{ label }}</i></template>
