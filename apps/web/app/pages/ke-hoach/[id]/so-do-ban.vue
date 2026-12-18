<script setup lang="ts">
import type {
  GuestHousehold,
  PlanTable,
  TablePlan,
  TableScenarios,
  WeddingEvent,
} from '~/types/planning';

// Seating (feature 23): scenario-based table counts, then assign
// households to tables by select or drag-and-drop, with capacity
// warnings. The whole plan is saved with one PUT.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Sơ đồ bàn tiệc', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);
const { download, downloading } = useExportDownload(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const [plans, households, events] = await Promise.all([
    api.get<TablePlan[]>(`${basePath}/table-plans`),
    api.get<GuestHousehold[]>(`${basePath}/guest-households`).catch(() => []),
    api.get<WeddingEvent[]>(`${basePath}/events`).catch(() => []),
  ]);
  return { plans, households, events };
});

const householdById = computed(() => {
  const map = new Map<string, GuestHousehold>();
  for (const household of data.value?.households ?? []) map.set(household.id, household);
  return map;
});
const householdPeople = (id: string) => householdById.value.get(id)?.invitedCount ?? 1;
const eventTitle = (id?: string | null) =>
  data.value?.events.find((event) => event.id === id)?.title ?? 'Chưa gắn sự kiện';

// --- Working copy of the selected plan -----------------------------------
const selectedPlanId = ref<string | null>(null);
const draft = ref<TablePlan | null>(null);
const dirty = ref(false);
const saving = ref(false);

watch(
  () => data.value?.plans,
  (plans) => {
    if (!plans || plans.length === 0) {
      draft.value = null;
      selectedPlanId.value = null;
      return;
    }
    const current = plans.find((plan) => plan.id === selectedPlanId.value) ?? plans[0];
    if (current) selectPlan(current, true);
  },
);

function selectPlan(plan: TablePlan, force = false) {
  if (!force && dirty.value && !window.confirm('Sơ đồ đang sửa chưa lưu. Chuyển sơ đồ khác và bỏ thay đổi?')) {
    return;
  }
  selectedPlanId.value = plan.id;
  draft.value = JSON.parse(JSON.stringify(plan)) as TablePlan;
  dirty.value = false;
}

const assignedIds = computed(() => {
  const ids = new Set<string>();
  for (const table of draft.value?.tables ?? []) {
    for (const id of table.householdIds) ids.add(id);
  }
  return ids;
});

const relevantHouseholds = computed(() => {
  const households = data.value?.households ?? [];
  const eventId = draft.value?.eventId;
  if (!eventId) return households;
  return households.filter((h) => (h.eventIds ?? []).includes(eventId));
});

const unassigned = computed(() =>
  relevantHouseholds.value.filter((h) => !assignedIds.value.has(h.id)),
);

const tablePeople = (table: PlanTable) =>
  table.householdIds.reduce((sum, id) => sum + householdPeople(id), 0);

function touch() {
  dirty.value = true;
}

function addTable() {
  if (!draft.value) return;
  const index = draft.value.tables.length;
  draft.value.tables.push({
    name: `Bàn ${index + 1}`,
    capacity: draft.value.seatsPerTable ?? 10,
    x: index % 5,
    y: Math.floor(index / 5),
    householdIds: [],
  });
  touch();
}

function removeTable(index: number) {
  if (!draft.value) return;
  const table = draft.value.tables[index];
  if (table && table.householdIds.length > 0 && !window.confirm(`Bàn "${table.name}" đang có khách. Xoá bàn và đưa khách về danh sách chưa xếp?`)) return;
  draft.value.tables.splice(index, 1);
  touch();
}

function assignHousehold(table: PlanTable, householdId: string) {
  if (!householdId || !draft.value) return;
  for (const other of draft.value.tables) {
    other.householdIds = other.householdIds.filter((id) => id !== householdId);
  }
  table.householdIds.push(householdId);
  touch();
}

function unassignHousehold(table: PlanTable, householdId: string) {
  table.householdIds = table.householdIds.filter((id) => id !== householdId);
  touch();
}

// HTML5 drag-and-drop of household chips between tables.
const dragHouseholdId = ref<string | null>(null);
function onDrop(table: PlanTable) {
  if (dragHouseholdId.value) assignHousehold(table, dragHouseholdId.value);
  dragHouseholdId.value = null;
}

