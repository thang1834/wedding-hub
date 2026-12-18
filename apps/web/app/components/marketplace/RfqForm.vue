<script setup lang="ts">
// Request-for-quote form shared by the marketplace listing (multi-vendor)
// and the vendor detail page (single vendor). One submission creates one
// quote request fanned out to every selected vendor organisation.
const props = withDefaults(
  defineProps<{
    vendors: Array<{ organizationId: string; name: string }>;
    defaultCategory?: string;
    defaultProvince?: string;
  }>(),
  { defaultCategory: '', defaultProvince: '' },
);
const emit = defineEmits<{ sent: [] }>();

const api = useApi();
const auth = useAuthStore();
const route = useRoute();
const toast = useToast();
const { categories, provinces } = useReferenceData();
const {
  projects,
  selectedProjectId,
  loading: projectsLoading,
  load: loadProjects,
} = useMyProjects();

const form = reactive({
  category: props.defaultCategory,
  eventDate: '',
  province: props.defaultProvince,
  venue: '',
  guestCount: '' as string | number,
  budgetMinVnd: '' as string | number,
  budgetMaxVnd: '' as string | number,
  needs: '',
  sharePhone: false,
});
const formError = ref<string | null>(null);
const sending = ref(false);
const sent = ref(false);

onMounted(() => {
  if (auth.isSignedIn) loadProjects();
});

async function onSubmit() {
  formError.value = null;
  if (isDemoMode()) {
    toast.add({
      title: 'Bản demo: yêu cầu báo giá không được gửi',
      description: 'Nhà cung cấp trên trang này là dữ liệu mẫu.',
      color: 'warning',
    });
    return;
  }
  if (!auth.isSignedIn) {
    await navigateTo({
      path: '/dang-nhap',
      query: { redirect: route.fullPath },
    });
    return;
  }
  if (props.vendors.length === 0) {
    formError.value = 'Hãy chọn ít nhất một nhà cung cấp để xin báo giá.';
    return;
  }
  if (!selectedProjectId.value) {
    formError.value =
      'Bạn chưa có kế hoạch cưới. Hãy tạo kế hoạch trước khi xin báo giá.';
    return;
  }
  if (!form.category) {
    formError.value = 'Hãy chọn hạng mục dịch vụ cần báo giá.';
    return;
  }
  if (!form.eventDate) {
    formError.value =
      'Hãy chọn ngày tổ chức — nhà cung cấp cần ngày để kiểm tra lịch trống.';
    return;
  }
  const budgetMin = optionalNumber(form.budgetMinVnd);
  const budgetMax = optionalNumber(form.budgetMaxVnd);
  if (budgetMin !== undefined && budgetMax !== undefined && budgetMin > budgetMax) {
    formError.value = 'Ngân sách tối thiểu không được lớn hơn ngân sách tối đa.';
    return;
  }
  sending.value = true;
  try {
    await api.post('/quote-requests', {
      weddingProjectId: selectedProjectId.value,
      vendorOrganizationIds: props.vendors.map((vendor) => vendor.organizationId),
      category: form.category,
      eventDate: optionalText(form.eventDate),
      province: optionalText(form.province),
      venue: optionalText(form.venue),
      guestCount: optionalNumber(form.guestCount),
      budgetMinVnd: budgetMin,
      budgetMaxVnd: budgetMax,
      needs: optionalText(form.needs),
      sharePhone: form.sharePhone,
    });
    sent.value = true;
    toast.add({
      title: 'Đã gửi yêu cầu báo giá',
      description: `Đã gửi tới ${props.vendors.length} nhà cung cấp.`,
      color: 'success',
    });
    emit('sent');
  } catch (err) {
    formError.value = errorMessage(err, 'Gửi yêu cầu báo giá không thành công.');
  } finally {
    sending.value = false;
  }
}
</script>

