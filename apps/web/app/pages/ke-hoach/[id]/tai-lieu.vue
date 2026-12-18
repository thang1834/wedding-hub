<script setup lang="ts">
import type { ProjectDocument } from '~/types/planning';

// Documents (feature 26): legal paperwork checklist, contracts,
// quotes and invoices with due dates and links.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Tài liệu cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data: documents, loading, error, refresh } = useSectionData(() =>
  api.get<ProjectDocument[]>(`${basePath}/documents`),
);

const sorted = computed(() =>
  [...(documents.value ?? [])].sort((a, b) =>
    (a.dueDate ?? '9999').localeCompare(b.dueDate ?? '9999'),
  ),
);
const isOverdue = (doc: ProjectDocument) =>
  doc.status !== 'done' && (daysUntil(doc.dueDate) ?? 0) < 0;

const applyingTemplate = ref(false);
async function applyPaperworkTemplate() {
  applyingTemplate.value = true;
  try {
    const result = await api.post<{ created: number }>(
      `${basePath}/documents/paperwork-template`,
      {},
    );
    toast.add({
      title: `Đã thêm ${result.created} giấy tờ pháp lý cần chuẩn bị`,
      color: 'success',
    });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Áp dụng mẫu giấy tờ không thành công.'), color: 'error' });
  } finally {
    applyingTemplate.value = false;
  }
}

