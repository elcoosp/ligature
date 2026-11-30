<script setup lang="ts">
import { ref } from "vue";

defineOptions({ name: "Tredec" });

const groups = ref([[[[[[[[[[[[["alpha", "beta"]]]]]]]]]]]]]);
const picked = ref("");
</script>

<template>
  <ul v-for="g in groups" :key="g.length">
    <li v-for="s in g" :key="s.length">
      <div v-for="t in s" :key="t.length">
        <p v-for="u in t" :key="u.length">
          <section v-for="v in u" :key="v.length">
            <span v-for="n in v" :key="n.length">
              <b v-for="w in n" :key="w.length">
                <i v-for="x in w" :key="x.length">
                  <em v-for="y in x" :key="y.length">
                    <u v-for="z in y" :key="z.length">
                      <u v-for="q in z" :key="q.length">
                        <u v-for="r in q" :key="r.length">
                          <u v-for="s2 in r" :key="s2" @click="picked = s2">{{ s2 }}</u>
                        </u>
                      </u>
                    </u>
                  </em>
                </i>
              </b>
            </span>
          </section>
        </p>
      </div>
    </li>
  </ul>
</template>
