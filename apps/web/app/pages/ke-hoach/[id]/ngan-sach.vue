<script setup lang="ts">
import type { BudgetItem, BudgetResponse, VendorTracking } from '~/types/planning';

// Budget (feature 19): estimated / quoted / signed / paid / owed per
// item and per payer, with an over-budget warning. Members without
// budget permission get an honest 403 state from PlanningState.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Ngân sách cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath, project, refresh: refreshProject } = useWeddingProject(projectId);
const { download, downloading } = useExportDownload(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const budget = await api.get<BudgetResponse>(`${basePath}/budget`);
  const vendors = await api
    .get<VendorTracking[]>(`${basePath}/vendor-trackings`)
    .catch(() => [] as VendorTracking[]);
  return { budget, vendors };
});

const vendorName = (id?: string | null) => {
  const vendor = data.value?.vendors.find((v) => v.id === id);
  return vendor ? (vendor.vendorName ?? vendor.categoryName ?? 'Nhà cung cấp') : null;
};

const emptyForm = () => ({
  category: '',
  title: '',
  payer: 'shared',
  estimated: '' as string | number,
  quoted: '' as string | number,
  signed: '' as string | number,
  paid: '' as string | number,
  dueDate: '',
  vendorTrackingId: '',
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

function startEdit(item: BudgetItem) {
  editingId.value = item.id;
  form.category = item.category ?? '';
  form.title = item.title;
  form.payer = item.payer ?? 'shared';
  form.estimated = item.estimated ?? '';
  form.quoted = item.quoted ?? '';
  form.signed = item.signed ?? '';
  form.paid = item.paid ?? '';
  form.dueDate = toDateInput(item.dueDate);
  form.vendorTrackingId = item.vendorTrackingId ?? '';
  form.notes = item.notes ?? '';
  formError.value = null;
  window.scrollTo({ top: 0, behavior: 'smooth' });
}

async function onSave() {
  formError.value = null;
  if (!form.title.trim()) {
    formError.value = 'Vui lòng nhập tên hạng mục chi.';
    return;
  }
  const body = {
    category: optionalText(form.category),
    title: form.title.trim(),
    payer: form.payer,
    estimated: optionalNumber(form.estimated),
    quoted: optionalNumber(form.quoted),
    signed: optionalNumber(form.signed),
    paid: optionalNumber(form.paid),
    dueDate: optionalText(form.dueDate),
    vendorTrackingId: optionalText(form.vendorTrackingId),
    notes: optionalText(form.notes),
  };
  saving.value = true;
  try {
    if (editingId.value) {
      await api.request(`${basePath}/budget/categories/${editingId.value}`, {
        method: 'PATCH',
        body,
      });
      toast.add({ title: 'Đã cập nhật hạng mục', color: 'success' });
    } else {
      await api.post(`${basePath}/budget/categories`, body);
      toast.add({ title: 'Đã thêm hạng mục chi', color: 'success' });
    }
    resetForm();
    await refresh();
  } catch (err) {
    formError.value = errorMessage(err, 'Lưu hạng mục không thành công.');
  } finally {
    saving.value = false;
  }
}

async function onDelete(item: BudgetItem) {
  if (!window.confirm(`Xoá hạng mục "${item.title}" khỏi ngân sách?`)) return;
  try {
    await api.request(`${basePath}/budget/categories/${item.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá hạng mục', color: 'success' });
    if (editingId.value === item.id) resetForm();
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}

// Total budget lives on the project; edit it here where it is used.
const budgetTotalInput = ref<string | number>('');
watch(project, (current) => {
  budgetTotalInput.value = current?.budgetTotal ?? '';
}, { immediate: true });
const savingTotal = ref(false);

async function saveBudgetTotal() {
  savingTotal.value = true;
  try {
    await api.request(basePath, {
      method: 'PATCH',
      body: { budgetTotal: optionalNumber(budgetTotalInput.value) ?? null },
    });
    toast.add({ title: 'Đã lưu ngân sách dự kiến', color: 'success' });
    await Promise.all([refreshProject(true), refresh()]);
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Lưu không thành công.'), color: 'error' });
  } finally {
    savingTotal.value = false;
  }
}

async function onExport(format: 'csv' | 'xlsx' | 'pdf') {
  try {
    await download('budget', format);
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xuất file không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được ngân sách." @retry="refresh">
      <div v-if="data" class="space-y-6">
        <UAlert
          v-if="data.budget.overBudget"
          color="warning"
          variant="soft"
          icon="i-lucide-triangle-alert"
          :title="data.budget.warning ?? 'Tổng chi đang vượt ngân sách dự kiến. Hãy rà soát các hạng mục lớn nhất.'"
          role="alert"
        />
        <UAlert
          v-else-if="data.budget.warning"
          color="warning"
          variant="soft"
          icon="i-lucide-triangle-alert"
          :title="data.budget.warning"
          role="alert"
        />

        <!-- Totals -->
        <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
          <section class="wh-card" aria-label="Ngân sách dự kiến">
            <p class="text-sm text-(--wh-text-muted)">Ngân sách dự kiến</p>
            <p class="mt-1 text-xl font-bold tabular-nums">{{ formatMoney(data.budget.budgetTotal ?? project?.budgetTotal) }}</p>
            <form class="mt-3 flex gap-2" @submit.prevent="saveBudgetTotal">
              <input v-model="budgetTotalInput" class="wh-input" type="number" min="0" step="100000" aria-label="Ngân sách dự kiến (VNĐ)" placeholder="VNĐ" />
              <UButton type="submit" color="neutral" variant="soft" size="sm" :loading="savingTotal">Lưu</UButton>
            </form>
          </section>
          <section class="wh-card" aria-label="Tổng dự toán">
            <p class="text-sm text-(--wh-text-muted)">Tổng dự toán</p>
            <p class="mt-1 text-xl font-bold tabular-nums">{{ formatMoney(data.budget.totals.estimated) }}</p>
          </section>
          <section class="wh-card" aria-label="Tổng đã ký">
            <p class="text-sm text-(--wh-text-muted)">Đã ký hợp đồng</p>
            <p class="mt-1 text-xl font-bold tabular-nums">{{ formatMoney(data.budget.totals.signed) }}</p>
          </section>
          <section class="wh-card" aria-label="Tổng đã trả">
            <p class="text-sm text-(--wh-text-muted)">Đã trả</p>
            <p class="mt-1 text-xl font-bold tabular-nums">{{ formatMoney(data.budget.totals.paid) }}</p>
          </section>
          <section class="wh-card" aria-label="Tổng còn nợ">
            <p class="text-sm text-(--wh-text-muted)">Còn nợ</p>
            <p class="mt-1 text-xl font-bold tabular-nums">{{ formatMoney(data.budget.totals.owed) }}</p>
          </section>
        </div>

        <!-- By payer -->
        <section v-if="data.budget.byPayer && Object.keys(data.budget.byPayer).length > 0" class="wh-card" aria-labelledby="payer-heading">
          <h2 id="payer-heading" class="text-lg font-bold">Chi theo bên chi trả</h2>
          <div class="mt-3 overflow-x-auto">
            <table class="wh-table">
              <thead>
                <tr><th>Bên chi</th><th class="num">Dự toán</th><th class="num">Báo giá</th><th class="num">Đã ký</th><th class="num">Đã trả</th><th class="num">Còn nợ</th></tr>
              </thead>
              <tbody>
                <tr v-for="(totals, payer) in data.budget.byPayer" :key="payer">
                  <td class="font-medium">{{ payerLabel(payer) }}</td>
                  <td class="num">{{ formatMoney(totals.estimated) }}</td>
                  <td class="num">{{ formatMoney(totals.quoted) }}</td>
                  <td class="num">{{ formatMoney(totals.signed) }}</td>
                  <td class="num">{{ formatMoney(totals.paid) }}</td>
                  <td class="num">{{ formatMoney(totals.owed) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        <div class="grid items-start gap-6 lg:grid-cols-5">
          <!-- Form -->
          <section class="wh-card lg:col-span-2" aria-labelledby="form-heading">
            <h2 id="form-heading" class="text-lg font-bold">
              {{ editingId ? 'Sửa hạng mục chi' : 'Thêm hạng mục chi' }}
            </h2>
            <UAlert v-if="formError" color="error" variant="soft" :title="formError" class="mt-3" role="alert" />
            <form class="mt-4 space-y-4" novalidate @submit.prevent="onSave">
              <div>
                <label class="wh-label" for="b-title">Tên hạng mục *</label>
                <input id="b-title" v-model="form.title" class="wh-input" type="text" placeholder="Ví dụ: Tiệc nhà trai 30 bàn" />
              </div>
              <div class="grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="b-category">Nhóm chi</label>
                  <input id="b-category" v-model="form.category" class="wh-input" type="text" placeholder="Ví dụ: Tiệc cưới" />
                </div>
                <div>
                  <label class="wh-label" for="b-payer">Bên chi trả</label>
                  <select id="b-payer" v-model="form.payer" class="wh-input">
                    <option v-for="o in payerOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </div>
                <div>
                  <label class="wh-label" for="b-estimated">Dự toán (VNĐ)</label>
                  <input id="b-estimated" v-model="form.estimated" class="wh-input" type="number" min="0" step="10000" />
                </div>
                <div>
                  <label class="wh-label" for="b-quoted">Báo giá (VNĐ)</label>
                  <input id="b-quoted" v-model="form.quoted" class="wh-input" type="number" min="0" step="10000" />
                </div>
                <div>
                  <label class="wh-label" for="b-signed">Đã ký (VNĐ)</label>
                  <input id="b-signed" v-model="form.signed" class="wh-input" type="number" min="0" step="10000" />
                </div>
                <div>
                  <label class="wh-label" for="b-paid">Đã trả (VNĐ)</label>
                  <input id="b-paid" v-model="form.paid" class="wh-input" type="number" min="0" step="10000" />
                </div>
                <div>
                  <label class="wh-label" for="b-due">Hạn thanh toán</label>
                  <input id="b-due" v-model="form.dueDate" class="wh-input" type="date" />
                </div>
                <div>
                  <label class="wh-label" for="b-vendor">Nhà cung cấp liên quan</label>
                  <select id="b-vendor" v-model="form.vendorTrackingId" class="wh-input">
                    <option value="">Không gắn</option>
                    <option v-for="vendor in data.vendors" :key="vendor.id" :value="vendor.id">
                      {{ vendor.vendorName ?? vendor.categoryName ?? 'Hạng mục nhà cung cấp' }}
                    </option>
                  </select>
                </div>
              </div>
              <div>
                <label class="wh-label" for="b-notes">Ghi chú</label>
                <textarea id="b-notes" v-model="form.notes" class="wh-input" rows="2" />
              </div>
              <div class="flex gap-2">
                <UButton type="submit" color="primary" :loading="saving" :disabled="saving">
                  {{ editingId ? 'Lưu thay đổi' : 'Thêm hạng mục' }}
                </UButton>
                <UButton v-if="editingId" color="neutral" variant="ghost" @click="resetForm">Huỷ sửa</UButton>
              </div>
            </form>
          </section>

          <!-- Items -->
          <section class="wh-card lg:col-span-3" aria-labelledby="items-heading">
            <div class="flex flex-wrap items-center justify-between gap-2">
              <h2 id="items-heading" class="text-lg font-bold">Hạng mục chi</h2>
              <span class="flex gap-1.5">
                <UButton
                  v-for="format in (['csv', 'xlsx', 'pdf'] as const)"
                  :key="format"
                  color="neutral"
                  variant="soft"
                  size="xs"
                  :loading="downloading === `budget-${format}`"
                  @click="onExport(format)"
                >
                  Xuất {{ format.toUpperCase() }}
                </UButton>
              </span>
            </div>
            <p v-if="data.budget.items.length === 0" class="mt-3 text-sm text-(--wh-text-muted)">
              Chưa có hạng mục chi nào. Thêm tiệc, váy cưới, chụp ảnh… để theo dõi dự toán và số còn nợ.
            </p>
            <div v-else class="mt-3 overflow-x-auto">
              <table class="wh-table">
                <thead>
                  <tr>
                    <th>Hạng mục</th><th>Bên chi</th><th class="num">Dự toán</th>
                    <th class="num">Đã ký</th><th class="num">Đã trả</th><th class="num">Còn nợ</th><th><span class="sr-only">Thao tác</span></th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-for="item in data.budget.items" :key="item.id">
                    <td>
                      <p class="font-medium">{{ item.title }}</p>
                      <p class="text-xs text-(--wh-text-muted)">
                        <span v-if="item.category">{{ item.category }}</span>
                        <span v-if="vendorName(item.vendorTrackingId)"> · {{ vendorName(item.vendorTrackingId) }}</span>
                        <span v-if="item.dueDate"> · hạn {{ formatDate(item.dueDate) }}</span>
                      </p>
                      <p v-if="item.notes" class="text-xs">{{ item.notes }}</p>
                    </td>
                    <td>{{ payerLabel(item.payer) }}</td>
                    <td class="num">{{ formatMoney(item.estimated) }}</td>
                    <td class="num">{{ formatMoney(item.signed) }}</td>
                    <td class="num">{{ formatMoney(item.paid) }}</td>
                    <td class="num font-semibold">{{ formatMoney(item.owed) }}</td>
                    <td>
                      <span class="flex gap-1.5">
                        <UButton color="neutral" variant="soft" size="xs" @click="startEdit(item)">Sửa</UButton>
                        <UButton color="error" variant="soft" size="xs" @click="onDelete(item)">Xoá</UButton>
                      </span>
                    </td>
                  </tr>
                </tbody>
                <tfoot>
                  <tr class="font-semibold">
                    <td>Tổng</td><td />
                    <td class="num">{{ formatMoney(data.budget.totals.estimated) }}</td>
                    <td class="num">{{ formatMoney(data.budget.totals.signed) }}</td>
                    <td class="num">{{ formatMoney(data.budget.totals.paid) }}</td>
                    <td class="num">{{ formatMoney(data.budget.totals.owed) }}</td>
                    <td />
                  </tr>
                </tfoot>
              </table>
            </div>
          </section>
        </div>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
