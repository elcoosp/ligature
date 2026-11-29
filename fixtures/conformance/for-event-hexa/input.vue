<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Hexa" });

const groups = ref([[[[[["alpha", "beta"]]]]]]);
const picked = ref("");
</script>

<template>
  <ul v-for="g in groups" :key="g.length">
    <li v-for="s in g" :key="s.length">
      <div v-for="t in s" :key="t.length">
        <p v-for="u in t" :key="u.length">
          <section v-for="v in u" :key="v.length">
            <span v-for="n in v" :key="n" @click="picked = n">{{ n }}</span>
          </section>
        </p>
      </div>
    </li>
  </ul>
</template>
