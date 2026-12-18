<script setup lang="ts">
import type {
  GiftBookResponse,
  GiftRecord,
  GuestHousehold,
  WeddingEvent,
} from '~/types/planning';

// Gift book (feature 24): cash / transfer / gold / gifts received.
// Sensitive by default — family members without permission see the
// honest 403 state instead of the records.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Sổ tiền mừng', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const book = await api.get<GiftBookResponse>(`${basePath}/gift-records`);
  const [households, events] = await Promise.all([
    api.get<GuestHousehold[]>(`${basePath}/guest-households`).catch(() => []),
    api.get<WeddingEvent[]>(`${basePath}/events`).catch(() => []),
  ]);
  return { book, households, events };
});

const eventTitle = (id?: string | null) =>
  data.value?.events.find((event) => event.id === id)?.title;

const emptyForm = () => ({
  householdId: '',
  giverName: '',
  side: 'both',
  kind: 'cash',
  amount: '' as string | number,
  description: '',
  eventId: '',
  receivedAt: todayInput(),
  notes: '',
});
const form = reactive(emptyForm());
const editingId = ref<string | null>(null);
const formError = ref<string | null>(null);
const saving = ref(false);

function resetForm() {
  Object.assign(form, emptyForm());
  editingId.value = null;
  formError.value = null;
}

function onHouseholdChange() {
  const household = data.value?.households.find((h) => h.id === form.householdId);
  if (household) {
    form.giverName = household.name;
    if (household.side) form.side = household.side;
  }
}

