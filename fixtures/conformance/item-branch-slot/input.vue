<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "App" });

const items = ref(["alpha", "b"]);
</script>

<template>
  <ul>
    <slot v-for="n in items" :key="n" v-if="n.length > 1" name="row"><i class="row">{{ n }}</i></slot>
    <i v-else class="mini">short</i>
  </ul>
</template>
