<script setup lang="ts">
import type { ServiceCategory } from '~/types/api';

// One service-category tile. Links to the public category index for now;
// per-category vendor listings arrive with the marketplace phase.
const props = defineProps<{ category: ServiceCategory }>();

const iconByCode: Record<string, string> = {
  studio: 'i-lucide-camera',
  'bridal-dress': 'i-lucide-shirt',
  makeup: 'i-lucide-sparkles',
  venue: 'i-lucide-building-2',
  catering: 'i-lucide-utensils',
  'decor-planner': 'i-lucide-flower-2',
  'mc-band': 'i-lucide-music',
  'wedding-car': 'i-lucide-car',
  'rings-jewelry': 'i-lucide-gem',
  invitations: 'i-lucide-mail',
  'trap-le-vat': 'i-lucide-gift',
  'be-trap': 'i-lucide-users',
  'photo-video': 'i-lucide-video',
  flowers: 'i-lucide-flower',
  cake: 'i-lucide-cake-slice',
  honeymoon: 'i-lucide-plane',
  freelancer: 'i-lucide-user-round',
};

const icon = computed(() => iconByCode[props.category.code] ?? 'i-lucide-heart');
</script>

<template>
  <NuxtLink
    to="/danh-muc"
    class="group flex items-start gap-3 rounded-xl border border-(--wh-border) bg-(--wh-surface) p-4 transition hover:border-(--wh-brand) hover:shadow-sm"
  >
    <span
      class="flex size-11 shrink-0 items-center justify-center rounded-full bg-(--wh-brand-soft) text-(--wh-brand)"
    >
      <UIcon :name="icon" class="size-5" aria-hidden="true" />
    </span>
    <span>
      <span class="block font-semibold group-hover:text-(--wh-brand)">
        {{ category.nameVi }}
      </span>
      <span class="mt-0.5 block text-sm text-(--wh-text-muted)">
        Xem danh mục dịch vụ
      </span>
    </span>
  </NuxtLink>
</template>
