<script setup lang="ts">
// Root shell: Nuxt UI app provider (toasts, overlays) around layouts.
// Sync cookie tokens into the auth store during setup so SSR renders the
// correct header state; the user profile itself loads on the client.
const auth = useAuthStore();
auth.syncFromCookies();

// Demo mode has no real account: seed the labelled demo session so
// the header and signed-in areas render as Minh (demo) with mock data.
if (isDemoMode() && !auth.user) {
  auth.user = DEMO_USER;
  auth.accessToken = 'demo-access-token';
  auth.memberships = [
    {
      id: 'demo-membership-studio',
      organizationId: 'demo-org-studio',
      userId: DEMO_USER.id,
      role: 'VENDOR_OWNER',
      branchId: null,
      status: 'active',
      createdAt: DEMO_USER.createdAt,
      organizationName: 'Studio Ánh Sáng (demo)',
      organizationKind: 'studio',
    },
  ];
}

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
