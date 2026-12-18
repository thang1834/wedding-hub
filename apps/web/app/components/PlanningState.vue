<script setup lang="ts">
// Honest loading / error / empty states shared by planning sections.
// A 403 gets its own wording: the member simply has no permission for
// that section (budget and gift book default to hidden for family).
const props = defineProps<{
  loading?: boolean;
  error?: unknown;
  empty?: boolean;
  emptyText?: string;
  errorFallback?: string;
}>();
const emit = defineEmits<{ retry: [] }>();

const forbidden = computed(() => isForbidden(props.error));
const message = computed(() =>
  props.error
    ? errorMessage(props.error, props.errorFallback ?? 'Không tải được dữ liệu.')
    : null,
);
</script>

<template>
  <div v-if="loading" class="space-y-4" aria-busy="true">
    <USkeleton class="h-24 w-full" />
    <USkeleton class="h-24 w-full" />
  </div>
  <UAlert
    v-else-if="error"
    :color="forbidden ? 'warning' : 'error'"
    variant="soft"
    :icon="forbidden ? 'i-lucide-lock' : 'i-lucide-circle-alert'"
    :title="
      forbidden
        ? 'Bạn không có quyền xem mục này. Hãy nhờ chủ kế hoạch cấp quyền trong mục Thành viên.'
        : (message ?? undefined)
    "
    role="alert"
    :actions="forbidden ? undefined : [{ label: 'Thử lại', onClick: () => emit('retry') }]"
  />
  <p
    v-else-if="empty"
    class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
  >
    {{ emptyText ?? 'Chưa có dữ liệu.' }}
  </p>
  <slot v-else />
</template>