<template>
  <div>
    <UAlert
      v-if="sent"
      color="success"
      variant="soft"
      icon="i-lucide-circle-check"
      title="Đã gửi yêu cầu báo giá"
      description="Nhà cung cấp sẽ phản hồi kèm báo giá chi tiết. Bạn theo dõi và so sánh các báo giá trong mục Yêu cầu báo giá."
      :actions="[
        { label: 'Xem yêu cầu báo giá của tôi', to: '/ke-hoach/yeu-cau-bao-gia' },
      ]"
    />
    <form v-else class="space-y-4" @submit.prevent="onSubmit">
      <p class="text-sm text-(--wh-text-muted)">
        Gửi tới
        <strong class="text-(--wh-text)">{{ vendors.length }} nhà cung cấp</strong><template v-if="vendors.length > 0">: {{ vendors.map((v) => v.name).join(', ') }}</template>.
        Số điện thoại của bạn chỉ được chia sẻ khi bạn đồng ý ở dưới.
      </p>

      <UAlert
        v-if="!auth.isSignedIn"
        color="warning"
        variant="soft"
        icon="i-lucide-lock"
        title="Hãy đăng nhập để gửi yêu cầu báo giá"
        :actions="[
          {
            label: 'Đăng nhập',
            to: { path: '/dang-nhap', query: { redirect: route.fullPath } },
          },
        ]"
      />
      <UAlert
        v-else-if="!projectsLoading && projects.length === 0"
        color="warning"
        variant="soft"
        icon="i-lucide-calendar-heart"
        title="Bạn chưa có kế hoạch cưới"
        description="Yêu cầu báo giá gắn với một kế hoạch cưới để nhà cung cấp biết ngày cưới và ngân sách của bạn."
        :actions="[{ label: 'Tạo kế hoạch cưới', to: '/ke-hoach' }]"
      />

      <div v-if="auth.isSignedIn && projects.length > 0">
        <label class="wh-label" for="rfq-project">Kế hoạch cưới</label>
        <select id="rfq-project" v-model="selectedProjectId" class="wh-input">
          <option v-for="project in projects" :key="project.id" :value="project.id">
            {{ project.title }}
          </option>
        </select>
      </div>

      <div class="grid gap-4 sm:grid-cols-2">
        <div>
          <label class="wh-label" for="rfq-category">Hạng mục dịch vụ *</label>
          <select id="rfq-category" v-model="form.category" class="wh-input">
            <option value="">Chọn hạng mục</option>
            <option
              v-for="category in categories.data.value ?? []"
              :key="category.code"
              :value="category.code"
            >
              {{ category.nameVi }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="rfq-date">Ngày tổ chức *</label>
          <input id="rfq-date" v-model="form.eventDate" type="date" class="wh-input" />
        </div>
        <div>
          <label class="wh-label" for="rfq-province">Tỉnh / thành</label>
          <select id="rfq-province" v-model="form.province" class="wh-input">
            <option value="">Chưa xác định</option>
            <option
              v-for="province in provinces.data.value ?? []"
              :key="province.code"
              :value="province.code"
            >
              {{ province.nameVi }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="rfq-venue">Địa điểm tổ chức</label>
          <input
            id="rfq-venue"
            v-model="form.venue"
            type="text"
            class="wh-input"
            placeholder="Ví dụ: nhà hàng, tư gia…"
          />
        </div>
        <div>
          <label class="wh-label" for="rfq-guests">Số khách dự kiến</label>
          <input
            id="rfq-guests"
            v-model="form.guestCount"
            type="number"
            min="0"
            inputmode="numeric"
            class="wh-input"
          />
        </div>
        <div class="grid grid-cols-2 gap-2">
          <div>
            <label class="wh-label" for="rfq-budget-min">Ngân sách từ (₫)</label>
            <input
              id="rfq-budget-min"
              v-model="form.budgetMinVnd"
              type="number"
              min="0"
              inputmode="numeric"
              class="wh-input"
            />
          </div>
          <div>
            <label class="wh-label" for="rfq-budget-max">Đến (₫)</label>
            <input
              id="rfq-budget-max"
              v-model="form.budgetMaxVnd"
              type="number"
              min="0"
              inputmode="numeric"
              class="wh-input"
            />
          </div>
        </div>
      </div>

      <div>
        <label class="wh-label" for="rfq-needs">Nhu cầu cụ thể</label>
        <textarea
          id="rfq-needs"
          v-model="form.needs"
          rows="3"
          class="wh-input"
          placeholder="Phong cách, số lượng, yêu cầu riêng… càng rõ nhà cung cấp báo giá càng sát."
        />
      </div>

      <label class="flex cursor-pointer items-start gap-2 text-sm">
        <input
          v-model="form.sharePhone"
          type="checkbox"
          class="mt-0.5 size-4 accent-(--wh-brand)"
        />
        <span>
          Đồng ý chia sẻ số điện thoại của tôi cho các nhà cung cấp này để họ
          liên hệ trực tiếp.
        </span>
      </label>

      <UAlert
        v-if="formError"
        color="error"
        variant="soft"
        icon="i-lucide-circle-alert"
        :title="formError"
        role="alert"
      />
      <UButton type="submit" color="primary" :loading="sending" :disabled="sending">
        Gửi yêu cầu báo giá
      </UButton>
    </form>
  </div>
</template>
