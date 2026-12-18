<script setup lang="ts">
import type { LunarCalendarResponse, WeddingEvent } from '~/types/planning';

// Wedding events (feature 17): dạm ngõ, ăn hỏi, gia tiên, rước dâu,
// tiệc hai nhà, báo hỷ, lại mặt — each with solar + lunar timing.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Sự kiện cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data: events, loading, error, refresh } = useSectionData(() =>
  api.get<WeddingEvent[]>(`${basePath}/events`),
);

const sortedEvents = computed(() =>
  [...(events.value ?? [])].sort((a, b) =>
    (a.startsAt ?? '').localeCompare(b.startsAt ?? ''),
  ),
);

const emptyForm = () => ({
  kind: 'an_hoi',
  title: '',
  startsAt: '',
  endsAt: '',
  lunarDateText: '',
  venueName: '',
  address: '',
  mapUrl: '',
  notes: '',
});
const form = reactive(emptyForm());
const editingId = ref<string | null>(null);
const formError = ref<string | null>(null);
const saving = ref(false);
const lunarHint = ref<string | null>(null);

watch(
  () => form.startsAt,
  async (value) => {
    lunarHint.value = null;
    if (!value) return;
    try {
      const result = await api.get<LunarCalendarResponse>('/calendar/lunar', {
        query: { date: value.slice(0, 10) },
      });
      lunarHint.value = `${lunarText(result.lunar)}${result.canChiYear ? ` (${result.canChiYear})` : ''}`;
    } catch {
      // Hint only; saving does not depend on it.
    }
  },
);

function resetForm() {
  Object.assign(form, emptyForm());
  editingId.value = null;
  formError.value = null;
}

