<script setup lang="ts">
import type { PhotoGallery } from '~/types/vendorOps';
import { formatVnd } from '~/types/vendorOps';

// Couple gallery proofing (feature #83): private expiring link, pick
// photos for retouch/album, comment per photo. Extra photos beyond the
// package are priced by the vendor's configured extra-photo price.
useSeoMeta({ title: 'Chọn ảnh cưới', robots: 'noindex' });

const route = useRoute();
const api = useApi();
const toast = useToast();
const token = computed(() => String(route.params.token ?? ''));

const gallery = ref<PhotoGallery | null>(null);
const loading = ref(true);
const error = ref<string | null>(null);
const selected = ref<string[]>([]);
const comments = reactive<Record<string, string>>({});
const saving = ref(false);

const included = computed(() => gallery.value?.includedSelectionCount ?? 0);
const extraCount = computed(() =>
  Math.max(0, selected.value.length - included.value),
);
const extraCharge = computed(
  () => extraCount.value * (gallery.value?.extraPhotoPriceVnd ?? 0),
);
const overCap = computed(() => {
  const max = gallery.value?.maxSelectionCount;
  return typeof max === 'number' && selected.value.length > max;
});

async function load() {
  loading.value = true;
  error.value = null;
  try {
    gallery.value = await api.get<PhotoGallery>(
      `/public/galleries/${token.value}`,
      { auth: false },
    );
    selected.value = [...(gallery.value.selection ?? [])];
    Object.assign(comments, gallery.value.comments ?? {});
  } catch (err) {
    error.value =
      err instanceof Error ? err.message : 'Không mở được gallery.';
  } finally {
    loading.value = false;
  }
}

function toggle(photoId: string) {
  selected.value = selected.value.includes(photoId)
    ? selected.value.filter((id) => id !== photoId)
    : [...selected.value, photoId];
}

async function submit() {
  saving.value = true;
  try {
    gallery.value = await api.request<PhotoGallery>(
      `/public/galleries/${token.value}/selection`,
      {
        method: 'PUT',
        auth: false,
        body: { selectedPhotoIds: selected.value, comments },
      },
    );
    toast.add({ title: 'Đã gửi lựa chọn ảnh cho studio', color: 'success' });
  } catch (err) {
    toast.add({
      title: err instanceof Error ? err.message : 'Không gửi được lựa chọn',
      color: 'error',
    });
  } finally {
    saving.value = false;
  }
}

onMounted(load);
</script>

<template>
  <main class="mx-auto w-full max-w-6xl px-4 py-8">
    <h1 class="text-2xl font-semibold">Chọn ảnh cưới</h1>
    <p class="mt-1 text-sm text-(--wh-text-muted)">
      Chọn ảnh để retouch/in album và ghi chú cho từng ảnh. Gói gồm
      {{ included }} ảnh<span v-if="gallery?.extraPhotoPriceVnd">
        ; ảnh thêm {{ formatVnd(gallery.extraPhotoPriceVnd) }}/ảnh</span
      ><span v-if="gallery?.maxSelectionCount">
        ; tối đa {{ gallery.maxSelectionCount }} ảnh</span
      >.
    </p>

    <UAlert
      v-if="error"
      color="error"
      variant="soft"
      class="mt-6"
      :title="error"
    />
    <p v-else-if="loading" class="mt-6 text-sm">Đang tải gallery…</p>

    <template v-else-if="gallery">
      <div
        class="sticky top-0 z-10 mt-6 flex flex-wrap items-center gap-3 rounded-xl border border-(--wh-border) bg-(--wh-surface) px-4 py-3"
      >
        <span class="text-sm">
          Đã chọn <strong>{{ selected.length }}</strong> ảnh
          <template v-if="extraCount > 0">
            · {{ extraCount }} ảnh thêm = {{ formatVnd(extraCharge) }}
          </template>
        </span>
        <UBadge v-if="overCap" color="error" variant="soft">
          Vượt giới hạn gói
        </UBadge>
        <UButton
          class="ml-auto"
          :loading="saving"
          :disabled="overCap"
          @click="submit"
        >
          Gửi lựa chọn
        </UButton>
      </div>

      <div class="mt-6 grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-4">
        <figure
          v-for="photo in gallery.photos"
          :key="photo.id"
          class="overflow-hidden rounded-xl border"
          :class="
            selected.includes(photo.id)
              ? 'border-(--wh-brand) ring-2 ring-(--wh-brand)'
              : 'border-(--wh-border)'
          "
        >
          <button type="button" class="block w-full" @click="toggle(photo.id)">
            <span class="relative block">
              <img
                :src="photo.url"
                :alt="photo.caption || photo.id"
                class="aspect-[4/3] w-full object-cover"
                loading="lazy"
              />
              <span
                v-if="photo.watermark"
                class="pointer-events-none absolute inset-0 flex items-center justify-center text-sm font-semibold tracking-widest text-white/70"
              >
                WEDDING HUB
              </span>
              <UBadge
                v-if="selected.includes(photo.id)"
                color="primary"
                class="absolute right-2 top-2"
              >
                Đã chọn
              </UBadge>
            </span>
          </button>
          <figcaption class="space-y-2 p-3">
            <p v-if="photo.caption" class="text-xs">{{ photo.caption }}</p>
            <UInput
              v-model="comments[photo.id]"
              size="sm"
              placeholder="Ghi chú retouch cho ảnh này"
              class="w-full"
            />
          </figcaption>
        </figure>
      </div>
    </template>
  </main>
</template>
