<script setup lang="ts">
import type {
  GuestCheckIn,
  GuestHousehold,
  WeddingEvent,
} from '~/types/planning';

// Guest check-in (feature 29): arrival list per ceremony. Check-ins made
// while the network is down are queued in localStorage with a clientId
// and synced later; the backend dedupes by clientId/household+event, so
// re-syncing never double-counts arrivals.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Đón khách', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data, loading, error, refresh } = useSectionData(async () => {
  const [events, households, checkIns] = await Promise.all([
    api.get<WeddingEvent[]>(`${basePath}/events`),
    api.get<GuestHousehold[]>(`${basePath}/guest-households`),
    api.get<GuestCheckIn[]>(`${basePath}/check-ins`),
  ]);
  return { events, households, checkIns };
});

const selectedEventId = ref('');
watch(
  () => data.value?.events,
  (events) => {
    if (!selectedEventId.value && events?.length) {
      selectedEventId.value = events[0]?.id ?? '';
    }
  },
  { immediate: true },
);

const invitedHouseholds = computed(() =>
  (data.value?.households ?? []).filter((household) =>
    household.eventIds?.includes(selectedEventId.value),
  ),
);
const arrivedIds = computed(
  () =>
    new Set(
      (data.value?.checkIns ?? [])
        .filter((checkIn) => checkIn.eventId === selectedEventId.value)
        .map((checkIn) => checkIn.householdId),
    ),
);
const arrivedPeople = computed(() =>
  (data.value?.checkIns ?? [])
    .filter((checkIn) => checkIn.eventId === selectedEventId.value)
    .reduce((sum, checkIn) => sum + (checkIn.arrivedCount ?? 1), 0),
);

// Offline queue (feature 29: usable on weak network, syncs later).
interface QueuedCheckIn {
  householdId: string;
  eventId: string;
  method: string;
  arrivedCount: number;
  clientId: string;
  checkedInAt: string;
}
const queueKey = computed(() => `wh-checkin-queue-${projectId}`);
const queued = ref<QueuedCheckIn[]>([]);
function loadQueue() {
  try {
    queued.value = JSON.parse(
      localStorage.getItem(queueKey.value) ?? '[]',
    ) as QueuedCheckIn[];
  } catch {
    queued.value = [];
  }
}
function saveQueue() {
  localStorage.setItem(queueKey.value, JSON.stringify(queued.value));
}
onMounted(loadQueue);

const busyId = ref<string | null>(null);
async function onCheckIn(household: GuestHousehold) {
  if (!selectedEventId.value) return;
  const payload: QueuedCheckIn = {
    householdId: household.id,
    eventId: selectedEventId.value,
    method: 'manual',
    arrivedCount: household.invitedCount ?? 1,
    clientId: `web-${Date.now()}-${household.id}`,
    checkedInAt: new Date().toISOString(),
  };
  busyId.value = household.id;
  try {
    await api.post(`${basePath}/check-ins`, payload);
    toast.add({ title: `Đã đón ${household.name}`, color: 'success' });
    await refresh();
  } catch (err) {
    if (err instanceof ApiError && err.code === 'NETWORK_ERROR') {
      queued.value = [...queued.value, payload];
      saveQueue();
      toast.add({
        title: 'Mất mạng: đã xếp hàng, sẽ đồng bộ khi có mạng',
        color: 'warning',
      });
    } else {
      toast.add({
        title: errorMessage(err, 'Check-in không thành công.'),
        color: 'error',
      });
    }
  } finally {
    busyId.value = null;
  }
}

const scanToken = ref('');
const scanning = ref(false);
async function onCheckInByToken() {
  if (!scanToken.value.trim() || !selectedEventId.value) return;
  scanning.value = true;
  try {
    const result = await api.post<GuestCheckIn>(`${basePath}/check-ins/by-token`, {
      token: scanToken.value.trim(),
      eventId: selectedEventId.value,
      arrivedCount: 1,
    });
    toast.add({
      title: result.duplicate
        ? `${result.householdName ?? 'Khách'} đã được đón trước đó`
        : `Đã đón ${result.householdName ?? 'khách'}`,
      color: 'success',
    });
    scanToken.value = '';
    await refresh();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Mã thiệp không hợp lệ hoặc đã bị thu hồi.'),
      color: 'error',
    });
  } finally {
    scanning.value = false;
  }
}

// Camera QR scanning: getUserMedia + BarcodeDetector where the
// browser supports it (Chrome/Android). Unsupported browsers keep the
// paste-link field above; the scanned value is the invitation URL or
// token, which the by-token endpoint already accepts as-is.
interface DetectedBarcode { rawValue?: string }
interface BarcodeDetectorLike {
  detect: (source: CanvasImageSource) => Promise<DetectedBarcode[]>;
}
const cameraOpen = ref(false);
const cameraError = ref<string | null>(null);
const videoRef = ref<HTMLVideoElement | null>(null);
let cameraStream: MediaStream | null = null;
let scanTimer: ReturnType<typeof setInterval> | null = null;

function stopCamera() {
  if (scanTimer) clearInterval(scanTimer);
  scanTimer = null;
  cameraStream?.getTracks().forEach((track) => track.stop());
  cameraStream = null;
  cameraOpen.value = false;
}