function startEdit(record: GiftRecord) {
  editingId.value = record.id;
  form.householdId = record.householdId ?? '';
  form.giverName = record.giverName;
  form.side = record.side ?? 'both';
  form.kind = record.kind;
  form.amount = record.amount ?? '';
  form.description = record.description ?? '';
  form.eventId = record.eventId ?? '';
  form.receivedAt = toDateInput(record.receivedAt) || todayInput();
  form.notes = record.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.giverName.trim()) {
    formError.value = 'Vui lòng nhập tên người mừng.';
    return;
  }
  const body = {
    householdId: optionalText(form.householdId),
    giverName: form.giverName.trim(),
    side: form.side,
    kind: form.kind,
    amount: optionalNumber(form.amount),
    description: optionalText(form.description),
    eventId: optionalText(form.eventId),
    receivedAt: optionalText(form.receivedAt),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/gift-records/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật khoản mừng', color: 'success' });
    } else {
      await api.post(`${basePath}/gift-records`, body);
      toast.add({ title: 'Đã ghi khoản mừng', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu khoản mừng không thành công.');
  } finally {
    saving.value = false;
  }
}

async function onDelete(record: GiftRecord) {
  if (!window.confirm(`Xoá khoản mừng của "${record.giverName}" khỏi sổ?`)) return;
  try {
    await api.request(`${basePath}/gift-records/${record.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá khoản mừng', color: 'success' });
    if (editingId.value === record.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được sổ tiền mừng." @retry="refresh">
      <div v-if="data" class="space-y-6">
        <section class="grid gap-4 sm:grid-cols-3" aria-label="Tổng tiền mừng">
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Tổng tiền mặt &amp; chuyển khoản</p>
            <p class="mt-1 text-2xl font-bold tabular-nums">{{ formatMoney(data.book.totals.totalCash) }}</p>
          </div>
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Số khoản mừng</p>
            <p class="mt-1 text-2xl font-bold tabular-nums">{{ data.book.totals.count ?? data.book.records.length }}</p>
          </div>
          <div class="wh-card">
            <p class="text-sm text-(--wh-text-muted)">Tiền theo bên</p>
            <p class="mt-1 text-sm">
              <template v-if="data.book.totals.cashBySide && Object.keys(data.book.totals.cashBySide).length > 0">
                <span v-for="(amount, side) in data.book.totals.cashBySide" :key="side" class="mr-3">
                  {{ sideLabel(side) }}: <strong class="tabular-nums">{{ formatMoney(amount) }}</strong>
                </span>
              </template>
              <span v-else>Chưa có dữ liệu</span>
            </p>
          </div>
        </section>

        <div class="grid items-start gap-6 lg:grid-cols-5">
          <section class="wh-card lg:col-span-2" aria-labelledby="form-heading">
            <h2 id="form-heading" class="text-lg font-bold">
              {{ editingId ? 'Sửa khoản mừng' : 'Ghi khoản mừng' }}
            </h2>
            <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
            <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
              <div>
                <label class="wh-label" for="gift-household">Hộ khách (nếu có trong danh sách)</label>
                <select id="gift-household" v-model="form.householdId" class="wh-input" @change="onHouseholdChange">
                  <option value="">Không gắn hộ khách</option>
                  <option v-for="household in data.households" :key="household.id" :value="household.id">
                    {{ household.name }}
                  </option>
                </select>
              </div>
              <div>
                <label class="wh-label" for="gift-name">Tên người mừng *</label>
                <input id="gift-name" v-model="form.giverName" class="wh-input" type="text" />
              </div>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="gift-side">Bên</label>
                  <select id="gift-side" v-model="form.side" class="wh-input">
                    <option v-for="o in sideOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="gift-kind">Hình thức</label>
                  <select id="gift-kind" v-model="form.kind" class="wh-input">
                    <option v-for="o in giftKindOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="gift-amount">Số tiền (VNĐ)</label>
                  <input id="gift-amount" v-model="form.amount" class="wh-input" type="number" min="0" step="10000" placeholder="Để trống nếu là vàng/quà" />
                </div>
                <div>
                  <label class="wh-label" for="gift-date">Ngày nhận</label>
                  <input id="gift-date" v-model="form.receivedAt" class="wh-input" type="date" />
                </div>
              </div>
              <div>
                <label class="wh-label" for="gift-desc">Mô tả (vàng, quà…)</label>
                <input id="gift-desc" v-model="form.description" class="wh-input" type="text" placeholder="Ví dụ: 2 chỉ vàng 9999" />
              </div>
              <div>
                <label class="wh-label" for="gift-event">Sự kiện nhận mừng</label>
                <select id="gift-event" v-model="form.eventId" class="wh-input">
                  <option value="">Không gắn sự kiện</option>
                  <option v-for="event in data.events" :key="event.id" :value="event.id">{{ event.title }}</option>
                </select>
              </div>
              <div>
                <label class="wh-label" for="gift-notes">Ghi chú</label>
                <textarea id="gift-notes" v-model="form.notes" class="wh-input" rows="2" />
              </div>
              <div class="flex gap-2">
                <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                  {{ editingId ? 'Lưu thay đổi' : 'Ghi khoản mừng' }}
                </UButton>
                <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
              </div>
            </form>
          </section>

          <section class="wh-card lg:col-span-3" aria-labelledby="list-heading">
            <h2 id="list-heading" class="text-lg font-bold">Các khoản mừng đã ghi</h2>
            <p v-if="data.book.records.length === 0" class="mt-3 text-sm text-(--wh-text-muted)">
              Chưa ghi khoản mừng nào. Ghi lại tiền mừng, vàng và quà để cảm ơn và đối chiếu sau lễ.
            </p>
            <div v-else class="mt-3 overflow-x-auto">
              <table class="wh-table">
                <thead>
                  <tr><th>Người mừng</th><th>Bên</th><th>Hình thức</th><th class="num">Số tiền</th><th>Ngày nhận</th><th><span class="sr-only">Thao tác</span></th></tr>
                </thead>
                <tbody>
                  <tr v-for="record in data.book.records" :key="record.id">
                    <td>
                      <p class="font-medium">{{ record.giverName }}</p>
                      <p v-if="record.description" class="text-xs text-(--wh-text-muted)">{{ record.description }}</p>
                      <p v-if="eventTitle(record.eventId)" class="text-xs text-(--wh-text-muted)">{{ eventTitle(record.eventId) }}</p>
                      <p v-if="record.notes" class="text-xs">{{ record.notes }}</p>
                    </td>
                    <td>{{ sideLabel(record.side) }}</td>
                    <td>{{ giftKindLabel(record.kind) }}</td>
                    <td class="num font-semibold">{{ formatMoney(record.amount) }}</td>
                    <td>{{ formatDate(record.receivedAt) }}</td>
                    <td>
                      <span class="flex gap-1.5">
                        <UButton color="neutral" variant="soft" size="xs" @click="startEdit(record)">Sửa</UButton>
                        <UButton color="error" variant="soft" size="xs" @click="onDelete(record)">Xoá</UButton>
                      </span>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </section>
        </div>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
