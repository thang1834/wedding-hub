<script setup lang="ts">
import type { VendorCard } from '~/types/marketplace';

// One vendor listing tile. Paid placement is always labelled "Quảng cáo"
// and seed data "Dữ liệu demo" so couples can tell them apart from
// organic, real listings. Selection/favorite controls are opt-in props.
const props = withDefaults(
  defineProps<{
    vendor: VendorCard;
    categoryLabels?: Record<string, string>;
    provinceLabels?: Record<string, string>;
    selectable?: boolean;
    selected?: boolean;
    showFavorite?: boolean;
    isFavorite?: boolean;
    favoriteBusy?: boolean;
  }>(),
  {
    categoryLabels: undefined,
    provinceLabels: undefined,
    selectable: false,
    selected: false,
    showFavorite: false,
    isFavorite: false,
    favoriteBusy: false,
  },
);
const emit = defineEmits<{
  'toggle-select': [vendor: VendorCard];
  'toggle-favorite': [vendor: VendorCard];
}>();

const location = computed(() =>
  [
    props.vendor.district,
    codeLabel(props.provinceLabels, props.vendor.province),
  ]
    .filter(Boolean)
    .join(', '),
);
</script>

<template>
  <article
    class="flex h-full flex-col overflow-hidden rounded-2xl border bg-(--wh-surface) transition hover:shadow-sm"
    :class="selected ? 'border-(--wh-brand)' : 'border-(--wh-border)'"
  >
    <div class="relative">
      <NuxtLink :to="`/nha-cung-cap/${vendor.slug}`" class="block">
        <img
          v-if="vendor.coverUrl"
          :src="vendor.coverUrl"
          :alt="`Ảnh bìa ${vendor.name}`"
          class="h-44 w-full object-cover"
          loading="lazy"
        />
        <span
          v-else
          class="flex h-44 w-full items-center justify-center bg-(--wh-brand-soft) text-(--wh-brand)"
          aria-hidden="true"
        >
          <UIcon name="i-lucide-store" class="size-10" />
        </span>
      </NuxtLink>
      <div class="absolute top-2 left-2 flex flex-wrap gap-1">
        <UBadge v-if="vendor.featured" color="warning" variant="solid">
          Quảng cáo
        </UBadge>
        <UBadge v-if="vendor.isDemo" color="neutral" variant="solid">
          Dữ liệu demo
        </UBadge>
      </div>
      <UButton
        v-if="showFavorite"
        :icon="isFavorite ? 'i-lucide-heart' : 'i-lucide-heart'"
        :color="isFavorite ? 'primary' : 'neutral'"
        :variant="isFavorite ? 'solid' : 'soft'"
        size="sm"
        class="absolute top-2 right-2"
        :loading="favoriteBusy"
        :aria-pressed="isFavorite"
        :aria-label="
          isFavorite
            ? `Bỏ ${vendor.name} khỏi yêu thích`
            : `Lưu ${vendor.name} vào yêu thích`
        "
        @click="emit('toggle-favorite', vendor)"
      />
    </div>

    <div class="flex flex-1 flex-col p-4">
      <div class="flex items-start gap-2">
        <h3 class="min-w-0 flex-1 font-semibold">
          <NuxtLink
            :to="`/nha-cung-cap/${vendor.slug}`"
            class="hover:text-(--wh-brand)"
          >
            {{ vendor.name }}
          </NuxtLink>
        </h3>
        <UBadge v-if="vendor.verified" color="success" variant="soft">
          <UIcon name="i-lucide-badge-check" class="size-3.5" aria-hidden="true" />
          Đã xác minh
        </UBadge>
      </div>

      <p
        v-if="vendor.intro"
        class="mt-1 line-clamp-2 text-sm text-(--wh-text-muted)"
      >
        {{ vendor.intro }}
      </p>

      <p class="mt-2 flex items-center gap-1 text-sm">
        <UIcon
          name="i-lucide-star"
          class="size-4 text-(--wh-accent)"
          aria-hidden="true"
        />
        <span>{{ ratingText(vendor.ratingAverage, vendor.ratingCount) }}</span>
      </p>
      <p v-if="location" class="mt-1 flex items-center gap-1 text-sm text-(--wh-text-muted)">
        <UIcon name="i-lucide-map-pin" class="size-4" aria-hidden="true" />
        {{ location }}
      </p>

      <ul
        v-if="(vendor.categories?.length ?? 0) > 0"
        class="mt-2 flex flex-wrap gap-1"
        aria-label="Danh mục dịch vụ"
      >
        <li
          v-for="category in vendor.categories"
          :key="category"
          class="rounded-full bg-(--wh-brand-soft) px-2 py-0.5 text-xs text-(--wh-brand)"
        >
          {{ codeLabel(categoryLabels, category) }}
        </li>
      </ul>
      <ul
        v-if="(vendor.styles?.length ?? 0) > 0"
        class="mt-1.5 flex flex-wrap gap-1"
        aria-label="Phong cách"
      >
        <li
          v-for="style in vendor.styles"
          :key="style"
          class="rounded-full border border-(--wh-border) px-2 py-0.5 text-xs text-(--wh-text-muted)"
        >
          {{ styleLabel(style) }}
        </li>
      </ul>

      <div class="mt-auto pt-3">
        <p class="font-semibold text-(--wh-brand)">
          {{ priceFromText(vendor.priceFromVnd) }}
        </p>
        <p v-if="vendor.availabilityEnabled" class="mt-0.5 text-xs text-(--wh-text-muted)">
          Đã bật lịch khả dụng — chọn ngày để kiểm tra lịch trống
        </p>
        <label
          v-if="selectable"
          class="mt-3 flex cursor-pointer items-center gap-2 text-sm font-medium"
        >
          <input
            type="checkbox"
            class="size-4 accent-(--wh-brand)"
            :checked="selected"
            @change="emit('toggle-select', vendor)"
          />
          Chọn để xin báo giá
        </label>
        <slot name="actions" />
      </div>
    </div>
  </article>
</template>
