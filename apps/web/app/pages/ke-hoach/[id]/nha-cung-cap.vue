<script setup lang="ts">
import type { BudgetItem, BudgetResponse, VendorTracking } from '~/types/planning';

// Vendor tracking (feature 28): a status pipeline per service
// category, from "chưa tìm" to "đã hoàn tất", linked to budget items.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Theo dõi nhà cung cấp', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);
const { categories } = useReferenceData();

const { data, loading, error, refresh } = useSectionData(async () => {
  const trackings = await api.get<VendorTracking[]>(`${basePath}/vendor-trackings`);
  const budgetItems = await api
    .get<BudgetResponse>(`${basePath}/budget`)
    .then((budget) => budget.items)
    .catch(() => [] as BudgetItem[]);
  return { trackings, budgetItems };
});

const categoryOptions = computed(() =>
  [...(categories.data.value ?? [])].sort((a, b) => a.sortOrder - b.sortOrder),
);
const budgetTitle = (id?: string | null) =>
  data.value?.budgetItems.find((item) => item.id === id)?.title;

const byStatus = (status: string) =>
  (data.value?.trackings ?? []).filter((tracking) => tracking.status === status);

const emptyForm = () => ({
  categoryCode: '',
  categoryName: '',
  vendorName: '',
  status: 'todo',
  contactName: '',
  phone: '',
  budgetItemId: '',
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

function onCategoryChange() {
  const category = categoryOptions.value.find((c) => c.code === form.categoryCode);
  if (category) form.categoryName = category.nameVi;
}

function startEdit(tracking: VendorTracking) {
  editingId.value = tracking.id;
  form.categoryCode = tracking.categoryCode ?? '';
  form.categoryName = tracking.categoryName ?? '';
  form.vendorName = tracking.vendorName ?? '';
  form.status = tracking.status;
  form.contactName = tracking.contactName ?? '';
  form.phone = tracking.phone ?? '';
  form.budgetItemId = tracking.budgetItemId ?? '';
  form.notes = tracking.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.categoryName.trim() && !form.categoryCode) {
    formError.value = 'Hãy chọn hạng mục dịch vụ cần theo dõi.';
    return;
  }
  const body = {
    categoryCode: optionalText(form.categoryCode),
    categoryName: optionalText(form.categoryName),
    vendorName: optionalText(form.vendorName),
    status: form.status,
    contactName: optionalText(form.contactName),
    phone: optionalText(form.phone),
    budgetItemId: optionalText(form.budgetItemId),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/vendor-trackings/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật nhà cung cấp', color: 'success' });
    } else {
      await api.post(`${basePath}/vendor-trackings`, body);
      toast.add({ title: 'Đã thêm hạng mục theo dõi', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu không thành công.');
  } finally {
    saving.value = false;
  }
}

async function setStatus(tracking: VendorTracking, status: string) {
  try {
    await api.request(`${basePath}/vendor-trackings/${tracking.id}`, {
      method: 'PATCH',
      body: { status },
    });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Đổi trạng thái không thành công.'), color: 'error' });
  }
}

async function onDelete(tracking: VendorTracking) {
  const label = tracking.vendorName ?? tracking.categoryName ?? 'hạng mục này';
  if (!window.confirm(`Xoá theo dõi "${label}"?`)) return;
  try {
    await api.request(`${basePath}/vendor-trackings/${tracking.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá hạng mục theo dõi', color: 'success' });
    if (editingId.value === tracking.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được danh sách nhà cung cấp." @retry="refresh">
      <div v-if="data" class="space-y-6">
        <section class="wh-card" aria-labelledby="form-heading">
          <h2 id="form-heading" class="text-lg font-bold">
            {{ editingId ? 'Sửa hạng mục nhà cung cấp' : 'Thêm hạng mục cần tìm nhà cung cấp' }}
          </h2>
          <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
          <form class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-4" novalidate @submit.prevent="onSave">
            <div>
              <label class="wh-label" for="v-category">Hạng mục dịch vụ *</label>
              <select id="v-category" v-model="form.categoryCode" class="wh-input" @change="onCategoryChange">
                <option value="">Chọn hạng mục</option>
                <option v-for="category in categoryOptions" :key="category.code" :value="category.code">
                  {{ category.nameVi }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="v-category-name">Tên hạng mục hiển thị</label>
              <input id="v-category-name" v-model="form.categoryName" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="v-vendor">Tên nhà cung cấp</label>
              <input id="v-vendor" v-model="form.vendorName" class="wh-input" type="text" placeholder="Để trống nếu chưa chọn" />
            </div>
            <div>
              <label class="wh-label" for="v-status">Trạng thái</label>
              <select id="v-status" v-model="form.status" class="wh-input">
                <option v-for="o in vendorStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="v-contact">Người liên hệ</label>
              <input id="v-contact" v-model="form.contactName" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="v-phone">Số điện thoại</label>
              <input id="v-phone" v-model="form.phone" class="wh-input" type="tel" />
            </div>
            <div>
              <label class="wh-label" for="v-budget">Hạng mục ngân sách liên quan</label>
              <select id="v-budget" v-model="form.budgetItemId" class="wh-input">
                <option value="">Không gắn</option>
                <option v-for="item in data.budgetItems" :key="item.id" :value="item.id">{{ item.title }}</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="v-notes">Ghi chú</label>
              <input id="v-notes" v-model="form.notes" class="wh-input" type="text" />
            </div>
            <div class="flex gap-2 sm:col-span-2 lg:col-span-4">
              <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                {{ editingId ? 'Lưu thay đổi' : 'Thêm hạng mục' }}
              </UButton>
              <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
            </div>
          </form>
        </section>

        <section aria-labelledby="pipeline-heading">
          <h2 id="pipeline-heading" class="text-lg font-bold">Tiến trình tìm nhà cung cấp</h2>
          <p
            v-if="data.trackings.length === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Chưa theo dõi hạng mục nào. Thêm studio ảnh, nhà hàng, trang điểm… rồi kéo dần qua các trạng thái.
          </p>
          <div v-else class="mt-4 grid gap-4 md:grid-cols-3 xl:grid-cols-5">
            <div
              v-for="status in vendorStatusOptions"
              :key="status.value"
              class="rounded-2xl bg-(--wh-surface-muted) p-3"
            >
              <h3 class="flex items-center justify-between text-sm font-bold">
                {{ status.label }}
                <UBadge color="neutral" variant="soft">{{ byStatus(status.value).length }}</UBadge>
              </h3>
              <ul class="mt-3 space-y-2">
                <li
                  v-for="tracking in byStatus(status.value)"
                  :key="tracking.id"
                  class="rounded-xl border border-(--wh-border) bg-(--wh-surface) p-3"
                >
                  <p class="text-sm font-semibold">
                    {{ tracking.categoryName ?? tracking.categoryCode ?? 'Hạng mục' }}
                  </p>
                  <p v-if="tracking.vendorName" class="text-sm">{{ tracking.vendorName }}</p>
                  <p v-else class="text-sm text-(--wh-status-warning)">Chưa chọn nhà cung cấp</p>
                  <p v-if="tracking.contactName || tracking.phone" class="mt-1 text-xs text-(--wh-text-muted)">
                    {{ [tracking.contactName, tracking.phone].filter(Boolean).join(' · ') }}
                    <a v-if="tracking.phone" :href="`tel:${tracking.phone}`" class="ml-1 font-medium text-(--wh-brand)">Gọi</a>
                  </p>
                  <p v-if="budgetTitle(tracking.budgetItemId)" class="mt-1 text-xs text-(--wh-text-muted)">
                    Ngân sách: {{ budgetTitle(tracking.budgetItemId) }}
                  </p>
                  <p v-if="tracking.notes" class="mt-1 text-xs">{{ tracking.notes }}</p>
                  <select
                    class="wh-input mt-2"
                    :value="tracking.status"
                    :aria-label="`Chuyển trạng thái ${tracking.categoryName ?? ''}`"
                    @change="setStatus(tracking, ($event.target as HTMLSelectElement).value)"
                  >
                    <option v-for="o in vendorStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                  <div class="mt-2 flex gap-1.5">
                    <UButton color="neutral" variant="soft" size="xs" @click="startEdit(tracking)">Sửa</UButton>
                    <UButton color="error" variant="soft" size="xs" @click="onDelete(tracking)">Xoá</UButton>
                  </div>
                </li>
                <li v-if="byStatus(status.value).length === 0" class="text-sm text-(--wh-text-muted)">
                  Trống
                </li>
              </ul>
            </div>
          </div>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
