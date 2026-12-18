<script setup lang="ts">
import type { RunOfShow, RunOfShowItem, WeddingEvent } from '~/types/planning';

// Run of show (feature 25): minute-by-minute cues per event, with a
// cascade shift when the ceremony runs early or late.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Kịch bản ngày cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const events = ref<WeddingEvent[]>([]);
const eventsError = ref<string | null>(null);
const selectedEventId = ref('');
const items = ref<RunOfShowItem[]>([]);
const loadingItems = ref(false);
const itemsError = ref<string | null>(null);
const dirty = ref(false);
const saving = ref(false);
let tempCounter = 0;

async function loadEvents() {
  try {
    events.value = await api.get<WeddingEvent[]>(`${basePath}/events`);
    if (!selectedEventId.value && events.value.length > 0) {
      selectedEventId.value = events.value[0]?.id ?? '';
      await loadItems();
    }
  } catch (err) {
    eventsError.value = errorMessage(err, 'Không tải được danh sách sự kiện.');
  }
}
onMounted(loadEvents);

async function loadItems() {
  if (!selectedEventId.value) return;
  loadingItems.value = true;
  itemsError.value = null;
  try {
    const result = await api.get<RunOfShow>(
      `${basePath}/events/${selectedEventId.value}/run-of-show`,
    );
    items.value = [...(result.items ?? [])].sort(
      (a, b) => (a.sortOrder ?? 0) - (b.sortOrder ?? 0) || a.time.localeCompare(b.time),
    );
    dirty.value = false;
  } catch (err) {
    itemsError.value = errorMessage(err, 'Không tải được kịch bản.');
  } finally {
    loadingItems.value = false;
  }
}

function onEventChange() {
  if (dirty.value && !window.confirm('Kịch bản đang sửa chưa lưu. Chuyển sự kiện và bỏ thay đổi?')) return;
  loadItems();
}

function addItem() {
  tempCounter += 1;
  const last = items.value[items.value.length - 1];
  items.value.push({
    id: `temp-${tempCounter}`,
    time: last?.time ?? '09:00',
    title: '',
    cue: '',
    ownerName: '',
    fallback: '',
    durationMinutes: 15,
    sortOrder: items.value.length,
  });
  dirty.value = true;
}

function removeItem(index: number) {
  items.value.splice(index, 1);
  dirty.value = true;
}

function moveItem(index: number, direction: -1 | 1) {
  const target = index + direction;
  if (target < 0 || target >= items.value.length) return;
  const [item] = items.value.splice(index, 1);
  if (item) items.value.splice(target, 0, item);
  dirty.value = true;
}

function payloadItems(): RunOfShowItem[] {
  return items.value.map((item, index) => ({
    id: item.id && !item.id.startsWith('temp-') ? item.id : undefined,
    time: item.time,
    title: item.title.trim(),
    cue: optionalText(item.cue ?? ''),
    ownerName: optionalText(item.ownerName ?? ''),
    fallback: optionalText(item.fallback ?? ''),
    durationMinutes: optionalNumber(item.durationMinutes),
    sortOrder: index,
  }));
}

async function save() {
  if (!selectedEventId.value) return;
  if (items.value.some((item) => !item.title.trim() || !item.time)) {
    toast.add({ title: 'Mỗi mốc kịch bản cần giờ và nội dung.', color: 'error' });
    return;
  }
  saving.value = true;
  try {
    const result = await api.request<RunOfShow>(
      `${basePath}/events/${selectedEventId.value}/run-of-show`,
      { method: 'PUT', body: { items: payloadItems() } },
    );
    items.value = result.items ?? items.value;
    dirty.value = false;
    toast.add({ title: 'Đã lưu kịch bản', color: 'success' });
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Lưu kịch bản không thành công.'), color: 'error' });
  } finally {
    saving.value = false;
  }
}

// Cascade shift: move one cue and everything after it by N minutes.
const shiftFromId = ref('');
const shiftDelta = ref<string | number>(15);
const shifting = ref(false);

