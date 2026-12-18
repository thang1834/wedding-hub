<script setup lang="ts">
import { z } from 'zod';
import type { AppNotification, Organization } from '~/types/api';

// Dashboard shell (SPA, auth-guarded). GĐ0 scope: profile greeting,
// organization memberships, create-organization and notifications.
// Couple planning tools (checklist/guests/invitation) are GĐ1 and shown
// as honest empty states, never with placeholder data.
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

const upcomingFeatures = [
  {
    icon: 'i-lucide-list-checks',
    title: 'Checklist cưới',
    text: 'Việc cần làm theo nghi lễ và vùng miền, kèm hạn chót và người phụ trách.',
  },
  {
    icon: 'i-lucide-users',
    title: 'Khách mời & RSVP',
    text: 'Danh sách khách theo hộ, xác nhận tham dự theo từng lễ.',
  },
  {
    icon: 'i-lucide-mail-heart',
    title: 'Thiệp online',
    text: 'Thiệp và website cưới gửi qua Zalo, khách mở không cần tài khoản.',
  },
];
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <h1 class="text-3xl font-bold">
      Xin chào{{ auth.user ? `, ${auth.user.displayName}` : '' }}
    </h1>
    <p class="mt-1 text-(--wh-text-muted)">
      Bảng điều khiển Wedding Hub — giai đoạn nền tảng.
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

      <!-- Upcoming couple tools (GĐ1) -->
      <section aria-labelledby="sap-mo-heading" class="mt-10">
        <h2 id="sap-mo-heading" class="text-xl font-bold">
          Sắp mở cho cặp đôi (giai đoạn tiếp theo)
        </h2>
        <div class="mt-4 grid gap-4 sm:grid-cols-3">
          <article
            v-for="feature in upcomingFeatures"
            :key="feature.title"
            class="rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-5"
          >
            <UIcon :name="feature.icon" class="size-7 text-(--wh-text-muted)" aria-hidden="true" />
            <h3 class="mt-3 font-semibold">{{ feature.title }}</h3>
            <p class="mt-1 text-sm text-(--wh-text-muted)">{{ feature.text }}</p>
            <UBadge color="neutral" variant="soft" class="mt-3">Sắp ra mắt</UBadge>
          </article>
        </div>
      </section>
    </template>
  </div>
</template>
