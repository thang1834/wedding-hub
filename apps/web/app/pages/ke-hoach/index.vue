<script setup lang="ts">
import type { LunarCalendarResponse, WeddingProject } from '~/types/planning';

// My wedding projects (features 15–16): list + create. Creating a
// project is the entry point to checklist, guests, budget and the
// public wedding page.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Kế hoạch cưới của tôi', robots: 'noindex' });

const api = useApi();
const toast = useToast();

const { data: projects, loading, error, refresh } = useSectionData(() =>
  api.get<WeddingProject[]>('/wedding-projects'),
);

const form = reactive({
  title: '',
  groomName: '',
  brideName: '',
  weddingDate: '',
  region: 'mien-bac',
  religion: 'khong',
  scale: 'vua',
  budgetTotal: '' as string | number,
});
const formError = ref<string | null>(null);
const creating = ref(false);
const lunarHint = ref<string | null>(null);

// Show the lunar equivalent as soon as a wedding date is picked, so
// couples planning by the lunar calendar can sanity-check the day.
watch(
  () => form.weddingDate,
  async (date) => {
    lunarHint.value = null;
    if (!date) return;
    try {
      const result = await api.get<LunarCalendarResponse>('/calendar/lunar', {
        query: { date },
      });
      lunarHint.value = `${lunarText(result.lunar)}${result.canChiYear ? ` (${result.canChiYear})` : ''}`;
    } catch {
      // The hint is decorative; the date itself still saves fine.
    }
  },
);