const emptyForm = () => ({
  title: '',
  kind: 'paperwork',
  status: 'todo',
  url: '',
  mediaId: '',
  dueDate: '',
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

function startEdit(doc: ProjectDocument) {
  editingId.value = doc.id;
  form.title = doc.title;
  form.kind = doc.kind;
  form.status = doc.status;
  form.url = doc.url ?? '';
  form.mediaId = doc.mediaId ?? '';
  form.dueDate = toDateInput(doc.dueDate);
  form.notes = doc.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.title.trim()) {
    formError.value = 'Vui lòng nhập tên tài liệu.';
    return;
  }
  const body = {
    title: form.title.trim(),
    kind: form.kind,
    status: form.status,
    url: optionalText(form.url),
    mediaId: optionalText(form.mediaId),
    dueDate: optionalText(form.dueDate),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/documents/${editingId.value}`, { method: 'PATCH', body });
      toast.add({ title: 'Đã cập nhật tài liệu', color: 'success' });
    } else {
      await api.post(`${basePath}/documents`, body);
      toast.add({ title: 'Đã thêm tài liệu', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu tài liệu không thành công.');
  } finally {
    saving.value = false;
  }
}

async function setStatus(doc: ProjectDocument, status: string) {
  try {
    await api.request(`${basePath}/documents/${doc.id}`, {
      method: 'PATCH',
      body: { status },
    });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Đổi trạng thái không thành công.'), color: 'error' });
  }
}

async function onDelete(doc: ProjectDocument) {
  if (!window.confirm(`Xoá tài liệu "${doc.title}" khỏi danh sách?`)) return;
  try {
    await api.request(`${basePath}/documents/${doc.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá tài liệu', color: 'success' });
    if (editingId.value === doc.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được tài liệu." @retry="refresh">
      <div class="grid items-start gap-6 lg:grid-cols-5">
        <div class="space-y-6 lg:col-span-2">
          <section class="wh-card" aria-labelledby="paperwork-heading">
            <h2 id="paperwork-heading" class="text-lg font-bold">Giấy tờ pháp lý</h2>
            <p class="mt-1 text-sm text-(--wh-text-muted)">
              Thêm sẵn danh sách giấy tờ đăng ký kết hôn và thủ tục liên quan
              để theo dõi hạn chuẩn bị.
            </p>
            <UButton color="primary" variant="soft" class="mt-3" :loading="applyingTemplate" @click="applyPaperworkTemplate">
              Thêm mẫu giấy tờ pháp lý
            </UButton>
          </section>

          <section class="wh-card" aria-labelledby="form-heading">
            <h2 id="form-heading" class="text-lg font-bold">
              {{ editingId ? 'Sửa tài liệu' : 'Thêm tài liệu' }}
            </h2>
            <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
            <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
              <div>
                <label class="wh-label" for="doc-title">Tên tài liệu *</label>
                <input id="doc-title" v-model="form.title" class="wh-input" type="text" placeholder="Ví dụ: Hợp đồng nhà hàng tiệc cưới" />
              </div>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="doc-kind">Loại</label>
                  <select id="doc-kind" v-model="form.kind" class="wh-input">
                    <option v-for="o in documentKindOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="doc-status">Trạng thái</label>
                  <select id="doc-status" v-model="form.status" class="wh-input">
                    <option v-for="o in documentStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
              </div>
              <div>
                <label class="wh-label" for="doc-due">Hạn chuẩn bị</label>
                <input id="doc-due" v-model="form.dueDate" class="wh-input" type="date" />
              </div>
              <div>
                <label class="wh-label" for="doc-url">Link tài liệu (Drive…)</label>
                <input id="doc-url" v-model="form.url" class="wh-input" type="url" placeholder="https://…" />
              </div>
              <div>
                <label class="wh-label" for="doc-notes">Ghi chú</label>
                <textarea id="doc-notes" v-model="form.notes" class="wh-input" rows="2" />
              </div>
              <div class="flex gap-2">
                <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                  {{ editingId ? 'Lưu thay đổi' : 'Thêm tài liệu' }}
                </UButton>
                <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
              </div>
            </form>
          </section>
        </div>

        <section class="lg:col-span-3" aria-labelledby="list-heading">
          <h2 id="list-heading" class="text-lg font-bold">Danh sách tài liệu</h2>
          <p
            v-if="sorted.length === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Chưa có tài liệu nào. Thêm mẫu giấy tờ pháp lý hoặc thêm hợp đồng, báo giá, hoá đơn của nhà cung cấp.
          </p>
          <ul v-else class="mt-4 space-y-2">
            <li
              v-for="doc in sorted"
              :key="doc.id"
              class="rounded-2xl border bg-(--wh-surface) p-4"
              :class="isOverdue(doc) ? 'border-(--wh-status-danger)' : 'border-(--wh-border)'"
            >
              <div class="flex flex-wrap items-start gap-3">
                <div class="min-w-0 flex-1">
                  <p class="font-medium">
                    {{ doc.title }}
                    <UBadge color="neutral" variant="soft" class="ml-1">{{ documentKindLabel(doc.kind) }}</UBadge>
                  </p>
                  <p class="mt-0.5 text-sm text-(--wh-text-muted)">
                    <span v-if="doc.dueDate" :class="isOverdue(doc) ? 'font-semibold text-(--wh-status-danger)' : ''">
                      Hạn {{ formatDate(doc.dueDate) }}{{ isOverdue(doc) ? ' (quá hạn)' : '' }}
                    </span>
                    <a
                      v-if="doc.url"
                      :href="doc.url"
                      target="_blank"
                      rel="noopener noreferrer"
                      class="ml-2 font-medium text-(--wh-brand) hover:underline"
                    >
                      Mở tài liệu
                    </a>
                  </p>
                  <p v-if="doc.notes" class="mt-1 text-sm">{{ doc.notes }}</p>
                </div>
                <select
                  class="wh-input w-auto"
                  :value="doc.status"
                  :aria-label="`Trạng thái: ${doc.title}`"
                  @change="setStatus(doc, ($event.target as HTMLSelectElement).value)"
                >
                  <option v-for="o in documentStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                </select>
                <div class="flex gap-1.5">
                  <UButton color="neutral" variant="soft" size="sm" @click="startEdit(doc)">Sửa</UButton>
                  <UButton color="error" variant="soft" size="sm" @click="onDelete(doc)">Xoá</UButton>
                </div>
              </div>
            </li>
          </ul>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
