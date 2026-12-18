<script setup lang="ts">
// Global demo banner: only rendered in demo mode (Pages preview).
const demo = isDemoMode();
</script>

<template>
  <div
    v-if="demo"
    class="bg-(--wh-brand) px-4 py-2 text-center text-sm font-semibold text-white"
    role="note"
  >
    {{ DEMO_BANNER_TEXT }}. Mọi nhà cung cấp, giá và nội dung dưới đây đều
    là dữ liệu mẫu để xem trước giao diện.
  </div>
</template>