function startEdit(event: WeddingEvent) {
  editingId.value = event.id;
  form.kind = event.kind;
  form.title = event.title;
  form.startsAt = toDateTimeInput(event.startsAt);
  form.endsAt = toDateTimeInput(event.endsAt);
  form.lunarDateText = event.lunarDateText ?? '';
  form.venueName = event.venueName ?? '';
  form.address = event.address ?? '';
  form.mapUrl = event.mapUrl ?? '';
  form.notes = event.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.title.trim()) {
    formError.value = 'Vui lòng nhập tên sự kiện.';
    return;
  }
  if (form.startsAt && form.endsAt && form.endsAt < form.startsAt) {
    formError.value = 'Thời gian kết thúc phải sau thời gian bắt đầu.';
    return;
  }
  const body = {
    kind: form.kind,
    title: form.title.trim(),
    startsAt: fromDateTimeInput(form.startsAt),
    endsAt: fromDateTimeInput(form.endsAt),
    lunarDateText: optionalText(form.lunarDateText),
    venueName: optionalText(form.venueName),
    address: optionalText(form.address),
    mapUrl: optionalText(form.mapUrl),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/events/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật sự kiện', color: 'success' });
    } else {
      await api.post(`${basePath}/events`, body);
      toast.add({ title: 'Đã thêm sự kiện', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu sự kiện không thành công.');
  } finally {
    saving.value = false;
  }
}

async function onDelete(event: WeddingEvent) {
  if (!window.confirm(`Xoá sự kiện "${event.title}"? Khách mời gắn với sự kiện này sẽ mất liên kết mời.`)) return;
  try {
    await api.request(`${basePath}/events/${event.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá sự kiện', color: 'success' });
    if (editingId.value === event.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <div class="grid items-start gap-6 lg:grid-cols-5">
      <section class="wh-card lg:col-span-2" aria-labelledby="form-heading">
        <h2 id="form-heading" class="text-lg font-bold">
          {{ editingId ? 'Sửa sự kiện' : 'Thêm sự kiện' }}
        </h2>
        <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
        <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
          <div>
            <label class="wh-label" for="kind">Loại lễ</label>
            <select id="kind" v-model="form.kind" class="wh-input">
              <option v-for="o in eventKindOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
            </select>
          </div>
          <div>
            <label class="wh-label" for="title">Tên sự kiện *</label>
            <input id="title" v-model="form.title" class="wh-input" type="text" placeholder="Ví dụ: Lễ ăn hỏi tại nhà gái" />
          </div>
          <div class="grid gap-4 sm:grid-cols-2">
            <div>
              <label class="wh-label" for="startsAt">Bắt đầu</label>
              <input id="startsAt" v-model="form.startsAt" class="wh-input" type="datetime-local" />
            </div>
            <div>
              <label class="wh-label" for="endsAt">Kết thúc</label>
              <input id="endsAt" v-model="form.endsAt" class="wh-input" type="datetime-local" />
            </div>
          </div>
          <p v-if="lunarHint" class="text-sm text-(--wh-text-muted)">
            Ngày bắt đầu tương ứng {{ lunarHint }}.
          </p>
          <div>
            <label class="wh-label" for="lunarDateText">Ghi chú âm lịch (tuỳ chọn)</label>
            <input id="lunarDateText" v-model="form.lunarDateText" class="wh-input" type="text" placeholder="Để trống để hệ thống tự tính" />
          </div>
          <div>
            <label class="wh-label" for="venueName">Địa điểm</label>
            <input id="venueName" v-model="form.venueName" class="wh-input" type="text" placeholder="Ví dụ: Tư gia nhà gái" />
          </div>
          <div>
            <label class="wh-label" for="address">Địa chỉ</label>
            <input id="address" v-model="form.address" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="mapUrl">Link bản đồ</label>
            <input id="mapUrl" v-model="form.mapUrl" class="wh-input" type="url" placeholder="https://maps.google.com/…" />
          </div>
          <div>
            <label class="wh-label" for="notes">Ghi chú</label>
            <textarea id="notes" v-model="form.notes" class="wh-input" rows="3" />
          </div>
          <div class="flex gap-2">
            <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
              {{ editingId ? 'Lưu thay đổi' : 'Thêm sự kiện' }}
            </UButton>
            <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
          </div>
        </form>
      </section>

      <section class="lg:col-span-3" aria-labelledby="list-heading">
        <h2 id="list-heading" class="text-lg font-bold">Lịch trình các lễ</h2>
        <div class="mt-4">
          <PlanningState
            :loading="loading"
            :error="error"
            :empty="sortedEvents.length === 0"
            empty-text="Chưa có sự kiện nào. Thêm dạm ngõ, ăn hỏi, tiệc… để mời khách theo từng lễ và dựng kịch bản ngày cưới."
            error-fallback="Không tải được danh sách sự kiện."
            @retry="refresh"
          >
            <ol class="space-y-3">
              <li v-for="event in sortedEvents" :key="event.id" class="wh-card">
                <div class="flex flex-wrap items-start justify-between gap-2">
                  <div>
                    <p class="font-semibold">
                      {{ event.title }}
                      <UBadge color="primary" variant="soft" class="ml-1">{{ eventKindLabel(event.kind) }}</UBadge>
                      <UBadge
                        v-if="daysUntil(event.startsAt) !== null"
                        :color="(daysUntil(event.startsAt) ?? 0) < 0 ? 'neutral' : 'success'"
                        variant="soft"
                        class="ml-1"
                      >
                        {{ (daysUntil(event.startsAt) ?? 0) < 0 ? 'Đã diễn ra' : `Còn ${daysUntil(event.startsAt)} ngày` }}
                      </UBadge>
                    </p>
                    <p class="mt-1 text-sm text-(--wh-text-muted)">
                      {{ formatDateTime(event.startsAt) }}
                      <template v-if="event.endsAt"> – {{ formatTime(event.endsAt) }}</template>
                      <template v-if="event.lunarDateText"> · {{ event.lunarDateText }}</template>
                    </p>
                    <p v-if="event.venueName || event.address" class="mt-1 text-sm text-(--wh-text-muted)">
                      {{ [event.venueName, event.address].filter(Boolean).join(' · ') }}
                      <a
                        v-if="event.mapUrl"
                        :href="event.mapUrl"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="ml-1 font-medium text-(--wh-brand) hover:underline"
                      >
                        Xem bản đồ
                      </a>
                    </p>
                    <p v-if="event.notes" class="mt-1 text-sm">{{ event.notes }}</p>
                  </div>
                  <div class="flex gap-1.5">
                    <UButton color="neutral" variant="soft" size="sm" @click="startEdit(event)">Sửa</UButton>
                    <UButton color="error" variant="soft" size="sm" @click="onDelete(event)">Xoá</UButton>
                  </div>
                </div>
              </li>
            </ol>
          </PlanningState>
        </div>
      </section>
    </div>
  </PlanningProjectShell>
</template>
