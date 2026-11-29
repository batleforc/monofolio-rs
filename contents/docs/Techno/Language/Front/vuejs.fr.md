---
title: "Vue.js"
description: "Vue.js - Framework JavaScript"
---

## Vue.js

Vue.js est un framework JavaScript utilisé pour le développement web. Vue.js est un framework progressif utilisé pour construire des interfaces utilisateur et des applications single-page. Vue.js est en tête de ma liste des frameworks JavaScript que j'utilise pour le développement web.

Ce site est construit avec Vue.js, et j'ai utilisé Vue.js pour beaucoup de projets.

```vue
<script setup lang="ts">
import { defineProps } from 'vue'

defineProps<{
  msg: string
}>()

</script>

<template>
  <div>
    <h1>Hello, world!</h1>
    <p>{{ msg }}</p>
  </div>
</template>

<style scoped>
h1 {
  color: red;
}
</style>
```