async function startCamera() {
  cameraError.value = null;
  const Detector = (
    window as unknown as {
      BarcodeDetector?: new (options?: { formats?: string[] }) => BarcodeDetectorLike;
    }
  ).BarcodeDetector;
  if (!Detector || !navigator.mediaDevices?.getUserMedia) {
    cameraError.value =
      'Trình duyệt này chưa hỗ trợ quét QR bằng camera. Hãy dán link thiệp vào ô bên trên.';
    return;
  }
  try {
    cameraStream = await navigator.mediaDevices.getUserMedia({
      video: { facingMode: 'environment' },
      audio: false,
    });
  } catch {
    cameraError.value =
      'Không mở được camera (chưa cấp quyền hoặc không có camera). Hãy dán link thiệp vào ô bên trên.';
    return;
  }
  cameraOpen.value = true;
  await nextTick();
  const video = videoRef.value;
  if (!video) {
    stopCamera();
    return;
  }
  video.srcObject = cameraStream;
  await video.play().catch(() => {});
  const detector = new Detector({ formats: ['qr_code'] });
  let detecting = false;
  scanTimer = setInterval(async () => {
    if (detecting || video.readyState < 2) return;
    detecting = true;
    try {
      const codes = await detector.detect(video);
      const value = codes[0]?.rawValue?.trim();
      if (value) {
        stopCamera();
        scanToken.value = value;
        await onCheckInByToken();
      }
    } catch {
      // A single failed frame is normal; keep scanning.
    } finally {
      detecting = false;
    }
  }, 300);
}

onBeforeUnmount(stopCamera);

const syncing = ref(false);
async function onSyncQueue() {
  if (!queued.value.length) return;
  syncing.value = true;
  try {
    const result = await api.post<{
      synced: number;
      duplicates: number;
      failed: number;
    }>(`${basePath}/check-ins/sync`, { items: queued.value });
    queued.value = [];
    saveQueue();
    toast.add({
      title: `Đã đồng bộ ${result.synced} lượt đón khách${result.duplicates ? `, ${result.duplicates} lượt trùng đã bỏ qua` : ''}`,
      color: 'success',
    });
    await refresh();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Đồng bộ chưa thành công, hàng đợi vẫn được giữ.'),
      color: 'error',
    });
  } finally {
    syncing.value = false;
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState
      :loading="loading"
      :error="error"
      error-fallback="Không tải được danh sách đón khách."
      @retry="refresh"
    >
      <div v-if="data" class="space-y-6">
        <section class="wh-card" aria-labelledby="checkin-heading">
          <h2 id="checkin-heading" class="text-lg font-bold">Đón khách ngày cưới</h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Chọn lễ rồi bấm đón từng hộ khi khách tới. Mất mạng vẫn ghi được:
            lượt đón sẽ xếp hàng trên máy này và đồng bộ sau, không bị tính trùng.
          </p>
          <div class="mt-4 flex flex-wrap items-end gap-3">
            <div class="min-w-56">
              <label class="wh-label" for="checkin-event">Lễ</label>
              <select id="checkin-event" v-model="selectedEventId" class="wh-input">
                <option v-for="event in data.events" :key="event.id" :value="event.id">
                  {{ event.title }}
                </option>
              </select>
            </div>
            <p class="text-sm">
              Đã đến: <strong>{{ arrivedIds.size }}/{{ invitedHouseholds.length }} hộ</strong>
              ({{ arrivedPeople }} người)
            </p>
            <div class="min-w-64 flex-1">
              <label class="wh-label" for="checkin-token">Quét QR trên thiệp / dán link thiệp</label>
              <div class="flex gap-2">
                <input
                  id="checkin-token"
                  v-model="scanToken"
                  class="wh-input"
                  type="text"
                  placeholder="Dán link thiệp hoặc mã từ QR"
                  @keyup.enter="onCheckInByToken"
                />
                <UButton :loading="scanning" @click="onCheckInByToken">Check-in</UButton>
                <UButton
                  color="neutral"
                  variant="soft"
                  icon="i-lucide-camera"
                  @click="cameraOpen ? stopCamera() : startCamera()"
                >
                  {{ cameraOpen ? 'Tắt camera' : 'Quét bằng camera' }}
                </UButton>
              </div>
              <p v-if="cameraError" class="mt-1 text-sm text-(--wh-text-muted)" role="status">
                {{ cameraError }}
              </p>
              <video
                v-if="cameraOpen"
                ref="videoRef"
                class="mt-2 aspect-video w-full max-w-md rounded-xl bg-black object-cover"
                playsinline
                muted
                aria-label="Camera quét mã QR trên thiệp"
              />
            </div>
            <UButton
              v-if="queued.length"
              color="warning"
              variant="soft"
              :loading="syncing"
              @click="onSyncQueue"
            >
              Đồng bộ {{ queued.length }} lượt đang chờ mạng
            </UButton>
          </div>
        </section>

        <section class="wh-card" aria-labelledby="arrival-heading">
          <h3 id="arrival-heading" class="font-bold">Danh sách khách của lễ</h3>
          <p v-if="!invitedHouseholds.length" class="mt-2 text-sm text-(--wh-text-muted)">
            Chưa có hộ khách nào được mời lễ này. Gán lễ cho khách ở mục Khách mời trước.
          </p>
          <ul v-else class="mt-3 divide-y divide-(--wh-border)">
            <li
              v-for="household in invitedHouseholds"
              :key="household.id"
              class="flex flex-wrap items-center gap-3 py-3"
            >
              <div class="min-w-48 flex-1">
                <p class="font-semibold">{{ household.name }}</p>
                <p class="text-sm text-(--wh-text-muted)">
                  {{ household.invitedCount ?? 1 }} người
                  <span v-if="household.vegetarianCount">
                    · {{ household.vegetarianCount }} ăn chay</span
                  >
                  <span v-if="household.allergyNotes">
                    · dị ứng: {{ household.allergyNotes }}</span
                  >
                </p>
              </div>
              <UBadge v-if="arrivedIds.has(household.id)" color="success" variant="soft">
                Đã đến
              </UBadge>
              <UButton
                v-else
                size="sm"
                :loading="busyId === household.id"
                @click="onCheckIn(household)"
              >
                Đón khách
              </UButton>
            </li>
          </ul>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
