<script setup lang="ts">
import { z } from 'zod';
import type { AppNotification, Organization } from '~/types/api';

// Dashboard shell (SPA, auth-guarded): profile greeting, couple
// planning entry (GĐ1), organization memberships, create-organization
// and notifications.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Bảng điều khiển', robots: 'noindex' });

const auth = useAuthStore();
const api = useApi();
const toast = useToast();

const loading = ref(true);
const loadError = ref<string | null>(null);
const notifications = ref<AppNotification[]>([]);
const notificationsError = ref<string | null>(null);

async function loadDashboard() {
  loading.value = true;
  loadError.value = null;
  notificationsError.value = null;
  try {
    await auth.fetchMe();
  } catch (error) {
    loadError.value =
      error instanceof ApiError
        ? error.message
        : 'Không tải được thông tin tài khoản.';
  }
  try {
    notifications.value =
      await api.get<AppNotification[]>('/me/notifications');
  } catch (error) {
    notificationsError.value =
      error instanceof ApiError
        ? error.message
        : 'Không tải được thông báo.';
  }
  loading.value = false;
}

onMounted(loadDashboard);

// --- Create organization -------------------------------------------------
const kindOptions = [
  { label: 'Studio ảnh cưới', value: 'studio' },
  { label: 'Nhà hàng / sảnh tiệc', value: 'venue' },
  { label: 'Trang điểm', value: 'makeup' },
  { label: 'Wedding planner / trang trí', value: 'planner' },
  { label: 'Khác', value: 'other' },
];
const kindLabel = (kind?: string | null) =>
  kindOptions.find((option) => option.value === kind)?.label ?? kind ?? '';

const orgSchema = z.object({
  name: z
    .string()
    .trim()
    .min(2, 'Tên tổ chức tối thiểu 2 ký tự.')
    .max(150, 'Tên tổ chức tối đa 150 ký tự.'),
  kind: z.enum(['studio', 'venue', 'makeup', 'planner', 'other']),
});

const orgState = reactive({ name: '', kind: 'studio' });
const orgErrors = reactive<Record<string, string>>({});
const orgError = ref<string | null>(null);
const creatingOrg = ref(false);

async function onCreateOrganization() {
  orgError.value = null;
  for (const key of Object.keys(orgErrors)) delete orgErrors[key];

  const parsed = orgSchema.safeParse(orgState);
  if (!parsed.success) {
    Object.assign(orgErrors, fieldErrorsFromZod(parsed.error));
    return;
  }

  creatingOrg.value = true;
  try {
    const created = await api.post<{ organization: Organization }>(
      '/organizations',
      {
        name: parsed.data.name,
        kind: parsed.data.kind,
      },
    );
    const organization = created.organization;
    orgState.name = '';
    toast.add({
      title: 'Đã tạo tổ chức',
      description: `Tổ chức "${organization.name}" đã được tạo.`,
      color: 'success',
    });
    // Memberships come from /me, so refresh them after creating.
    await auth.fetchMe();
  } catch (error) {
    if (error instanceof ApiError) {
      orgError.value = error.message;
      for (const fieldError of error.fieldErrors) {
        orgErrors[fieldError.field] = fieldError.message;
      }
    } else {
      orgError.value = 'Tạo tổ chức không thành công. Vui lòng thử lại.';
    }
  } finally {
    creatingOrg.value = false;
  }
}

const roleLabel: Record<string, string> = {
  VENDOR_OWNER: 'Chủ tổ chức',
  VENDOR_MANAGER: 'Quản lý',
  VENDOR_STAFF: 'Nhân sự',
  FREELANCER: 'Nhân sự tự do',
};

function formatDateTime(iso?: string): string {
  if (!iso) return '';
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return '';
  return new Intl.DateTimeFormat('vi-VN', {
    dateStyle: 'short',
    timeStyle: 'short',
    timeZone: 'Asia/Saigon',
  }).format(date);
}

