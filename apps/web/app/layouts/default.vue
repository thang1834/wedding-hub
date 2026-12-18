<script setup lang="ts">
// Default shell. In demo mode a global banner labels the sample data
// and signed-in routes render a demo notice instead of the page (which
// would only fail against a backend the static demo does not have).
const route = useRoute();
const demo = isDemoMode();
const showDemoNotice = computed(
  () => demo && isDemoPrivateRoute(route.path),
);
</script>

<template>
  <div class="flex min-h-screen flex-col">
    <DemoBanner />
    <AppHeader />
    <main class="flex-1">
      <DemoNotice v-if="showDemoNotice" />
      <slot v-else />
    </main>
    <AppFooter />
  </div>
</template>
