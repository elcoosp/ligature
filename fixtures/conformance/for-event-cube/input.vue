<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Cube" });

const groups = ref([[["alpha", "beta"]]]);
const picked = ref("");
</script>

<template>
  <ul v-for="g in groups" :key="g.length">
    <li v-for="s in g" :key="s.length">
      <span v-for="n in s" :key="n" @click="picked = n">{{ n }}</span>
    </li>
  </ul>
</template>