const planningFeatures = [
  {
    icon: 'i-lucide-list-checks',
    title: 'Checklist & ngân sách',
    text: 'Việc cần làm theo nghi lễ/vùng miền, ngân sách theo bên chi trả và sổ tiền mừng.',
    to: '/ke-hoach',
  },
  {
    icon: 'i-lucide-users',
    title: 'Khách mời & sơ đồ bàn',
    text: 'Danh sách khách theo hộ, xác nhận tham dự theo từng lễ và xếp bàn tiệc.',
    to: '/ke-hoach',
  },
  {
    icon: 'i-lucide-mail-heart',
    title: 'Trang cưới & thiệp online',
    text: 'Website cưới và link thiệp riêng cho từng hộ khách, gửi qua Zalo không cần tài khoản.',
    to: '/ke-hoach',
  },
];
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <h1 class="text-3xl font-bold">
      Xin chào{{ auth.user ? `, ${auth.user.displayName}` : '' }}
    </h1>
    <p class="mt-1 text-(--wh-text-muted)">
      Bảng điều khiển Wedding Hub — kế hoạch cưới cho cặp đôi và tổ chức nhà cung cấp.
    </p>

    <UAlert
      v-if="loadError"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="loadError"
      class="mt-6"
      role="alert"
      :actions="[{ label: 'Thử lại', onClick: loadDashboard }]"
    />

    <div v-if="loading" class="mt-8 space-y-4" aria-busy="true">
      <USkeleton class="h-32 w-full" />
      <USkeleton class="h-32 w-full" />
    </div>

    <template v-else>
      <div class="mt-8 grid gap-6 lg:grid-cols-2">
        <!-- Memberships -->
        <section
          aria-labelledby="to-chuc-heading"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-6"
        >
          <h2 id="to-chuc-heading" class="text-xl font-bold">Tổ chức của tôi</h2>
          <ul v-if="auth.memberships.length > 0" class="mt-4 space-y-3">
            <li
              v-for="membership in auth.memberships"
              :key="membership.id"
              class="flex flex-wrap items-center gap-2 rounded-xl bg-(--wh-surface-muted) px-4 py-3"
            >
              <span class="font-semibold">
                {{ membership.organizationName ?? 'Tổ chức' }}
              </span>
              <UBadge color="primary" variant="soft">
                {{ roleLabel[membership.role] ?? membership.role }}
              </UBadge>
              <UBadge v-if="membership.organizationKind" color="neutral" variant="soft">
                {{ kindLabel(membership.organizationKind) }}
              </UBadge>
              <span class="text-sm text-(--wh-text-muted)">
                Trạng thái: {{ membership.status }}
              </span>
            </li>
          </ul>
          <p v-else class="mt-4 text-(--wh-text-muted)">
            Bạn chưa thuộc tổ chức nào. Nếu bạn là nhà cung cấp dịch vụ cưới,
            hãy tạo tổ chức đầu tiên ở biểu mẫu bên cạnh.
          </p>
        </section>

        <!-- Create organization -->
        <section
          aria-labelledby="tao-to-chuc-heading"
          class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-6"
        >
          <h2 id="tao-to-chuc-heading" class="text-xl font-bold">
            Tạo tổ chức nhà cung cấp
          </h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Tổ chức là đơn vị vận hành của studio, nhà hàng hoặc ekip của bạn
            trên Wedding Hub.
          </p>

          <UAlert
            v-if="orgError"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="orgError"
            class="mt-4"
            role="alert"
          />

          <form class="mt-4 space-y-4" novalidate @submit.prevent="onCreateOrganization">
            <UFormField
              label="Tên tổ chức"
              name="name"
              required
              :error="orgErrors.name"
            >
              <UInput
                v-model="orgState.name"
                type="text"
                placeholder="Ví dụ: Studio Ánh Dương"
                class="w-full"
              />
            </UFormField>
            <UFormField label="Loại hình" name="kind" required :error="orgErrors.kind">
              <USelect
                v-model="orgState.kind"
                :items="kindOptions"
                class="w-full"
              />
            </UFormField>
            <UButton
              type="submit"
              color="primary"
              :loading="creatingOrg"
              :disabled="creatingOrg"
            >
              Tạo tổ chức
            </UButton>
          </form>
        </section>
      </div>

      <!-- Notifications -->
      <section
        aria-labelledby="thong-bao-heading"
        class="mt-6 rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-6"
      >
        <h2 id="thong-bao-heading" class="text-xl font-bold">Thông báo</h2>
        <UAlert
          v-if="notificationsError"
          color="error"
          variant="soft"
          icon="i-lucide-circle-alert"
          :title="notificationsError"
          class="mt-4"
          role="alert"
          :actions="[{ label: 'Thử lại', onClick: loadDashboard }]"
        />
        <ul v-else-if="notifications.length > 0" class="mt-4 divide-y divide-(--wh-border)">
          <li v-for="item in notifications" :key="item.id" class="py-3">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-semibold">{{ item.title }}</span>
              <UBadge
                :color="item.status === 'read' ? 'neutral' : 'primary'"
                variant="soft"
              >
                {{ item.status === 'read' ? 'Đã đọc' : 'Chưa đọc' }}
              </UBadge>
              <span class="text-sm text-(--wh-text-muted)">
                {{ formatDateTime(item.createdAt) }}
              </span>
            </div>
            <p v-if="item.body" class="mt-1 text-sm text-(--wh-text-muted)">
              {{ item.body }}
            </p>
          </li>
        </ul>
        <p v-else class="mt-4 text-(--wh-text-muted)">
          Chưa có thông báo nào. Thông báo về tài khoản và tổ chức của bạn sẽ
          xuất hiện tại đây.
        </p>
      </section>

      <!-- Couple planning (GĐ1) -->
      <section aria-labelledby="ke-hoach-heading" class="mt-10">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <h2 id="ke-hoach-heading" class="text-xl font-bold">
            Kế hoạch cưới cho cặp đôi
          </h2>
          <UButton to="/ke-hoach" color="primary" size="sm">
            Mở kế hoạch cưới của tôi
          </UButton>
        </div>
        <div class="mt-4 grid gap-4 sm:grid-cols-3">
          <NuxtLink
            v-for="feature in planningFeatures"
            :key="feature.title"
            :to="feature.to"
            class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 transition hover:border-(--wh-brand)"
          >
            <UIcon :name="feature.icon" class="size-7 text-(--wh-brand)" aria-hidden="true" />
            <h3 class="mt-3 font-semibold">{{ feature.title }}</h3>
            <p class="mt-1 text-sm text-(--wh-text-muted)">{{ feature.text }}</p>
            <span class="mt-3 inline-block text-sm font-medium text-(--wh-brand)">
              Bắt đầu →
            </span>
          </NuxtLink>
        </div>
      </section>

      <!-- AI assistant (GĐ5): grounds answers in the selected project -->
      <AiAssistantPanel class="mt-10" />
    </template>
  </div>
</template>
