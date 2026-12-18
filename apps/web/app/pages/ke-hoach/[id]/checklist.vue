<script setup lang="ts">
import type {
  ChecklistItem,
  ProjectMember,
  WeddingEvent,
} from '~/types/planning';

// Checklist (feature 18): template by region/religion/scale plus
// manual items with assignee, dependency, event link and due dates.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Checklist cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath, project } = useWeddingProject(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const [items, events, members] = await Promise.all([
    api.get<ChecklistItem[]>(`${basePath}/checklist`),
    api.get<WeddingEvent[]>(`${basePath}/events`).catch(() => []),
    api.get<ProjectMember[]>(`${basePath}/members`).catch(() => []),
  ]);
  return { items, events, members };
});

const statusFilter = ref('all');
const search = ref('');
const filteredItems = computed(() => {
  const keyword = search.value.trim().toLowerCase();
  return (data.value?.items ?? [])
    .filter((item) => statusFilter.value === 'all' || item.status === statusFilter.value)
    .filter(
      (item) =>
        !keyword ||
        item.title.toLowerCase().includes(keyword) ||
        (item.category ?? '').toLowerCase().includes(keyword),
    )
    .sort((a, b) => (a.dueDate ?? '9999').localeCompare(b.dueDate ?? '9999'));
});

const doneCount = computed(
  () => (data.value?.items ?? []).filter((item) => item.status === 'done').length,
);
const isOverdue = (item: ChecklistItem) =>
  item.status !== 'done' && (daysUntil(item.dueDate) ?? 0) < 0;
const eventTitle = (id?: string | null) =>
  data.value?.events.find((event) => event.id === id)?.title;
const dependsTitle = (id?: string | null) =>
  data.value?.items.find((item) => item.id === id)?.title;

// --- Apply template ------------------------------------------------------
const templateForm = reactive({ region: 'mien-bac', religion: 'khong', scale: 'vua', eventId: '' });
watch(
  project,
  (current) => {
    if (!current) return;
    templateForm.region = current.region ?? 'mien-bac';
    templateForm.religion = current.religion ?? 'khong';
    templateForm.scale = current.scale ?? 'vua';
  },
  { immediate: true },
);
const applying = ref(false);

async function applyTemplate() {
  applying.value = true;
  try {
    const result = await api.post<{ created: number }>(
      `${basePath}/checklist/apply-template`,
      {
        region: templateForm.region,
        religion: templateForm.religion,
        scale: templateForm.scale,
        eventId: optionalText(templateForm.eventId),
      },
    );
    toast.add({
      title: `Đã thêm ${result.created} việc từ mẫu checklist`,
      color: 'success',
    });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Áp dụng mẫu không thành công.'), color: 'error' });
  } finally {
    applying.value = false;
  }
}