async function onCreate() {
  formError.value = null;
  if (!form.title.trim() || !form.groomName.trim() || !form.brideName.trim()) {
    formError.value = 'Vui lòng nhập tên kế hoạch, tên chú rể và tên cô dâu.';
    return;
  }
  creating.value = true;
  try {
    const created = await api.post<WeddingProject>('/wedding-projects', {
      title: form.title.trim(),
      groomName: form.groomName.trim(),
      brideName: form.brideName.trim(),
      weddingDate: optionalText(form.weddingDate),
      region: form.region,
      religion: form.religion,
      scale: form.scale,
      budgetTotal: optionalNumber(form.budgetTotal),
    });
    toast.add({ title: 'Đã tạo kế hoạch cưới', color: 'success' });
    await navigateTo(`/ke-hoach/${created.id}`);
  } catch (err) {
    formError.value = errorMessage(err, 'Tạo kế hoạch không thành công.');
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <h1 class="text-3xl font-bold">Kế hoạch cưới của tôi</h1>
    <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
      Mỗi kế hoạch gồm checklist theo nghi lễ, ngân sách, danh sách khách
      mời, sơ đồ bàn, trang cưới và thiệp online gửi qua Zalo.
    </p>

    <div class="mt-8 grid items-start gap-6 lg:grid-cols-5">
      <section aria-labelledby="danh-sach-heading" class="lg:col-span-3">
        <h2 id="danh-sach-heading" class="text-xl font-bold">Kế hoạch của bạn</h2>
        <div class="mt-4">
          <PlanningState
            :loading="loading"
            :error="error"
            :empty="(projects?.length ?? 0) === 0"
            empty-text="Bạn chưa có kế hoạch cưới nào. Hãy tạo kế hoạch đầu tiên ở biểu mẫu bên cạnh."
            error-fallback="Không tải được danh sách kế hoạch."
            @retry="refresh"
          >
            <ul class="space-y-3">
              <li v-for="project in projects ?? []" :key="project.id">
                <NuxtLink
                  :to="`/ke-hoach/${project.id}`"
                  class="block rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 transition hover:border-(--wh-brand)"
                >
                  <span class="flex flex-wrap items-center gap-2">
                    <span class="text-lg font-semibold">{{ project.title }}</span>
                    <UBadge v-if="project.myRole" color="primary" variant="soft">
                      {{ roleLabel(project.myRole) }}
                    </UBadge>
                  </span>
                  <span class="mt-1 block text-sm text-(--wh-text-muted)">
                    {{ project.groomName }} &amp; {{ project.brideName }}
                    <template v-if="project.weddingDate">
                      · {{ formatDate(project.weddingDate) }}
                      <template
                        v-if="
                          daysUntil(project.weddingDate) !== null &&
                          (daysUntil(project.weddingDate) ?? -1) >= 0
                        "
                      >
                        (còn {{ daysUntil(project.weddingDate) }} ngày)
                      </template>
                    </template>
                    <template v-else> · chưa chốt ngày cưới</template>
                  </span>
                  <span class="mt-1 block text-sm text-(--wh-text-muted)">
                    {{ regionLabel(project.region) }} ·
                    {{ religionLabel(project.religion) }} ·
                    quy mô {{ scaleLabel(project.scale).toLowerCase() }}
                  </span>
                </NuxtLink>
              </li>
            </ul>
          </PlanningState>
        </div>
      </section>

      <section aria-labelledby="tao-moi-heading" class="wh-card lg:col-span-2">
        <h2 id="tao-moi-heading" class="text-xl font-bold">Tạo kế hoạch mới</h2>
        <UAlert
          v-if="formError"
          color="error"
          variant="soft"
          icon="i-lucide-circle-alert"
          :title="formError"
          class="mt-4"
          role="alert"
        />
        <form class="mt-4 space-y-4" novalidate @submit.prevent="onCreate">
          <div>
            <label class="wh-label" for="title">Tên kế hoạch *</label>
            <input
              id="title"
              v-model="form.title"
              class="wh-input"
              type="text"
              placeholder="Ví dụ: Đám cưới Minh & Lan"
            />
          </div>
          <div class="grid gap-4 sm:grid-cols-2">
            <div>
              <label class="wh-label" for="groomName">Tên chú rể *</label>
              <input id="groomName" v-model="form.groomName" class="wh-input" type="text" />
            </div>
            <div>
              <label class="wh-label" for="brideName">Tên cô dâu *</label>
              <input id="brideName" v-model="form.brideName" class="wh-input" type="text" />
            </div>
          </div>
          <div>
            <label class="wh-label" for="weddingDate">Ngày cưới (dương lịch)</label>
            <input id="weddingDate" v-model="form.weddingDate" class="wh-input" type="date" />
            <p v-if="lunarHint" class="mt-1 text-sm text-(--wh-text-muted)">
              Tương ứng: {{ lunarHint }}
            </p>
          </div>
          <div class="grid gap-4 sm:grid-cols-3">
            <div>
              <label class="wh-label" for="region">Vùng miền</label>
              <select id="region" v-model="form.region" class="wh-input">
                <option v-for="o in regionOptions" :key="o.value" :value="o.value">
                  {{ o.label }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="religion">Tôn giáo</label>
              <select id="religion" v-model="form.religion" class="wh-input">
                <option v-for="o in religionOptions" :key="o.value" :value="o.value">
                  {{ o.label }}
                </option>
              </select>
            </div>
            <div>
              <label class="wh-label" for="scale">Quy mô</label>
              <select id="scale" v-model="form.scale" class="wh-input">
                <option v-for="o in scaleOptions" :key="o.value" :value="o.value">
                  {{ o.label }}
                </option>
              </select>
            </div>
          </div>
          <div>
            <label class="wh-label" for="budgetTotal">Ngân sách dự kiến (VNĐ)</label>
            <input
              id="budgetTotal"
              v-model="form.budgetTotal"
              class="wh-input"
              type="number"
              min="0"
              step="100000"
              placeholder="Ví dụ: 300000000"
            />
          </div>
          <UButton type="submit" color="primary" :loading="creating" :disabled="creating">
            Tạo kế hoạch
          </UButton>
        </form>
      </section>
    </div>
  </div>
</template>
