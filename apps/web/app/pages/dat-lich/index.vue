<script setup lang="ts">
import type { Booking } from '~/types/booking';

// My bookings (GĐ3): every booking the signed-in user takes part in —
// as the couple (their wedding project) and, for vendor accounts, as
// the vendor. The backend scopes GET /bookings to the caller; the
// status filter is applied client-side so it also works while the
// backend filter is still settling.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Đặt lịch của tôi', robots: 'noindex' });

const bookingApi = useBookingApi();
const { organizations, load: loadOrganizations } = useMyOrganizations();

const bookings = ref<Booking[]>([]);
const loading = ref(true);
const error = ref<unknown>(null);
const statusFilter = ref('');

const isVendor = computed(() => organizations.value.length > 0);

const statusFilterOptions = computed(() => [
  { label: 'Mọi trạng thái', value: '' },
  ...bookingStatusOptions,
]);

const filteredBookings = computed(() =>
  statusFilter.value
    ? bookings.value.filter((booking) => booking.status === statusFilter.value)
    : bookings.value,
);

const upcomingCount = computed(
  () =>
    bookings.value.filter((booking) => !isTerminalBooking(booking.status))
      .length,
);

function remainingVnd(booking: Booking): number | null {
  if (booking.totalVnd === null || booking.totalVnd === undefined) return null;
  return Math.max(0, booking.totalVnd - (booking.paidVnd ?? 0));
}

async function load() {
  loading.value = true;
  error.value = null;
  try {
    const [payload] = await Promise.all([
      bookingApi.listBookings(),
      loadOrganizations(),
    ]);
    bookings.value = bookingList(payload).sort((a, b) =>
      String(b.startsAt ?? b.createdAt ?? '').localeCompare(
        String(a.startsAt ?? a.createdAt ?? ''),
      ),
    );
  } catch (err) {
    error.value = err;
    bookings.value = [];
  } finally {
    loading.value = false;
  }
}

onMounted(load);
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <nav aria-label="Đường dẫn" class="text-sm text-(--wh-text-muted)">
      <NuxtLink to="/bang-dieu-khien" class="hover:text-(--wh-brand)">
        Bảng điều khiển
      </NuxtLink>
      <span aria-hidden="true"> / </span>
      <span aria-current="page">Đặt lịch</span>
    </nav>
    <h1 class="mt-3 text-3xl font-bold">Đặt lịch của tôi</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Các đặt lịch dịch vụ cưới của bạn: giữ lịch, hợp đồng điện tử, lịch
      thanh toán và trạng thái thực hiện.
      {{ MONEY_MODEL_NOTE }}
    </p>
    <div class="mt-4 flex flex-wrap gap-2">
      <UButton to="/ke-hoach/yeu-cau-bao-gia" color="primary" icon="i-lucide-file-text">
        Yêu cầu báo giá
      </UButton>
      <UButton
        v-if="isVendor"
        to="/nha-cung-cap/dat-lich"
        color="neutral"
        variant="outline"
        icon="i-lucide-calendar-cog"
      >
        Quản lý đặt lịch (nhà cung cấp)
      </UButton>
    </div>

    <div class="mt-8 flex flex-wrap items-end gap-3">
      <div class="w-full max-w-xs">
        <label class="wh-label" for="booking-status-filter">Trạng thái</label>
        <select id="booking-status-filter" v-model="statusFilter" class="wh-input">
          <option
            v-for="option in statusFilterOptions"
            :key="option.value"
            :value="option.value"
          >
            {{ option.label }}
          </option>
        </select>
      </div>
      <p v-if="!loading && bookings.length > 0" class="pb-2 text-sm text-(--wh-text-muted)">
        {{ bookings.length }} đặt lịch · {{ upcomingCount }} đang diễn ra / sắp tới
      </p>
    </div>

    <div class="mt-6">
      <PlanningState
        :loading="loading"
        :error="error"
        :empty="filteredBookings.length === 0"
        :empty-text="
          statusFilter
            ? 'Không có đặt lịch nào ở trạng thái này.'
            : 'Bạn chưa có đặt lịch nào. Hãy gửi yêu cầu báo giá, chọn báo giá phù hợp rồi chấp nhận để đặt lịch.'
        "
        error-fallback="Không tải được danh sách đặt lịch."
        @retry="load"
      >
        <ul class="space-y-3">
          <li v-for="booking in filteredBookings" :key="booking.id">
            <NuxtLink
              :to="`/dat-lich/${booking.id}`"
              class="block rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-5 transition hover:border-(--wh-brand)"
            >
              <span class="flex flex-wrap items-center gap-2">
                <span class="text-lg font-semibold">
                  {{ booking.vendorName ?? 'Nhà cung cấp' }}
                </span>
                <UBadge :color="bookingStatusColor(booking.status)" variant="soft">
                  {{ bookingStatusLabel(booking.status) }}
                </UBadge>
                <span class="ml-auto text-lg font-bold text-(--wh-brand)">
                  {{ formatMoney(booking.totalVnd) }}
                </span>
              </span>
              <span class="mt-2 flex flex-wrap gap-x-5 gap-y-1 text-sm text-(--wh-text-muted)">
                <span v-if="booking.startsAt">
                  <UIcon name="i-lucide-calendar-days" class="mr-1 inline size-4" aria-hidden="true" />
                  {{ formatDateTime(booking.startsAt) }}
                  <template v-if="booking.endsAt">
                    – {{ formatDateTime(booking.endsAt) }}
                  </template>
                </span>
                <span v-if="booking.location">
                  <UIcon name="i-lucide-map-pin" class="mr-1 inline size-4" aria-hidden="true" />
                  {{ booking.location }}
                </span>
                <span>
                  Đã thanh toán {{ formatMoney(booking.paidVnd ?? 0) }}
                  <template v-if="remainingVnd(booking) !== null">
                    · còn lại {{ formatMoney(remainingVnd(booking)) }}
                  </template>
                </span>
              </span>
            </NuxtLink>
          </li>
        </ul>
      </PlanningState>
    </div>
  </div>
</template>