async function savePlan() {
  if (!draft.value) return;
  saving.value = true;
  try {
    await api.request(`${basePath}/table-plans/${draft.value.id}`, {
      method: 'PUT',
      body: {
        eventId: draft.value.eventId ?? undefined,
        name: draft.value.name,
        scenario: draft.value.scenario ?? undefined,
        seatsPerTable: draft.value.seatsPerTable ?? undefined,
        tables: draft.value.tables,
      },
    });
    dirty.value = false;
    toast.add({ title: 'Đã lưu sơ đồ bàn', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Lưu sơ đồ không thành công.'), color: 'error' });
  } finally {
    saving.value = false;
  }
}

async function deletePlan() {
  if (!draft.value) return;
  if (!window.confirm(`Xoá sơ đồ "${draft.value.name}"?`)) return;
  try {
    await api.request(`${basePath}/table-plans/${draft.value.id}`, { method: 'DELETE' });
    selectedPlanId.value = null;
    draft.value = null;
    dirty.value = false;
    toast.add({ title: 'Đã xoá sơ đồ bàn', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá không thành công.'), color: 'error' });
  }
}

// --- Scenarios + create ---------------------------------------------------
const scenarioForm = reactive({ eventId: '', seatsPerTable: 10 as string | number });
const scenarios = ref<TableScenarios | null>(null);
const scenarioError = ref<string | null>(null);
const computing = ref(false);
const creating = ref(false);

watch(
  () => data.value?.events,
  (events) => {
    if (!scenarioForm.eventId && events && events.length > 0) {
      scenarioForm.eventId = events[0]?.id ?? '';
    }
  },
);

async function computeScenarios() {
  scenarioError.value = null;
  if (!scenarioForm.eventId) {
    scenarioError.value = 'Hãy tạo sự kiện trước, rồi tính số bàn theo sự kiện đó.';
    return;
  }
  computing.value = true;
  try {
    scenarios.value = await api.post<TableScenarios>(
      `${basePath}/table-plans/scenarios`,
      {
        eventId: scenarioForm.eventId,
        seatsPerTable: optionalNumber(scenarioForm.seatsPerTable) ?? 10,
      },
    );
  } catch (err) {
    scenarioError.value = errorMessage(err, 'Tính kịch bản bàn không thành công.');
  } finally {
    computing.value = false;
  }
}

async function createFromScenario(scenario: 'expected' | 'guaranteed' | 'reserve') {
  if (!scenarios.value) return;
  const seats = optionalNumber(scenarioForm.seatsPerTable) ?? 10;
  const tableCount = scenarios.value[scenario].tables;
  const tables: PlanTable[] = Array.from({ length: tableCount }, (_, index) => ({
    name: `Bàn ${index + 1}`,
    capacity: seats,
    x: index % 5,
    y: Math.floor(index / 5),
    householdIds: [],
  }));
  creating.value = true;
  try {
    const created = await api.post<TablePlan>(`${basePath}/table-plans`, {
      eventId: scenarioForm.eventId,
      name: `${scenarioLabel(scenario)} — ${eventTitle(scenarioForm.eventId)}`,
      scenario,
      seatsPerTable: seats,
      tables,
    });
    selectedPlanId.value = created.id;
    toast.add({ title: 'Đã tạo sơ đồ bàn', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Tạo sơ đồ không thành công.'), color: 'error' });
  } finally {
    creating.value = false;
  }
}

async function createEmptyPlan() {
  creating.value = true;
  try {
    const created = await api.post<TablePlan>(`${basePath}/table-plans`, {
      eventId: optionalText(scenarioForm.eventId),
      name: 'Sơ đồ bàn mới',
      scenario: 'expected',
      seatsPerTable: optionalNumber(scenarioForm.seatsPerTable) ?? 10,
      tables: [],
    });
    selectedPlanId.value = created.id;
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Tạo sơ đồ không thành công.'), color: 'error' });
  } finally {
    creating.value = false;
  }
}

async function onExport(format: 'csv' | 'xlsx' | 'pdf') {
  try {
    await download('seating', format);
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xuất file không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được sơ đồ bàn." @retry="refresh">
      <div v-if="data" class="space-y-6">
        <!-- Scenarios -->
        <section class="wh-card" aria-labelledby="scenario-heading">
          <h2 id="scenario-heading" class="text-lg font-bold">Tính số bàn theo kịch bản khách</h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Dựa trên khách được mời và xác nhận tham dự của sự kiện: dự kiến,
            chắc chắn (đã xác nhận) và dự phòng.
          </p>
          <UAlert v-if="scenarioError" color="error" variant="soft" :title="scenarioError" class="mt-3" role="alert" />
          <form class="mt-4 flex flex-wrap items-end gap-3" @submit.prevent="computeScenarios">
            <div class="min-w-56">
              <label class="wh-label" for="sc-event">Sự kiện</label>
              <select id="sc-event" v-model="scenarioForm.eventId" class="wh-input">
                <option value="">Chọn sự kiện</option>
                <option v-for="event in data.events" :key="event.id" :value="event.id">{{ event.title }}</option>
              </select>
            </div>
            <div class="w-36">
              <label class="wh-label" for="sc-seats">Ghế mỗi bàn</label>
              <input id="sc-seats" v-model="scenarioForm.seatsPerTable" class="wh-input" type="number" min="1" max="30" />
            </div>
            <UButton type="submit" color="primary" :loading="computing" :disabled="computing">Tính số bàn</UButton>
            <UButton color="neutral" variant="soft" :loading="creating" @click="createEmptyPlan">
              Tạo sơ đồ trống
            </UButton>
          </form>
          <div v-if="scenarios" class="mt-4">
            <p v-if="scenarios.basis" class="text-sm text-(--wh-text-muted)">{{ scenarios.basis }}</p>
            <div class="mt-3 grid gap-4 sm:grid-cols-3">
              <div
                v-for="key in (['expected', 'guaranteed', 'reserve'] as const)"
                :key="key"
                class="rounded-2xl border border-(--wh-border) bg-(--wh-surface-muted) p-4"
              >
                <p class="font-semibold">{{ scenarioLabel(key) }}</p>
                <p class="mt-1 text-sm text-(--wh-text-muted)">
                  <span class="tabular-nums">{{ scenarios[key].people }}</span> người ·
                  <span class="tabular-nums">{{ scenarios[key].tables }}</span> bàn
                </p>
                <UButton color="primary" variant="soft" size="sm" class="mt-3" :loading="creating" @click="createFromScenario(key)">
                  Tạo sơ đồ {{ scenarios[key].tables }} bàn
                </UButton>
              </div>
            </div>
          </div>
        </section>

        <!-- Plan picker -->
        <section aria-labelledby="plans-heading">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 id="plans-heading" class="text-lg font-bold">Sơ đồ bàn đã tạo</h2>
            <span class="flex gap-1.5">
              <UButton
                v-for="format in (['csv', 'xlsx', 'pdf'] as const)"
                :key="format"
                color="neutral"
                variant="soft"
                size="xs"
                :loading="downloading === `seating-${format}`"
                @click="onExport(format)"
              >
                Xuất {{ format.toUpperCase() }}
              </UButton>
            </span>
          </div>
          <p
            v-if="data.plans.length === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Chưa có sơ đồ bàn nào. Tính kịch bản ở trên rồi tạo sơ đồ, hoặc tạo sơ đồ trống.
          </p>
          <ul v-else class="mt-3 flex flex-wrap gap-2">
            <li v-for="plan in data.plans" :key="plan.id">
              <button
                type="button"
                class="rounded-xl border px-4 py-2 text-left text-sm"
                :class="
                  plan.id === selectedPlanId
                    ? 'border-(--wh-brand) bg-(--wh-brand-soft) font-semibold text-(--wh-brand)'
                    : 'border-(--wh-border) bg-(--wh-surface) hover:border-(--wh-brand)'
                "
                @click="selectPlan(plan)"
              >
                {{ plan.name }}
                <span class="block text-xs font-normal text-(--wh-text-muted)">
                  {{ scenarioLabel(plan.scenario) }} · {{ eventTitle(plan.eventId) }} ·
                  {{ plan.tables.length }} bàn
                </span>
              </button>
            </li>
          </ul>
        </section>

        <!-- Editor -->
        <section v-if="draft" class="space-y-4" aria-labelledby="editor-heading">
          <div class="wh-card">
            <div class="flex flex-wrap items-end gap-3">
              <div class="min-w-56 flex-1">
                <label class="wh-label" for="plan-name">Tên sơ đồ</label>
                <input id="plan-name" v-model="draft.name" class="wh-input" type="text" @input="touch" />
              </div>
              <div class="w-36">
                <label class="wh-label" for="plan-seats">Ghế mỗi bàn</label>
                <input id="plan-seats" v-model.number="draft.seatsPerTable" class="wh-input" type="number" min="1" max="30" @input="touch" />
              </div>
              <UButton color="neutral" variant="soft" @click="addTable">Thêm bàn</UButton>
              <UButton color="primary" :loading="saving" :disabled="!dirty" @click="savePlan">
                {{ dirty ? 'Lưu sơ đồ' : 'Đã lưu' }}
              </UButton>
              <UButton color="error" variant="soft" @click="deletePlan">Xoá sơ đồ</UButton>
            </div>
            <p class="mt-3 text-sm text-(--wh-text-muted)">
              Kéo thả thẻ hộ khách giữa các bàn, hoặc dùng ô chọn trong từng bàn.
              Còn <strong class="tabular-nums">{{ unassigned.length }}</strong> hộ chưa xếp chỗ
              <template v-if="unassigned.length > 0">
                : {{ unassigned.map((h) => h.name).join(', ') }}
              </template>
            </p>
          </div>

          <p
            v-if="draft.tables.length === 0"
            class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Sơ đồ chưa có bàn nào. Bấm “Thêm bàn” để bắt đầu xếp khách.
          </p>
          <div v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <article
              v-for="(table, index) in draft.tables"
              :key="table.id ?? index"
              class="rounded-2xl border bg-(--wh-surface) p-4"
              :class="tablePeople(table) > table.capacity ? 'border-(--wh-status-danger)' : 'border-(--wh-border)'"
              @dragover.prevent
              @drop.prevent="onDrop(table)"
            >
              <div class="flex items-center gap-2">
                <input
                  v-model="table.name"
                  class="wh-input font-semibold"
                  type="text"
                  :aria-label="`Tên bàn ${index + 1}`"
                  @input="touch"
                />
                <label class="flex shrink-0 items-center gap-1 text-sm text-(--wh-text-muted)">
                  Sức chứa
                  <input
                    v-model.number="table.capacity"
                    class="wh-input w-16"
                    type="number"
                    min="1"
                    :aria-label="`Sức chứa ${table.name}`"
                    @input="touch"
                  />
                </label>
                <UButton color="error" variant="ghost" size="xs" @click="removeTable(index)">Xoá</UButton>
              </div>
              <p
                class="mt-2 text-sm tabular-nums"
                :class="tablePeople(table) > table.capacity ? 'font-semibold text-(--wh-status-danger)' : 'text-(--wh-text-muted)'"
              >
                {{ tablePeople(table) }}/{{ table.capacity }} người
                <template v-if="tablePeople(table) > table.capacity">
                  — vượt sức chứa {{ tablePeople(table) - table.capacity }} người
                </template>
              </p>
              <ul class="mt-2 flex flex-wrap gap-1.5">
                <li
                  v-for="householdId in table.householdIds"
                  :key="householdId"
                  draggable="true"
                  class="flex cursor-grab items-center gap-1 rounded-full bg-(--wh-brand-soft) py-1 pr-1 pl-3 text-sm"
                  @dragstart="dragHouseholdId = householdId"
                  @dragend="dragHouseholdId = null"
                >
                  {{ householdById.get(householdId)?.name ?? 'Hộ khách' }}
                  ({{ householdPeople(householdId) }})
                  <button
                    type="button"
                    class="rounded-full px-1.5 text-(--wh-brand) hover:bg-(--wh-surface)"
                    :aria-label="`Bỏ ${householdById.get(householdId)?.name ?? 'hộ khách'} khỏi ${table.name}`"
                    @click="unassignHousehold(table, householdId)"
                  >
                    ×
                  </button>
                </li>
                <li v-if="table.householdIds.length === 0" class="text-sm text-(--wh-text-muted)">
                  Chưa có khách — kéo thả vào đây
                </li>
              </ul>
              <select
                class="wh-input mt-3"
                :aria-label="`Thêm hộ khách vào ${table.name}`"
                @change="assignHousehold(table, ($event.target as HTMLSelectElement).value); ($event.target as HTMLSelectElement).value = ''"
              >
                <option value="">+ Thêm hộ khách…</option>
                <option v-for="household in unassigned" :key="household.id" :value="household.id">
                  {{ household.name }} ({{ household.invitedCount ?? 1 }} người)
                </option>
              </select>
            </article>
          </div>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
