<script setup lang="ts">
// Site header: brand, public navigation and the current auth state.
const auth = useAuthStore();
const route = useRoute();

async function onLogout() {
  await auth.logout();
  await navigateTo('/');
}
</script>

<template>
  <header class="border-b border-(--wh-border) bg-(--wh-surface)">
    <div
      class="mx-auto flex min-h-16 w-full max-w-6xl flex-wrap items-center gap-x-6 gap-y-2 px-4 py-2 sm:px-6"
    >
      <NuxtLink
        to="/"
        class="flex items-center gap-2 text-lg font-bold text-(--wh-brand)"
        aria-label="Wedding Hub - trang chủ"
      >
        <UIcon name="i-lucide-heart-handshake" class="size-6" aria-hidden="true" />
        Wedding Hub
      </NuxtLink>

      <nav class="hidden items-center gap-5 text-sm font-medium sm:flex" aria-label="Điều hướng chính">
        <NuxtLink
          to="/"
          class="hover:text-(--wh-brand)"
          :class="route.path === '/' ? 'text-(--wh-brand)' : 'text-(--wh-text-muted)'"
        >
          Trang chủ
        </NuxtLink>
        <NuxtLink
          to="/danh-muc"
          class="hover:text-(--wh-brand)"
          :class="route.path === '/danh-muc' ? 'text-(--wh-brand)' : 'text-(--wh-text-muted)'"
        >
          Danh mục dịch vụ
        </NuxtLink>
        <NuxtLink
          to="/ke-hoach"
          class="hover:text-(--wh-brand)"
          :class="route.path.startsWith('/ke-hoach') ? 'text-(--wh-brand)' : 'text-(--wh-text-muted)'"
        >
          Kế hoạch cưới
        </NuxtLink>
      </nav>

      <div class="ml-auto flex items-center gap-2">
        <template v-if="auth.isSignedIn">
          <span
            v-if="auth.user"
            class="hidden max-w-40 truncate text-sm text-(--wh-text-muted) md:inline"
          >
            {{ auth.user.displayName }}
          </span>
          <UButton to="/bang-dieu-khien" color="primary" variant="soft" size="sm">
            Bảng điều khiển
          </UButton>
          <UButton color="neutral" variant="ghost" size="sm" @click="onLogout">
            Đăng xuất
          </UButton>
        </template>
        <template v-else>
          <UButton to="/dang-nhap" color="neutral" variant="ghost" size="sm">
            Đăng nhập
          </UButton>
          <UButton to="/dang-ky" color="primary" size="sm">Đăng ký</UButton>
        </template>
      </div>
    </div>
  </header>
</template>
