<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Quad" });

const groups = ref([[[["alpha", "beta"]]]]);
const picked = ref("");
</script>

<template>
  <ul v-for="g in groups" :key="g.length">
    <li v-for="s in g" :key="s.length">
      <div v-for="t in s" :key="t.length">
        <span v-for="n in t" :key="n" @click="picked = n">{{ n }}</span>
      </div>
    </li>
  </ul>
</template>