// --- Item form -----------------------------------------------------------
const emptyForm = () => ({
  title: '',
  category: '',
  dueDate: '',
  status: 'todo',
  assigneeUserId: '',
  assigneeName: '',
  dependsOnId: '',
  eventId: '',
  daysBefore: '' as string | number,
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

function startEdit(item: ChecklistItem) {
  editingId.value = item.id;
  form.title = item.title;
  form.category = item.category ?? '';
  form.dueDate = toDateInput(item.dueDate);
  form.status = item.status;
  form.assigneeUserId = item.assigneeUserId ?? '';
  form.assigneeName = item.assigneeName ?? '';
  form.dependsOnId = item.dependsOnId ?? '';
  form.eventId = item.eventId ?? '';
  form.daysBefore = item.daysBefore ?? '';
  form.notes = item.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

function onAssigneeChange() {
  const member = data.value?.members.find((m) => m.userId === form.assigneeUserId);
  if (member?.displayName) form.assigneeName = member.displayName;
}

async function onSave() {
  formError.value = null;
  if (!form.title.trim()) {
    formError.value = 'Vui lòng nhập tên việc cần làm.';
    return;
  }
  const body = {
    title: form.title.trim(),
    category: optionalText(form.category),
    dueDate: optionalText(form.dueDate),
    status: form.status,
    assigneeUserId: optionalText(form.assigneeUserId),
    assigneeName: optionalText(form.assigneeName),
    dependsOnId: optionalText(form.dependsOnId),
    eventId: optionalText(form.eventId),
    daysBefore: optionalNumber(form.daysBefore),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/checklist/items/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật việc', color: 'success' });
    } else {
      await api.post(`${basePath}/checklist/items`, body);
      toast.add({ title: 'Đã thêm việc', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu việc không thành công.');
  } finally {
    saving.value = false;
  }
}

async function setStatus(item: ChecklistItem, status: string) {
  try {
    await api.request(`${basePath}/checklist/items/${item.id}`, {
      method: 'PATCH',
      body: { status },
    });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Đổi trạng thái không thành công.'), color: 'error' });
  }
}

async function onDelete(item: ChecklistItem) {
  if (!window.confirm(`Xoá việc "${item.title}"?`)) return;
  try {
    await api.request(`${basePath}/checklist/items/${item.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá việc', color: 'success' });
    if (editingId.value === item.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được checklist." @retry="refresh">
      <div class="grid items-start gap-6 lg:grid-cols-5">
        <div class="space-y-6 lg:col-span-2">
          <!-- Template -->
          <section class="wh-card" aria-labelledby="template-heading">
            <h2 id="template-heading" class="text-lg font-bold">Mẫu checklist theo nghi lễ</h2>
            <p class="mt-1 text-sm text-(--wh-text-muted)">
              Sinh việc cần làm theo vùng miền, tôn giáo và quy mô. Việc đã có
              sẽ không bị trùng lặp theo mẫu.
            </p>
            <form class="mt-4 space-y-4" @submit.prevent="applyTemplate">
              <div class="grid gap-4 sm:grid-cols-3">
                <div>
                  <label class="wh-label" for="tpl-region">Vùng miền</label>
                  <select id="tpl-region" v-model="templateForm.region" class="wh-input">
                    <option v-for="o in regionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="tpl-religion">Tôn giáo</label>
                  <select id="tpl-religion" v-model="templateForm.religion" class="wh-input">
                    <option v-for="o in religionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="tpl-scale">Quy mô</label>
                  <select id="tpl-scale" v-model="templateForm.scale" class="wh-input">
                    <option v-for="o in scaleOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
              </div>
              <div>
                <label class="wh-label" for="tpl-event">Gắn với sự kiện (tuỳ chọn)</label>
                <select id="tpl-event" v-model="templateForm.eventId" class="wh-input">
                  <option value="">Không gắn sự kiện</option>
                  <option v-for="event in data?.events ?? []" :key="event.id" :value="event.id">
                    {{ event.title }}
                  </option>
                </select>
              </div>
              <UButton type="submit" color="primary" :loading="applying" :disabled="applying">
                Áp dụng mẫu checklist
              </UButton>
            </form>
          </section>

          <!-- Manual item -->
          <section class="wh-card" aria-labelledby="item-heading">
            <h2 id="item-heading" class="text-lg font-bold">
              {{ editingId ? 'Sửa việc' : 'Thêm việc thủ công' }}
            </h2>
            <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
            <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
              <div>
                <label class="wh-label" for="item-title">Tên việc *</label>
                <input id="item-title" v-model="form.title" class="wh-input" type="text" />
              </div>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="item-category">Nhóm việc</label>
                  <input id="item-category" v-model="form.category" class="wh-input" type="text" placeholder="Ví dụ: Lễ vật" />
                </div>
                <div>
                  <label class="wh-label" for="item-status">Trạng thái</label>
                  <select id="item-status" v-model="form.status" class="wh-input">
                    <option v-for="o in checklistStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="item-due">Hạn chót</label>
                  <input id="item-due" v-model="form.dueDate" class="wh-input" type="date" />
                </div>
                <div>
                  <label class="wh-label" for="item-days">Trước ngày cưới (ngày)</label>
                  <input id="item-days" v-model="form.daysBefore" class="wh-input" type="number" min="0" />
                </div>
              </div>
              <div>
                <label class="wh-label" for="item-assignee">Người phụ trách (thành viên)</label>
                <select id="item-assignee" v-model="form.assigneeUserId" class="wh-input" @change="onAssigneeChange">
                  <option value="">Chưa gán thành viên</option>
                  <option
                    v-for="member in (data?.members ?? []).filter((m) => m.userId)"
                    :key="member.id"
                    :value="member.userId ?? ''"
                  >
                    {{ member.displayName ?? member.email ?? 'Thành viên' }}
                  </option>
                </select>
              </div>
              <div>
                <label class="wh-label" for="item-assignee-name">Tên người phụ trách hiển thị</label>
                <input id="item-assignee-name" v-model="form.assigneeName" class="wh-input" type="text" placeholder="Ví dụ: Mẹ chú rể" />
              </div>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="item-event">Sự kiện liên quan</label>
                  <select id="item-event" v-model="form.eventId" class="wh-input">
                    <option value="">Không gắn</option>
                    <option v-for="event in data?.events ?? []" :key="event.id" :value="event.id">{{ event.title }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="item-depends">Làm sau việc</label>
                  <select id="item-depends" v-model="form.dependsOnId" class="wh-input">
                    <option value="">Không phụ thuộc</option>
                    <option
                      v-for="item in (data?.items ?? []).filter((i) => i.id !== editingId)"
                      :key="item.id"
                      :value="item.id"
                    >
                      {{ item.title }}
                    </option>
                  </select>
                </div>
              </div>
              <div>
                <label class="wh-label" for="item-notes">Ghi chú</label>
                <textarea id="item-notes" v-model="form.notes" class="wh-input" rows="2" />
              </div>
              <div class="flex gap-2">
                <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                  {{ editingId ? 'Lưu thay đổi' : 'Thêm việc' }}
                </UButton>
                <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
              </div>
            </form>
          </section>
        </div>

        <!-- List -->
        <section class="lg:col-span-3" aria-labelledby="list-heading">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 id="list-heading" class="text-lg font-bold">
              Việc cần làm
              <span class="text-sm font-medium text-(--wh-text-muted)">
                ({{ doneCount }}/{{ data?.items.length ?? 0 }} đã xong)
              </span>
            </h2>
          </div>
          <div class="mt-3 flex flex-wrap gap-2">
            <input v-model="search" class="wh-input max-w-56" type="search" placeholder="Tìm việc…" aria-label="Tìm việc" />
            <select v-model="statusFilter" class="wh-input max-w-44" aria-label="Lọc theo trạng thái">
              <option value="all">Mọi trạng thái</option>
              <option v-for="o in checklistStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
            </select>
          </div>
          <p
            v-if="filteredItems.length === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Chưa có việc nào khớp bộ lọc. Áp dụng mẫu checklist hoặc thêm việc thủ công.
          </p>
          <ul v-else class="mt-4 space-y-2">
            <li
              v-for="item in filteredItems"
              :key="item.id"
              class="rounded-2xl border bg-(--wh-surface) p-4"
              :class="isOverdue(item) ? 'border-(--wh-status-danger)' : 'border-(--wh-border)'"
            >
              <div class="flex flex-wrap items-start gap-3">
                <input
                  type="checkbox"
                  class="mt-1 size-4 accent-(--wh-brand)"
                  :checked="item.status === 'done'"
                  :aria-label="`Đánh dấu xong: ${item.title}`"
                  @change="setStatus(item, item.status === 'done' ? 'todo' : 'done')"
                />
                <div class="min-w-0 flex-1">
                  <p class="font-medium" :class="item.status === 'done' ? 'text-(--wh-text-muted) line-through' : ''">
                    {{ item.title }}
                  </p>
                  <p class="mt-0.5 flex flex-wrap gap-x-2 text-sm text-(--wh-text-muted)">
                    <span v-if="item.category">{{ item.category }}</span>
                    <span v-if="item.dueDate" :class="isOverdue(item) ? 'font-semibold text-(--wh-status-danger)' : ''">
                      Hạn {{ formatDate(item.dueDate) }}{{ isOverdue(item) ? ' (quá hạn)' : '' }}
                    </span>
                    <span v-if="item.assigneeName">· {{ item.assigneeName }}</span>
                    <span v-if="eventTitle(item.eventId)">· {{ eventTitle(item.eventId) }}</span>
                    <span v-if="dependsTitle(item.dependsOnId)">· sau: {{ dependsTitle(item.dependsOnId) }}</span>
                  </p>
                  <p v-if="item.notes" class="mt-1 text-sm">{{ item.notes }}</p>
                </div>
                <select
                  class="wh-input w-auto"
                  :value="item.status"
                  :aria-label="`Trạng thái: ${item.title}`"
                  @change="setStatus(item, ($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="o in checklistStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                </select>
                <div class="flex gap-1.5">
                  <UButton color="neutral" variant="soft" size="sm" @click="startEdit(item)">Sửa</UButton>
                  <UButton color="error" variant="soft" size="sm" @click="onDelete(item)">Xoá</UButton>
                </div>
              </div>
            </li>
          </ul>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
