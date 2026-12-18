<script setup lang="ts">
import type { PublicInvitation } from '~/types/planning';

// Personal invitation (feature 21): a household opens its private
// link without an account, sees only the events it is invited to,
// RSVPs per event, signs the guestbook and can send a photo.
const route = useRoute();
const token = String(route.params.token);
const api = useApi();

useSeoMeta({ title: 'Thiệp mời cưới', robots: 'noindex, nofollow' });

const { data: invitation, refresh } = await useAsyncData(
  `public-invitation-${token}`,
  async () => {
    try {
      return await api.get<PublicInvitation>(
        `/public/invitations/${encodeURIComponent(token)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

const templateClass = computed(
  () => `wh-wedding wh-wedding--${invitation.value?.website?.template ?? 'classic'}`,
);

interface RsvpDraft {
  eventId: string;
  status: string;
  attendingCount: string | number;
  childrenCount: string | number;
  vegetarianCount: string | number;
  note: string;
}

const rsvpDrafts = ref<RsvpDraft[]>([]);

function seedDrafts() {
  rsvpDrafts.value = (invitation.value?.events ?? []).map((event) => {
    const rsvp = event.rsvp;
    return {
      eventId: event.id,
      status: rsvp?.status ?? event.rsvpStatus ?? 'pending',
      attendingCount: rsvp?.attendingCount ?? invitation.value?.household.invitedCount ?? 1,
      childrenCount: rsvp?.childrenCount ?? 0,
      vegetarianCount: rsvp?.vegetarianCount ?? 0,
      note: rsvp?.note ?? '',
    };
  });
}
watch(invitation, seedDrafts, { immediate: true });

const rsvpState = ref<'idle' | 'sending' | 'sent' | 'error'>('idle');
const rsvpError = ref<string | null>(null);

async function submitRsvp() {
  rsvpError.value = null;
  rsvpState.value = 'sending';
  try {
    await api.post(
      `/public/invitations/${encodeURIComponent(token)}/rsvp`,
      {
        responses: rsvpDrafts.value.map((draft) => ({
          eventId: draft.eventId,
          status: draft.status,
          attendingCount:
            draft.status === 'attending' ? (optionalNumber(draft.attendingCount) ?? 0) : 0,
          childrenCount: optionalNumber(draft.childrenCount) ?? 0,
          vegetarianCount: optionalNumber(draft.vegetarianCount) ?? 0,
          note: optionalText(draft.note),
        })),
      },
      { auth: false },
    );
    rsvpState.value = 'sent';
    await refresh();
  } catch (err) {
    rsvpState.value = 'error';
    rsvpError.value = errorMessage(err, 'Gửi xác nhận không thành công. Vui lòng thử lại.');
  }
}

// Guestbook
const guestbookForm = reactive({ name: '', message: '' });
const guestbookState = ref<'idle' | 'sending' | 'sent' | 'error'>('idle');
const guestbookError = ref<string | null>(null);

watch(invitation, (current) => {
  if (current && !guestbookForm.name) guestbookForm.name = current.household.name;
});

async function submitGuestbook() {
  guestbookError.value = null;
  if (!guestbookForm.name.trim() || !guestbookForm.message.trim()) {
    guestbookError.value = 'Hãy nhập tên và lời chúc.';
    return;
  }
  guestbookState.value = 'sending';
  try {
    await api.post(
      `/public/invitations/${encodeURIComponent(token)}/guestbook`,
      { name: guestbookForm.name.trim(), message: guestbookForm.message.trim() },
      { auth: false },
    );
    guestbookState.value = 'sent';
    guestbookForm.message = '';
  } catch (err) {
    guestbookState.value = 'error';
    guestbookError.value = errorMessage(err, 'Gửi lời chúc không thành công.');
  }
}

// Photo upload (file -> data URL, capped) or by URL
const photoForm = reactive({ name: '', imageUrl: '', caption: '' });
const photoState = ref<'idle' | 'sending' | 'sent' | 'error'>('idle');
const photoError = ref<string | null>(null);

watch(invitation, (current) => {
  if (current && !photoForm.name) photoForm.name = current.household.name;
});

function onPhotoFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  if (!file) return;
  if (file.size > 2_000_000) {
    photoError.value = 'Ảnh tối đa 2 MB, hãy chọn ảnh nhỏ hơn hoặc dán link ảnh.';
    return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    photoForm.imageUrl = String(reader.result ?? '');
  };
  reader.readAsDataURL(file);
}

async function submitPhoto() {
  photoError.value = null;
  if (!photoForm.imageUrl.trim()) {
    photoError.value = 'Hãy chọn ảnh từ máy hoặc dán link ảnh bạn muốn gửi tặng cặp đôi.';
    return;
  }
  photoState.value = 'sending';
  try {
    await api.post(
      `/public/invitations/${encodeURIComponent(token)}/photos`,
      {
        name: optionalText(photoForm.name),
        imageUrl: photoForm.imageUrl.trim(),
        caption: optionalText(photoForm.caption),
      },
      { auth: false },
    );
    photoState.value = 'sent';
    photoForm.imageUrl = '';
    photoForm.caption = '';
  } catch (err) {
    photoState.value = 'error';
    photoError.value = errorMessage(err, 'Gửi ảnh không thành công.');
  }
}

const mapLink = (event: { mapUrl?: string | null; address?: string | null; venueName?: string | null }) => {
  if (event.mapUrl) return event.mapUrl;
  const query = [event.venueName, event.address].filter(Boolean).join(' ');
  return query
    ? `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(query)}`
    : null;
};
</script>

<template>
  <div :class="templateClass">
    <div v-if="!invitation" class="mx-auto w-full max-w-2xl px-4 py-20 text-center sm:px-6">
      <UIcon name="i-lucide-mail-x" class="wedding-accent mx-auto size-12" aria-hidden="true" />
      <h1 class="mt-4 text-2xl font-bold">Thiệp mời không còn hiệu lực</h1>
      <p class="wedding-muted mt-2">
        Link thiệp có thể đã bị thu hồi hoặc chưa đúng. Hãy liên hệ cặp đôi để
        nhận link mới nhất.
      </p>
      <UButton to="/" color="primary" class="mt-6">Về trang chủ Wedding Hub</UButton>
    </div>

    <div v-else class="mx-auto w-full max-w-3xl px-4 py-12 sm:px-6">
      <header class="text-center">
        <p class="wedding-accent text-sm font-semibold tracking-widest uppercase">Thiệp mời cưới</p>
        <h1 class="wedding-names mt-3 text-4xl font-bold sm:text-5xl">
          {{ invitation.project.groomName }}
          <span class="wedding-accent" aria-hidden="true">&amp;</span>
          {{ invitation.project.brideName }}
        </h1>
        <p v-if="invitation.website?.headline" class="wedding-muted mt-3 text-lg">
          {{ invitation.website.headline }}
        </p>
        <img
          v-if="(invitation.website?.albumUrls?.length ?? 0) > 0"
          :src="invitation.website?.albumUrls?.[0]"
          :alt="`Ảnh cưới của ${invitation.project.groomName} và ${invitation.project.brideName}`"
          class="mt-8 max-h-96 w-full rounded-3xl object-cover"
        />
        <div class="wedding-card mt-8">
          <p class="text-lg">
            Trân trọng kính mời
            <strong class="wedding-accent">{{ invitation.household.name }}</strong>
          </p>
          <p v-if="invitation.household.invitedCount" class="wedding-muted mt-1">
            Số khách mời: {{ invitation.household.invitedCount }} người
          </p>
          <p v-if="invitation.project.weddingDate" class="mt-2 font-medium">
            Ngày cưới: {{ formatDate(invitation.project.weddingDate) }}
          </p>
          <NuxtLink
            v-if="invitation.website?.slug"
            :to="`/cuoi/${invitation.website.slug}`"
            class="wedding-accent mt-3 inline-block font-medium hover:underline"
          >
            Xem trang cưới của cặp đôi
          </NuxtLink>
        </div>
      </header>

      <!-- Invited events + RSVP -->
      <section class="wedding-card mt-6" aria-labelledby="rsvp-heading">
        <h2 id="rsvp-heading" class="wedding-names text-2xl font-bold">
          Sự kiện kính mời &amp; xác nhận tham dự
        </h2>
        <p v-if="invitation.events.length === 0" class="wedding-muted mt-3 text-sm">
          Cặp đôi chưa gắn sự kiện nào vào thiệp này. Vui lòng liên hệ cặp đôi để biết thêm chi tiết.
        </p>
        <form v-else class="mt-4 space-y-5" novalidate @submit.prevent="submitRsvp">
          <fieldset
            v-for="(event, index) in invitation.events"
            :key="event.id"
            class="rounded-2xl border border-(--wedding-border) p-4"
          >
            <legend class="px-1 font-semibold">
              {{ event.title }}
              <span class="wedding-muted text-sm font-normal">({{ eventKindLabel(event.kind) }})</span>
            </legend>
            <p class="text-sm">
              {{ formatDateTime(event.startsAt) }}
              <template v-if="event.lunarDateText"> · {{ event.lunarDateText }}</template>
            </p>
            <p v-if="event.venueName || event.address" class="wedding-muted text-sm">
              {{ [event.venueName, event.address].filter(Boolean).join(' · ') }}
              <a
                v-if="mapLink(event)"
                :href="mapLink(event) ?? undefined"
                target="_blank"
                rel="noopener noreferrer"
                class="wedding-accent ml-1 font-medium hover:underline"
              >
                Xem bản đồ
              </a>
            </p>
            <p v-if="event.notes" class="mt-1 text-sm">{{ event.notes }}</p>

            <div v-if="rsvpDrafts[index]" class="mt-3 space-y-3">
              <div class="flex flex-wrap gap-2" role="radiogroup" :aria-label="`Xác nhận tham dự ${event.title}`">
                <label
                  v-for="option in rsvpStatusOptions.filter((o) => o.value !== 'pending')"
                  :key="option.value"
                  class="cursor-pointer rounded-full border px-4 py-1.5 text-sm font-medium"
                  :class="
                    rsvpDrafts[index].status === option.value
                      ? 'border-(--wedding-accent) bg-(--wedding-accent-soft)'
                      : 'border-(--wedding-border)'
                  "
                >
                  <input v-model="rsvpDrafts[index].status" type="radio" :value="option.value" class="sr-only" />
                  {{ option.value === 'attending' ? 'Tôi sẽ tham dự' : 'Tôi không tham dự được' }}
                </label>
                <span
                  v-if="rsvpDrafts[index].status === 'pending'"
                  class="wedding-muted self-center text-sm"
                >
                  Chưa xác nhận
                </span>
              </div>
              <div v-if="rsvpDrafts[index].status === 'attending'" class="grid gap-3 sm:grid-cols-3">
                <div>
                  <label class="wh-label" :for="`attending-${event.id}`">Số người tham dự</label>
                  <input :id="`attending-${event.id}`" v-model="rsvpDrafts[index].attendingCount" class="wh-input" type="number" min="1" />
                </div>
                <div>
                  <label class="wh-label" :for="`children-${event.id}`">Trong đó trẻ em</label>
                  <input :id="`children-${event.id}`" v-model="rsvpDrafts[index].childrenCount" class="wh-input" type="number" min="0" />
                </div>
                <div>
                  <label class="wh-label" :for="`veg-${event.id}`">Suất ăn chay</label>
                  <input :id="`veg-${event.id}`" v-model="rsvpDrafts[index].vegetarianCount" class="wh-input" type="number" min="0" />
                </div>
              </div>
              <div>
                <label class="wh-label" :for="`note-${event.id}`">Ghi chú cho cặp đôi</label>
                <input :id="`note-${event.id}`" v-model="rsvpDrafts[index].note" class="wh-input" type="text" placeholder="Ví dụ: Dị ứng hải sản" />
              </div>
            </div>
          </fieldset>

          <UAlert
            v-if="rsvpState === 'sent'"
            color="success"
            variant="soft"
            icon="i-lucide-check"
            title="Cảm ơn bạn! Xác nhận tham dự đã được gửi tới cặp đôi."
            role="status"
          />
          <UAlert v-if="rsvpError" color="error" variant="soft" :title="rsvpError" role="alert" />
          <UButton type="submit" color="primary" size="lg" :loading="rsvpState === 'sending'" :disabled="rsvpState === 'sending'">
            Gửi xác nhận tham dự
          </UButton>
        </form>
        <p v-if="invitation.website?.dressCode" class="wedding-soft mt-5 rounded-xl px-4 py-3 text-sm">
          <strong>Trang phục gợi ý:</strong> {{ invitation.website.dressCode }}
        </p>
      </section>

      <!-- FAQ -->
      <section v-if="(invitation.website?.faqs?.length ?? 0) > 0" class="wedding-card mt-6" aria-labelledby="faq-heading">
        <h2 id="faq-heading" class="wedding-names text-2xl font-bold">Câu hỏi thường gặp</h2>
        <div class="mt-3 divide-y divide-(--wedding-border)">
          <details v-for="faq in invitation.website?.faqs ?? []" :key="faq.question" class="py-3">
            <summary class="cursor-pointer font-medium">{{ faq.question }}</summary>
            <p class="wedding-muted mt-1 whitespace-pre-line">{{ faq.answer }}</p>
          </details>
        </div>
      </section>

      <!-- Gift QR -->
      <section v-if="invitation.website?.giftQr?.enabled" class="wedding-card mt-6 text-center" aria-labelledby="gift-heading">
        <h2 id="gift-heading" class="wedding-names text-2xl font-bold">Mừng cưới</h2>
        <img
          v-if="invitation.website.giftQr.qrImageUrl"
          :src="invitation.website.giftQr.qrImageUrl"
          alt="Mã QR chuyển khoản mừng cưới"
          class="mx-auto mt-4 max-h-64 rounded-2xl border border-(--wedding-border) object-contain"
        />
        <dl class="mx-auto mt-4 max-w-sm space-y-1 text-left text-sm">
          <div v-if="invitation.website.giftQr.bankName" class="flex justify-between gap-4">
            <dt class="wedding-muted">Ngân hàng</dt><dd class="font-medium">{{ invitation.website.giftQr.bankName }}</dd>
          </div>
          <div v-if="invitation.website.giftQr.accountName" class="flex justify-between gap-4">
            <dt class="wedding-muted">Chủ tài khoản</dt><dd class="font-medium">{{ invitation.website.giftQr.accountName }}</dd>
          </div>
          <div v-if="invitation.website.giftQr.accountNumber" class="flex justify-between gap-4">
            <dt class="wedding-muted">Số tài khoản</dt>
            <dd class="font-semibold tabular-nums">{{ invitation.website.giftQr.accountNumber }}</dd>
          </div>
        </dl>
        <p v-if="invitation.website.giftQr.note" class="wedding-muted mt-3 text-sm">
          {{ invitation.website.giftQr.note }}
        </p>
      </section>

      <!-- Guestbook -->
      <section class="wedding-card mt-6" aria-labelledby="guestbook-heading">
        <h2 id="guestbook-heading" class="wedding-names text-2xl font-bold">Gửi lời chúc</h2>
        <UAlert
          v-if="guestbookState === 'sent'"
          color="success"
          variant="soft"
          icon="i-lucide-heart"
          title="Cảm ơn bạn! Lời chúc đã được gửi tới cặp đôi."
          class="mt-4"
          role="status"
        />
        <form v-else class="mt-4 space-y-3" novalidate @submit.prevent="submitGuestbook">
          <UAlert v-if="guestbookError" color="error" variant="soft" :title="guestbookError" role="alert" />
          <div>
            <label class="wh-label" for="gb-name">Tên của bạn *</label>
            <input id="gb-name" v-model="guestbookForm.name" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="gb-message">Lời chúc *</label>
            <textarea id="gb-message" v-model="guestbookForm.message" class="wh-input" rows="3" placeholder="Chúc hai bạn trăm năm hạnh phúc…" />
          </div>
          <UButton type="submit" color="primary" :loading="guestbookState === 'sending'" :disabled="guestbookState === 'sending'">
            Gửi lời chúc
          </UButton>
        </form>
      </section>

      <!-- Photo -->
      <section class="wedding-card mt-6" aria-labelledby="photo-heading">
        <h2 id="photo-heading" class="wedding-names text-2xl font-bold">Gửi ảnh tặng cặp đôi</h2>
        <p class="wedding-muted mt-1 text-sm">
          Dán link ảnh của bạn (Google Photos, Drive… đã mở quyền xem) để cặp đôi
          duyệt và hiển thị trên trang cưới.
        </p>
        <UAlert
          v-if="photoState === 'sent'"
          color="success"
          variant="soft"
          icon="i-lucide-image-check"
          title="Cảm ơn bạn! Ảnh đã được gửi và chờ cặp đôi duyệt."
          class="mt-4"
          role="status"
        />
        <form v-else class="mt-4 space-y-3" novalidate @submit.prevent="submitPhoto">
          <UAlert v-if="photoError" color="error" variant="soft" :title="photoError" role="alert" />
          <div>
            <label class="wh-label" for="photo-name">Tên của bạn</label>
            <input id="photo-name" v-model="photoForm.name" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="photo-file">Chọn ảnh từ máy (tối đa 2 MB)</label>
            <input id="photo-file" class="wh-input" type="file" accept="image/*" @change="onPhotoFile" />
            <label class="wh-label mt-3" for="photo-url">Hoặc dán link ảnh</label>
            <input id="photo-url" v-model="photoForm.imageUrl" class="wh-input" type="url" placeholder="https://…" />
            <img
              v-if="photoForm.imageUrl.trim()"
              :src="photoForm.imageUrl"
              alt="Xem trước ảnh bạn sắp gửi"
              class="mt-2 max-h-48 rounded-xl object-cover"
            />
          </div>
          <div>
            <label class="wh-label" for="photo-caption">Chú thích ảnh</label>
            <input id="photo-caption" v-model="photoForm.caption" class="wh-input" type="text" />
          </div>
          <UButton type="submit" color="primary" :loading="photoState === 'sending'" :disabled="photoState === 'sending'">
            Gửi ảnh
          </UButton>
        </form>
      </section>

      <footer class="wedding-muted mt-10 text-center text-sm">
        Thiệp mời được tạo bằng Wedding Hub
      </footer>
    </div>
  </div>
</template>
