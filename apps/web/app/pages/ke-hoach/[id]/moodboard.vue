<script setup lang="ts">
import type { MoodboardItem } from '~/types/planning';

// Moodboard (feature 27): inspiration images, colours, notes and
// decisions the couple has locked in.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Moodboard cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data: items, loading, error, refresh } = useSectionData(() =>
  api.get<MoodboardItem[]>(`${basePath}/moodboard`),
);

const form = reactive({
  kind: 'image',
  title: '',
  imageUrl: '',
  colorHex: '#9f1239',
  note: '',
});
const formError = ref<string | null>(null);
const saving = ref(false);

async function onSave() {
  formError.value = null;
  if (form.kind === 'image' && !form.imageUrl.trim()) {
    formError.value = 'Hãy dán link hình ảnh cảm hứng.';
    return;
  }
  if ((form.kind === 'note' || form.kind === 'decision') && !form.note.trim() && !form.title.trim()) {
    formError.value = 'Hãy nhập nội dung ghi chú / quyết định.';
    return;
  }
  saving.value = true;
  try {
    await api.post(`${basePath}/moodboard/items`, {
      kind: form.kind,
      title: optionalText(form.title),
      imageUrl: form.kind === 'image' ? optionalText(form.imageUrl) : undefined,
      colorHex: form.kind === 'color' ? form.colorHex : undefined,
      note: optionalText(form.note),
    });
    toast.add({ title: 'Đã thêm vào moodboard', color: 'success' });
    form.title = '';
    form.imageUrl = '';
    form.note = '';
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Thêm vào moodboard không thành công.');
  } finally {
    saving.value = false;
  }
}

async function onDelete(item: MoodboardItem) {
  if (!window.confirm('Xoá mục này khỏi moodboard?')) return;
  try {
    await api.request(`${basePath}/moodboard/items/${item.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá khỏi moodboard', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được moodboard." @retry="refresh">
      <div class="grid items-start gap-6 lg:grid-cols-4">
        <section class="wh-card" aria-labelledby="form-heading">
          <h2 id="form-heading" class="text-lg font-bold">Thêm cảm hứng</h2>
          <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
          <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
            <div>
              <label class="wh-label" for="mb-kind">Loại</label>
              <select id="mb-kind" v-model="form.kind" class="wh-input">
                <option v-for="o in moodboardKindOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="mb-title">Tiêu đề</label>
              <input id="mb-title" v-model="form.title" class="wh-input" type="text" placeholder="Ví dụ: Tông hoa chủ đạo" />
            </div>
            <div v-if="form.kind === 'image'">
              <label class="wh-label" for="mb-image">Link hình ảnh</label>
              <input id="mb-image" v-model="form.imageUrl" class="wh-input" type="url" placeholder="https://…" />
              <img
                v-if="form.imageUrl.trim()"
                :src="form.imageUrl"
                alt="Xem trước hình ảnh cảm hứng"
                class="mt-2 max-h-40 w-full rounded-xl object-cover"
              />
            </div>
            <div v-if="form.kind === 'color'">
              <label class="wh-label" for="mb-color">Màu sắc</label>
              <div class="flex items-center gap-2">
                <input id="mb-color" v-model="form.colorHex" class="h-10 w-16 cursor-pointer rounded-lg border border-(--wh-border)" type="color" />
                <input v-model="form.colorHex" class="wh-input" type="text" aria-label="Mã màu hex" />
              </div>
            </div>
            <div>
              <label class="wh-label" for="mb-note">
                {{ form.kind === 'decision' ? 'Quyết định đã chốt' : 'Ghi chú' }}
              </label>
              <textarea id="mb-note" v-model="form.note" class="wh-input" rows="3" />
            </div>
            <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
              Thêm vào moodboard
            </UButton>
          </form>
        </section>

        <section class="lg:col-span-3" aria-labelledby="board-heading">
          <h2 id="board-heading" class="text-lg font-bold">Bảng cảm hứng của hai bạn</h2>
          <p
            v-if="(items?.length ?? 0) === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Moodboard đang trống. Thêm hình ảnh, màu sắc, ghi chú và các quyết định đã chốt để cả hai cùng nhìn một hướng.
          </p>
          <div v-else class="mt-4 grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            <article
              v-for="item in items ?? []"
              :key="item.id"
              class="overflow-hidden rounded-2xl border border-(--wh-border) bg-(--wh-surface)"
            >
              <img
                v-if="item.kind === 'image' && item.imageUrl"
                :src="item.imageUrl"
                :alt="item.title ?? 'Hình ảnh cảm hứng cưới'"
                class="h-44 w-full object-cover"
                loading="lazy"
              />
              <div
                v-else-if="item.kind === 'color'"
                class="flex h-44 items-end p-3"
                :style="{ backgroundColor: item.colorHex ?? '#e7e5e4' }"
              >
                <span class="rounded bg-white/85 px-2 py-0.5 text-sm font-medium text-stone-900">
                  {{ item.colorHex }}
                </span>
              </div>
              <div class="p-4">
                <p class="flex flex-wrap items-center gap-2">
                  <span class="font-semibold">{{ item.title ?? moodboardKindLabel(item.kind) }}</span>
                  <UBadge :color="item.kind === 'decision' ? 'success' : 'neutral'" variant="soft">
                    {{ moodboardKindLabel(item.kind) }}
                  </UBadge>
                </p>
                <p v-if="item.note" class="mt-1 text-sm whitespace-pre-line">{{ item.note }}</p>
                <p v-if="item.createdByName" class="mt-2 text-xs text-(--wh-text-muted)">
                  Thêm bởi {{ item.createdByName }}
                </p>
                <UButton color="error" variant="soft" size="xs" class="mt-3" @click="onDelete(item)">
                  Xoá
                </UButton>
              </div>
            </article>
          </div>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
