<script setup lang="ts">
// Root shell: Nuxt UI app provider (toasts, overlays) around layouts.
// Sync cookie tokens into the auth store during setup so SSR renders the
// correct header state; the user profile itself loads on the client.
const auth = useAuthStore();
auth.syncFromCookies();

onMounted(async () => {
  if (auth.isSignedIn && !auth.user) {
    try {
      await auth.fetchMe();
    } catch {
      // A stale session is cleared by the refresh path in useApi; the
      // public pages stay usable either way.
    }
  }
});
</script>

<template>
  <UApp>
    <NuxtLayout>
      <NuxtPage />
    </NuxtLayout>
  </UApp>
</template>
