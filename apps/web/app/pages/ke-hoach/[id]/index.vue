<script setup lang="ts">
import type {
  ProjectOverview,
  ReminderItem,
  WeddingProject,
} from '~/types/planning';

// Project dashboard (feature 15): countdown + lunar date, checklist
// progress, budget snapshot (only when permitted), RSVP per event,
// vendors still missing, reminders and exports.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Tổng quan kế hoạch cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath, refresh: refreshProject, project } = useWeddingProject(projectId);
const { download, downloading } = useExportDownload(projectId);

const { data: overview, loading, error, refresh } =
  useSectionData<ProjectOverview>(() =>
    api.get<ProjectOverview>(`${basePath}/overview`),
  );

const reminders = ref<ReminderItem[]>([]);
const remindersError = ref<string | null>(null);
const runningReminders = ref(false);

async function loadReminders() {
  remindersError.value = null;
  try {
    const result = await api.get<{ upcoming: ReminderItem[] }>(
      `${basePath}/reminders`,
    );
    reminders.value = result.upcoming ?? [];
  } catch (err) {
    remindersError.value = errorMessage(err, 'Không tải được nhắc việc.');
  }
}
onMounted(loadReminders);

async function runReminders() {
  runningReminders.value = true;
  try {
    const result = await api.post<{ created: number; skipped: number }>(
      `${basePath}/reminders/run`,
      { withinDays: 14 },
    );
    toast.add({
      title: 'Đã chạy nhắc việc',
      description: `Tạo ${result.created} nhắc mới, bỏ qua ${result.skipped} nhắc đã có.`,
      color: 'success',
    });
    await loadReminders();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Chạy nhắc việc không thành công.'),
      color: 'error',
    });
  } finally {
    runningReminders.value = false;
  }
}

const checklistPercent = computed(() => {
  const checklist = overview.value?.checklist;
  if (!checklist || checklist.total === 0) return 0;
  return Math.round((checklist.done / checklist.total) * 100);
});

const eventTitle = (eventId: string) =>
  overview.value?.events.find((event) => event.id === eventId)?.title ??
  'Sự kiện';

const missingVendors = computed(() =>
  (overview.value?.vendors.withoutVendor ?? []).map((entry) =>
    typeof entry === 'string'
      ? entry
      : (entry.categoryName ?? entry.categoryCode ?? 'Hạng mục'),
  ),
);

const exportKinds = [
  { kind: 'plan' as const, label: 'Kế hoạch / checklist' },
  { kind: 'guests' as const, label: 'Khách mời' },
  { kind: 'seating' as const, label: 'Sơ đồ bàn' },
  { kind: 'budget' as const, label: 'Ngân sách' },
];
const exportFormats = ['csv', 'xlsx', 'pdf'] as const;

async function onExport(kind: (typeof exportKinds)[number]['kind'], format: (typeof exportFormats)[number]) {
  try {
    await download(kind, format);
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Xuất file không thành công.'),
      color: 'error',
    });
  }
}

// --- Edit project --------------------------------------------------------
const editing = ref(false);
const editForm = reactive({
  title: '',
  groomName: '',
  brideName: '',
  weddingDate: '',
  region: 'mien-bac',
  religion: 'khong',
  scale: 'vua',
  budgetTotal: '' as string | number,
});
const editError = ref<string | null>(null);
const saving = ref(false);

function startEditing(current: WeddingProject) {
  editForm.title = current.title;
  editForm.groomName = current.groomName;
  editForm.brideName = current.brideName;
  editForm.weddingDate = toDateInput(current.weddingDate);
  editForm.region = current.region ?? 'mien-bac';
  editForm.religion = current.religion ?? 'khong';
  editForm.scale = current.scale ?? 'vua';
  editForm.budgetTotal = current.budgetTotal ?? '';
  editError.value = null;
  editing.value = true;
}

