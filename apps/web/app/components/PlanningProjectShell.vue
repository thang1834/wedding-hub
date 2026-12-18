<script setup lang="ts">
// Shared shell for every planning section: project title, countdown
// hint and the section sub-navigation. The page content goes in the
// default slot and receives the loaded project as a slot prop.
const props = defineProps<{ projectId: string }>();

const route = useRoute();
const { project, loading, error, refresh } = useWeddingProject(props.projectId);

onMounted(() => refresh());

const sections = [
  { slug: '', label: 'Tổng quan', icon: 'i-lucide-layout-dashboard' },
  { slug: 'su-kien', label: 'Sự kiện', icon: 'i-lucide-calendar-heart' },
  { slug: 'checklist', label: 'Checklist', icon: 'i-lucide-list-checks' },
  { slug: 'ngan-sach', label: 'Ngân sách', icon: 'i-lucide-wallet' },
  { slug: 'khach-moi', label: 'Khách mời', icon: 'i-lucide-users' },
  { slug: 'so-do-ban', label: 'Sơ đồ bàn', icon: 'i-lucide-layout-grid' },
  { slug: 'don-khach', label: 'Đón khách', icon: 'i-lucide-clipboard-check' },
  { slug: 'so-tien-mung', label: 'Sổ tiền mừng', icon: 'i-lucide-gift' },
  { slug: 'kich-ban', label: 'Kịch bản', icon: 'i-lucide-clapperboard' },
  { slug: 'tai-lieu', label: 'Tài liệu', icon: 'i-lucide-folder-open' },
  { slug: 'moodboard', label: 'Moodboard', icon: 'i-lucide-palette' },
  { slug: 'nha-cung-cap', label: 'Nhà cung cấp', icon: 'i-lucide-store' },
  { slug: 'trang-cuoi', label: 'Trang cưới', icon: 'i-lucide-globe' },
  { slug: 'thanh-vien', label: 'Thành viên', icon: 'i-lucide-user-plus' },
];

const base = computed(() => `/ke-hoach/${props.projectId}`);
const countdown = computed(() => daysUntil(project.value?.weddingDate));

function isActive(slug: string): boolean {
  const target = slug === '' ? base.value : `${base.value}/${slug}`;
  return route.path === target;
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-8 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/ke-hoach" class="hover:text-(--wh-brand)">
        Kế hoạch cưới của tôi
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">{{ project?.title ?? 'Kế hoạch' }}</span>
    </nav>

    <div class="mt-3 flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="text-3xl font-bold">
          {{ project?.title ?? 'Kế hoạch cưới' }}
        </h1>
        <p v-if="project" class="mt-1 text-(--wh-text-muted)">
          {{ project.groomName }} &amp; {{ project.brideName }}
          <template v-if="project.weddingDate">
            · {{ formatDate(project.weddingDate) }}
          </template>
          <template v-if="countdown !== null && countdown >= 0">
            · còn {{ countdown }} ngày
          </template>
          <template v-else-if="countdown !== null">
            · đã qua {{ Math.abs(countdown) }} ngày
          </template>
        </p>
      </div>
      <UBadge v-if="project?.myRole" color="primary" variant="soft">
        Vai trò của bạn: {{ roleLabel(project.myRole) }}
      </UBadge>
    </div>

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="error"
      class="mt-6"
      role="alert"
      :actions="[{ label: 'Thử lại', onClick: () => refresh(true) }]"
    />

    <nav
      aria-label="Mục kế hoạch cưới"
      class="mt-6 flex gap-1 overflow-x-auto border-b border-(--wh-border) pb-px"
    >
      <NuxtLink
        v-for="section in sections"
        :key="section.slug"
        :to="section.slug === '' ? base : `${base}/${section.slug}`"
        class="flex shrink-0 items-center gap-1.5 rounded-t-lg px-3 py-2 text-sm font-medium whitespace-nowrap"
        :class="
          isActive(section.slug)
            ? 'bg-(--wh-brand-soft) text-(--wh-brand)'
            : 'text-(--wh-text-muted) hover:text-(--wh-brand)'
        "
        :aria-current="isActive(section.slug) ? 'page' : undefined"
      >
        <UIcon :name="section.icon" class="size-4" aria-hidden="true" />
        {{ section.label }}
      </NuxtLink>
    </nav>

    <div v-if="loading && !project" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-32 w-full" />
      <USkeleton class="h-32 w-full" />
    </div>
    <div v-else class="mt-8">
      <slot :project="project" />
    </div>
  </div>
</template>