async function shift() {
  if (!selectedEventId.value || !shiftFromId.value) {
    toast.add({ title: 'Hãy chọn mốc bắt đầu dời giờ (và lưu kịch bản trước nếu vừa sửa).', color: 'error' });
    return;
  }
  const delta = optionalNumber(shiftDelta.value);
  if (!delta) {
    toast.add({ title: 'Nhập số phút muốn dời (âm để sớm hơn).', color: 'error' });
    return;
  }
  shifting.value = true;
  try {
    const result = await api.post<RunOfShow>(
      `${basePath}/events/${selectedEventId.value}/run-of-show/shift`,
      { fromItemId: shiftFromId.value, deltaMinutes: delta },
    );
    items.value = result.items ?? items.value;
    dirty.value = false;
    toast.add({
      title: `Đã dời kịch bản ${delta > 0 ? 'muộn' : 'sớm'} ${Math.abs(delta)} phút từ mốc đã chọn`,
      color: 'success',
    });
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Dời giờ không thành công.'), color: 'error' });
  } finally {
    shifting.value = false;
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <div class="space-y-6">
      <section class="wh-card" aria-labelledby="event-heading">
        <h2 id="event-heading" class="text-lg font-bold">Kịch bản theo sự kiện</h2>
        <UAlert v-if="eventsError" color="error" variant="soft" :title="eventsError" class="mt-3" role="alert" />
        <p v-else-if="events.length === 0" class="mt-3 text-sm text-(--wh-text-muted)">
          Chưa có sự kiện nào. Tạo sự kiện ở mục Sự kiện trước, rồi dựng kịch bản từng phút cho ngày lễ.
        </p>
        <div v-else class="mt-4 flex flex-wrap items-end gap-3">
          <div class="min-w-64">
            <label class="wh-label" for="ros-event">Sự kiện</label>
            <select id="ros-event" v-model="selectedEventId" class="wh-input" @change="onEventChange">
              <option v-for="event in events" :key="event.id" :value="event.id">
                {{ event.title }} — {{ formatDateTime(event.startsAt) }}
              </option>
            </select>
          </div>
          <UButton color="neutral" variant="soft" @click="addItem">Thêm mốc kịch bản</UButton>
          <UButton color="primary" :loading="saving" :disabled="!dirty" @click="save">
            {{ dirty ? 'Lưu kịch bản' : 'Đã lưu' }}
          </UButton>
        </div>

        <div v-if="events.length > 0" class="mt-5 flex flex-wrap items-end gap-3 border-t border-(--wh-border) pt-4">
          <div class="min-w-64">
            <label class="wh-label" for="shift-from">Dời giờ từ mốc</label>
            <select id="shift-from" v-model="shiftFromId" class="wh-input">
              <option value="">Chọn mốc bắt đầu dời</option>
              <option
                v-for="item in items.filter((i) => i.id && !i.id.startsWith('temp-'))"
                :key="item.id ?? ''"
                :value="item.id ?? ''"
              >
                {{ item.time }} — {{ item.title }}
              </option>
            </select>
          </div>
          <div class="w-36">
            <label class="wh-label" for="shift-delta">Số phút (âm = sớm)</label>
            <input id="shift-delta" v-model="shiftDelta" class="wh-input" type="number" step="5" />
          </div>
          <UButton color="neutral" variant="soft" :loading="shifting" @click="shift">
            Dời mốc này và các mốc sau
          </UButton>
        </div>
      </section>

      <PlanningState
        :loading="loadingItems"
        :error="itemsError ? new Error(itemsError) : null"
        :empty="events.length > 0 && items.length === 0"
        empty-text="Kịch bản trống. Thêm mốc đầu tiên: giờ đón khách, giờ làm lễ, giờ khai tiệc… kèm người phụ trách và phương án dự phòng."
        @retry="loadItems"
      >
        <ol v-if="items.length > 0" class="space-y-3">
          <li v-for="(item, index) in items" :key="item.id ?? index" class="wh-card">
            <div class="grid gap-3 md:grid-cols-12">
              <div class="md:col-span-2">
                <label class="wh-label" :for="`time-${index}`">Giờ</label>
                <input :id="`time-${index}`" v-model="item.time" class="wh-input" type="time" @input="dirty = true" />
              </div>
              <div class="md:col-span-4">
                <label class="wh-label" :for="`title-${index}`">Nội dung *</label>
                <input :id="`title-${index}`" v-model="item.title" class="wh-input" type="text" placeholder="Ví dụ: Cô dâu chú rể vào lễ đường" @input="dirty = true" />
              </div>
              <div class="md:col-span-2">
                <label class="wh-label" :for="`owner-${index}`">Người phụ trách</label>
                <input :id="`owner-${index}`" v-model="item.ownerName" class="wh-input" type="text" placeholder="Ví dụ: MC / phù dâu" @input="dirty = true" />
              </div>
              <div class="md:col-span-2">
                <label class="wh-label" :for="`duration-${index}`">Thời lượng (phút)</label>
                <input :id="`duration-${index}`" v-model.number="item.durationMinutes" class="wh-input" type="number" min="0" @input="dirty = true" />
              </div>
              <div class="flex items-end gap-1.5 md:col-span-2">
                <UButton color="neutral" variant="soft" size="sm" :disabled="index === 0" @click="moveItem(index, -1)">Lên</UButton>
                <UButton color="neutral" variant="soft" size="sm" :disabled="index === items.length - 1" @click="moveItem(index, 1)">Xuống</UButton>
                <UButton color="error" variant="soft" size="sm" @click="removeItem(index)">Xoá</UButton>
              </div>
              <div class="md:col-span-6">
                <label class="wh-label" :for="`cue-${index}`">Hiệu lệnh / nhạc / đạo cụ</label>
                <input :id="`cue-${index}`" v-model="item.cue" class="wh-input" type="text" placeholder="Ví dụ: Bật nhạc A Thousand Years, tắt đèn sân khấu" @input="dirty = true" />
              </div>
              <div class="md:col-span-6">
                <label class="wh-label" :for="`fallback-${index}`">Phương án dự phòng</label>
                <input :id="`fallback-${index}`" v-model="item.fallback" class="wh-input" type="text" placeholder="Ví dụ: Nếu mưa, chuyển vào sảnh trong" @input="dirty = true" />
              </div>
            </div>
          </li>
        </ol>
      </PlanningState>
    </div>
  </PlanningProjectShell>
</template>