async function saveProject() {
  editError.value = null;
  saving.value = true;
  try {
    await api.request(basePath, {
      method: 'PATCH',
      body: {
        title: editForm.title.trim(),
        groomName: editForm.groomName.trim(),
        brideName: editForm.brideName.trim(),
        weddingDate: optionalText(editForm.weddingDate) ?? null,
        region: editForm.region,
        religion: editForm.religion,
        scale: editForm.scale,
        budgetTotal: optionalNumber(editForm.budgetTotal) ?? null,
      },
    });
    editing.value = false;
    toast.add({ title: 'Đã lưu thông tin kế hoạch', color: 'success' });
    await Promise.all([refreshProject(true), refresh()]);
  } catch (err) {
    editError.value = errorMessage(err, 'Lưu không thành công.');
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState
      :loading="loading"
      :error="error"
      error-fallback="Không tải được tổng quan kế hoạch."
      @retry="refresh"
    >
      <div v-if="overview" class="space-y-6">
        <!-- Countdown + checklist + budget -->
        <div class="grid gap-4 md:grid-cols-3">
          <section class="wh-card" aria-label="Đếm ngược ngày cưới">
            <p class="text-sm font-medium text-(--wh-text-muted)">Ngày cưới</p>
            <p class="mt-2 text-3xl font-bold text-(--wh-brand)">
              <template v-if="overview.countdownDays === null || overview.countdownDays === undefined">
                Chưa chốt ngày
              </template>
              <template v-else-if="overview.countdownDays > 0">
                Còn {{ overview.countdownDays }} ngày
              </template>
              <template v-else-if="overview.countdownDays === 0">
                Hôm nay là ngày cưới
              </template>
              <template v-else>
                Đã qua {{ Math.abs(overview.countdownDays) }} ngày
              </template>
            </p>
            <p class="mt-1 text-sm text-(--wh-text-muted)">
              {{ formatDate(overview.project.weddingDate) }}
              <template v-if="overview.lunarDate">
                · {{ lunarText(overview.lunarDate) }}
              </template>
            </p>
            <UButton
              v-if="project"
              color="neutral"
              variant="soft"
              size="sm"
              class="mt-3"
              @click="startEditing(project)"
            >
              Sửa thông tin kế hoạch
            </UButton>
          </section>

          <section class="wh-card" aria-label="Tiến độ checklist">
            <p class="text-sm font-medium text-(--wh-text-muted)">Checklist</p>
            <p class="mt-2 text-3xl font-bold">
              {{ overview.checklist.done }}/{{ overview.checklist.total }}
              <span class="text-base font-medium text-(--wh-text-muted)">việc đã xong</span>
            </p>
            <UProgress :value="checklistPercent" class="mt-3" />
            <p class="mt-2 text-sm">
              <span v-if="overview.checklist.overdue > 0" class="font-medium text-(--wh-status-danger)">
                {{ overview.checklist.overdue }} việc quá hạn
              </span>
              <span v-else class="text-(--wh-text-muted)">Không có việc quá hạn</span>
            </p>
            <UButton :to="`/ke-hoach/${projectId}/checklist`" color="neutral" variant="soft" size="sm" class="mt-3">
              Mở checklist
            </UButton>
          </section>

          <section class="wh-card" aria-label="Tổng quan ngân sách">
            <p class="text-sm font-medium text-(--wh-text-muted)">Ngân sách</p>
            <template v-if="overview.budget">
              <dl class="mt-2 space-y-1 text-sm">
                <div class="flex justify-between"><dt>Dự toán</dt><dd class="tabular-nums font-semibold">{{ formatMoney(overview.budget.estimated) }}</dd></div>
                <div class="flex justify-between"><dt>Đã ký</dt><dd class="tabular-nums font-semibold">{{ formatMoney(overview.budget.signed) }}</dd></div>
                <div class="flex justify-between"><dt>Đã trả</dt><dd class="tabular-nums font-semibold">{{ formatMoney(overview.budget.paid) }}</dd></div>
                <div class="flex justify-between"><dt>Còn nợ</dt><dd class="tabular-nums font-semibold">{{ formatMoney(overview.budget.owed) }}</dd></div>
              </dl>
              <UAlert
                v-if="overview.budget.overBudget"
                color="warning"
                variant="soft"
                icon="i-lucide-triangle-alert"
                title="Đang vượt ngân sách dự kiến"
                class="mt-3"
              />
              <UButton :to="`/ke-hoach/${projectId}/ngan-sach`" color="neutral" variant="soft" size="sm" class="mt-3">
                Chi tiết ngân sách
              </UButton>
            </template>
            <p v-else class="mt-2 text-sm text-(--wh-text-muted)">
              Bạn không có quyền xem ngân sách của kế hoạch này.
            </p>
          </section>
        </div>

        <!-- Edit project form -->
        <section v-if="editing" class="wh-card" aria-label="Sửa thông tin kế hoạch">
          <h2 class="text-lg font-bold">Sửa thông tin kế hoạch</h2>
          <UAlert v-if="editError" color="error" variant="soft" :title="editError" class="mt-3" role="alert" />
          <form class="mt-4 grid gap-4 sm:grid-cols-2" novalidate @submit.prevent="saveProject">
            <div class="sm:col-span-2">
              <label class="wh-label" for="edit-title">Tên kế hoạch</label>
              <input id="edit-title" v-model="editForm.title" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="edit-groom">Tên chú rể</label>
              <input id="edit-groom" v-model="editForm.groomName" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="edit-bride">Tên cô dâu</label>
              <input id="edit-bride" v-model="editForm.brideName" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="edit-date">Ngày cưới</label>
              <input id="edit-date" v-model="editForm.weddingDate" class="wh-input" type="date" />
            </div>
            <div>
              <label class="wh-label" for="edit-budget">Ngân sách dự kiến (VNĐ)</label>
              <input id="edit-budget" v-model="editForm.budgetTotal" class="wh-input" type="number" min="0" step="100000" />
            </div>
            <div>
              <label class="wh-label" for="edit-region">Vùng miền</label>
              <select id="edit-region" v-model="editForm.region" class="wh-input">
                <option v-for="o in regionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="edit-religion">Tôn giáo</label>
              <select id="edit-religion" v-model="editForm.religion" class="wh-input">
                <option v-for="o in religionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="edit-scale">Quy mô</label>
              <select id="edit-scale" v-model="editForm.scale" class="wh-input">
                <option v-for="o in scaleOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
              </select>
            </div>
            <div class="flex items-end gap-2">
              <UButton type="submit" color="primary" :loading="saving" :disabled="saving">Lưu</UButton>
              <UButton color="neutral" variant="ghost" @click="editing = false">Huỷ</UButton>
            </div>
          </form>
        </section>

        <div class="grid items-start gap-6 lg:grid-cols-2">
          <!-- Events + RSVP -->
          <section class="wh-card" aria-labelledby="su-kien-heading">
            <div class="flex items-center justify-between gap-2">
              <h2 id="su-kien-heading" class="text-lg font-bold">Sự kiện &amp; xác nhận tham dự</h2>
              <UButton :to="`/ke-hoach/${projectId}/su-kien`" color="neutral" variant="soft" size="sm">Quản lý</UButton>
            </div>
            <p v-if="overview.events.length === 0" class="mt-3 text-sm text-(--wh-text-muted)">
              Chưa có sự kiện nào (dạm ngõ, ăn hỏi, tiệc…). Thêm sự kiện để mời khách theo từng lễ.
            </p>
            <ul v-else class="mt-3 divide-y divide-(--wh-border)">
              <li v-for="event in overview.events" :key="event.id" class="py-3">
                <p class="font-semibold">
                  {{ event.title }}
                  <UBadge color="neutral" variant="soft" class="ml-1">{{ eventKindLabel(event.kind) }}</UBadge>
                </p>
                <p class="text-sm text-(--wh-text-muted)">
                  {{ formatDateTime(event.startsAt) }}
                  <template v-if="event.lunarDateText"> · {{ event.lunarDateText }}</template>
                  <template v-if="event.venueName"> · {{ event.venueName }}</template>
                </p>
              </li>
            </ul>
            <div v-if="(overview.guests.rsvpByEvent?.length ?? 0) > 0" class="mt-4">
              <h3 class="font-semibold">Khách xác nhận theo sự kiện</h3>
              <p class="mt-1 text-sm text-(--wh-text-muted)">
                Tổng {{ overview.guests.households ?? 0 }} hộ ·
                {{ overview.guests.invitedPeople ?? 0 }} người được mời
              </p>
              <ul class="mt-2 space-y-1 text-sm">
                <li v-for="row in overview.guests.rsvpByEvent ?? []" :key="row.eventId" class="flex flex-wrap justify-between gap-2">
                  <span>{{ eventTitle(row.eventId) }}</span>
                  <span class="tabular-nums text-(--wh-text-muted)">
                    Tham dự {{ row.attending ?? 0 }} · Từ chối {{ row.declined ?? 0 }} · Chưa trả lời {{ row.pending ?? 0 }}
                  </span>
                </li>
              </ul>
            </div>
          </section>

          <!-- Upcoming checklist + vendors -->
          <div class="space-y-6">
            <section class="wh-card" aria-labelledby="sap-toi-heading">
              <h2 id="sap-toi-heading" class="text-lg font-bold">Việc sắp tới</h2>
              <p v-if="(overview.checklist.upcoming?.length ?? 0) === 0" class="mt-3 text-sm text-(--wh-text-muted)">
                Chưa có việc nào sắp đến hạn. Áp dụng mẫu checklist theo vùng miền/tôn giáo để bắt đầu.
              </p>
              <ul v-else class="mt-3 space-y-2 text-sm">
                <li v-for="item in overview.checklist.upcoming ?? []" :key="item.id" class="flex flex-wrap justify-between gap-2">
                  <span>{{ item.title }}</span>
                  <span :class="(daysUntil(item.dueDate) ?? 0) < 0 ? 'font-medium text-(--wh-status-danger)' : 'text-(--wh-text-muted)'">
                    {{ formatDate(item.dueDate) }}
                  </span>
                </li>
              </ul>
            </section>

            <section class="wh-card" aria-labelledby="ncc-heading">
              <div class="flex items-center justify-between gap-2">
                <h2 id="ncc-heading" class="text-lg font-bold">Nhà cung cấp</h2>
                <UButton :to="`/ke-hoach/${projectId}/nha-cung-cap`" color="neutral" variant="soft" size="sm">Theo dõi</UButton>
              </div>
              <p class="mt-2 text-sm text-(--wh-text-muted)">
                Đang theo dõi {{ overview.vendors.total ?? 0 }} hạng mục.
              </p>
              <template v-if="missingVendors.length > 0">
                <p class="mt-2 text-sm font-medium">Chưa có nhà cung cấp:</p>
                <ul class="mt-1 flex flex-wrap gap-1.5">
                  <li v-for="name in missingVendors" :key="name">
                    <UBadge color="warning" variant="soft">{{ name }}</UBadge>
                  </li>
                </ul>
              </template>
            </section>
          </div>
        </div>

        <!-- Reminders + exports -->
        <div class="grid items-start gap-6 lg:grid-cols-2">
          <section class="wh-card" aria-labelledby="nhac-viec-heading">
            <div class="flex items-center justify-between gap-2">
              <h2 id="nhac-viec-heading" class="text-lg font-bold">Nhắc việc sắp tới</h2>
              <UButton color="neutral" variant="soft" size="sm" :loading="runningReminders" @click="runReminders">
                Tạo nhắc trong 14 ngày
              </UButton>
            </div>
            <UAlert v-if="remindersError" color="error" variant="soft" :title="remindersError" class="mt-3" role="alert" />
            <p v-else-if="reminders.length === 0" class="mt-3 text-sm text-(--wh-text-muted)">
              Chưa có nhắc việc nào sắp tới.
            </p>
            <ul v-else class="mt-3 space-y-2 text-sm">
              <li v-for="(item, index) in reminders" :key="index" class="flex flex-wrap justify-between gap-2">
                <span>{{ item.title }}</span>
                <span class="text-(--wh-text-muted)">
                  {{ formatDate(item.dueDate) }}
                  <template v-if="item.daysLeft !== null && item.daysLeft !== undefined">
                    · còn {{ item.daysLeft }} ngày
                  </template>
                </span>
              </li>
            </ul>
          </section>

          <section class="wh-card" aria-labelledby="xuat-heading">
            <h2 id="xuat-heading" class="text-lg font-bold">Xuất dữ liệu</h2>
            <p class="mt-1 text-sm text-(--wh-text-muted)">
              Tải kế hoạch, khách mời, sơ đồ bàn và ngân sách để in hoặc gửi gia đình.
            </p>
            <ul class="mt-3 space-y-2">
              <li v-for="entry in exportKinds" :key="entry.kind" class="flex flex-wrap items-center justify-between gap-2">
                <span class="text-sm font-medium">{{ entry.label }}</span>
                <span class="flex gap-1.5">
                  <UButton
                    v-for="format in exportFormats"
                    :key="format"
                    color="neutral"
                    variant="soft"
                    size="xs"
                    :loading="downloading === `${entry.kind}-${format}`"
                    @click="onExport(entry.kind, format)"
                  >
                    {{ format.toUpperCase() }}
                  </UButton>
                </span>
              </li>
            </ul>
          </section>
        </div>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
