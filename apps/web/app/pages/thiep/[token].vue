<script setup lang="ts">
import type { PublicInvitation } from '~/types/planning';

// Personal invitation (feature 21): a household opens its private
// link without an account, sees only the events it is invited to,
// RSVPs per event, signs the guestbook and can send a photo.
const route = useRoute();
const token = String(route.params.token);
const api = useApi();
const demo = isDemoMode();

// vi/en static labels (GĐ5): ?lang=en for guests who do not read
// Vietnamese; couple-written content stays as written.
const { lang, toggleLang } = usePublicLang();
const labels = {
  vi: {
    toggle: 'English',
    invalidTitle: 'Thiệp mời không còn hiệu lực',
    invalidText:
      'Link thiệp có thể đã bị thu hồi hoặc chưa đúng. Hãy liên hệ cặp đôi để nhận link mới nhất.',
    home: 'Về trang chủ Wedding Hub',
    kicker: 'Thiệp mời cưới',
    invited: 'Trân trọng kính mời',
    guestCount: 'Số khách mời',
    people: 'người',
    weddingDate: 'Ngày cưới',
    viewSite: '{{ L.viewSite }}',
    rsvpHeading: 'Sự kiện kính mời & xác nhận tham dự',
    noEvents:
      'Cặp đôi chưa gắn sự kiện nào vào thiệp này. Vui lòng liên hệ cặp đôi để biết thêm chi tiết.',
    map: 'Xem bản đồ',
    attending: 'Tôi sẽ tham dự',
    notAttending: 'Tôi không tham dự được',
    notConfirmed: 'Chưa xác nhận',
    attendingCount: 'Số người tham dự',
    children: 'Trong đó trẻ em',
    vegetarian: 'Suất ăn chay',
    note: 'Ghi chú cho cặp đôi',
    notePlaceholder: 'Ví dụ: Dị ứng hải sản',
    rsvpSent: 'Cảm ơn bạn! Xác nhận tham dự đã được gửi tới cặp đôi.',
    rsvpSubmit: 'Gửi xác nhận tham dự',
    dressCode: 'Trang phục gợi ý:',
    faq: 'Câu hỏi thường gặp',
    gift: 'Mừng cưới',
    bank: 'Ngân hàng',
    accountName: 'Chủ tài khoản',
    accountNumber: 'Số tài khoản',
    guestbook: 'Gửi lời chúc',
    guestbookSent: 'Cảm ơn bạn! Lời chúc đã được gửi tới cặp đôi.',
    yourName: 'Tên của bạn *',
    yourNameOptional: 'Tên của bạn',
    wish: 'Lời chúc *',
    wishPlaceholder: 'Chúc hai bạn trăm năm hạnh phúc…',
    sendWish: 'Gửi lời chúc',
    photoHeading: 'Gửi ảnh tặng cặp đôi',
    photoText:
      'Dán link ảnh của bạn (Google Photos, Drive… đã mở quyền xem) để cặp đôi duyệt và hiển thị trên trang cưới.',
    photoSent: 'Cảm ơn bạn! Ảnh đã được gửi và chờ cặp đôi duyệt.',
    photoFile: 'Chọn ảnh từ máy (tối đa 2 MB)',
    photoUrl: 'Hoặc dán link ảnh',
    photoPreview: 'Xem trước ảnh bạn sắp gửi',
    photoCaption: 'Chú thích ảnh',
    sendPhoto: 'Gửi ảnh',
    footer: 'Thiệp mời được tạo bằng Wedding Hub',
    rsvpError: 'Gửi xác nhận không thành công. Vui lòng thử lại.',
    guestbookNameError: 'Hãy nhập tên và lời chúc.',
    guestbookError: 'Gửi lời chúc không thành công.',
    photoSizeError: 'Ảnh tối đa 2 MB, hãy chọn ảnh nhỏ hơn hoặc dán link ảnh.',
    photoMissingError:
      'Hãy chọn ảnh từ máy hoặc dán link ảnh bạn muốn gửi tặng cặp đôi.',
    photoError: 'Gửi ảnh không thành công.',
  },
  en: {
    toggle: 'Tiếng Việt',
    invalidTitle: 'This invitation is no longer valid',
    invalidText:
      'The invitation link may have been revoked or mistyped. Please contact the couple for the latest link.',
    home: 'Back to Wedding Hub home',
    kicker: 'Wedding invitation',
    invited: 'You are warmly invited,',
    guestCount: 'Guests invited',
    people: 'people',
    weddingDate: 'Wedding date',
    viewSite: "View the couple's wedding website",
    rsvpHeading: 'Events & RSVP',
    noEvents:
      'The couple has not attached any events to this invitation yet. Please contact them for details.',
    map: 'View map',
    attending: 'I will attend',
    notAttending: 'I cannot attend',
    notConfirmed: 'Not confirmed yet',
    attendingCount: 'Number attending',
    children: 'Of which children',
    vegetarian: 'Vegetarian meals',
    note: 'Note for the couple',
    notePlaceholder: 'E.g. seafood allergy',
    rsvpSent: 'Thank you! Your RSVP has been sent to the couple.',
    rsvpSubmit: 'Send RSVP',
    dressCode: 'Suggested dress code:',
    faq: 'Frequently asked questions',
    gift: 'Wedding gift',
    bank: 'Bank',
    accountName: 'Account holder',
    accountNumber: 'Account number',
    guestbook: 'Send your wishes',
    guestbookSent: 'Thank you! Your wishes have been sent to the couple.',
    yourName: 'Your name *',
    yourNameOptional: 'Your name',
    wish: 'Your wishes *',
    wishPlaceholder: 'Wishing you a lifetime of happiness…',
    sendWish: 'Send wishes',
    photoHeading: 'Share a photo with the couple',
    photoText:
      'Paste a link to your photo (Google Photos, Drive… with viewing access) for the couple to approve and show on their wedding website.',
    photoSent: 'Thank you! Your photo has been sent and awaits approval.',
    photoFile: 'Choose a photo from your device (max 2 MB)',
    photoUrl: 'Or paste a photo link',
    photoPreview: 'Preview of the photo you are about to send',
    photoCaption: 'Photo caption',
    sendPhoto: 'Send photo',
    footer: 'Invitation created with Wedding Hub',
    rsvpError: 'Could not send your RSVP. Please try again.',
    guestbookNameError: 'Please enter your name and wishes.',
    guestbookError: 'Could not send your wishes.',
    photoSizeError: 'Photos are limited to 2 MB; choose a smaller photo or paste a link.',
    photoMissingError: 'Please choose a photo or paste a link to share with the couple.',
    photoError: 'Could not send your photo.',
  },
} as const;
const L = computed(() => labels[lang.value]);

useSeoMeta({ title: 'Thiệp mời cưới', robots: 'noindex, nofollow' });

const { data: invitation, refresh } = await useAsyncData(
  `public-invitation-${token}`,
  async () => {
    if (demo) return token === DEMO_INVITATION_TOKEN ? demoInvitation : null;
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
  if (demo) {
    rsvpState.value = 'sent';
    return;
  }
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
    rsvpError.value = errorMessage(err, L.value.rsvpError);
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
    guestbookError.value = L.value.guestbookNameError;
    return;
  }
  guestbookState.value = 'sending';
  if (demo) {
    guestbookState.value = 'sent';
    guestbookForm.message = '';
    return;
  }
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
    guestbookError.value = errorMessage(err, L.value.guestbookError);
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
    photoError.value = L.value.photoSizeError;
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
    photoError.value = L.value.photoMissingError;
    return;
  }
  photoState.value = 'sending';
  if (demo) {
    photoState.value = 'sent';
    photoForm.imageUrl = '';
    photoForm.caption = '';
    return;
  }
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
    photoError.value = errorMessage(err, L.value.photoError);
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
    <div class="mx-auto flex w-full max-w-3xl justify-end px-4 pt-4 sm:px-6">
      <UButton
        color="neutral"
        variant="soft"
        size="sm"
        icon="i-lucide-languages"
        :aria-label="lang === 'vi' ? 'Switch to English' : 'Chuyển sang tiếng Việt'"
        @click="toggleLang"
      >
        {{ L.toggle }}
      </UButton>
    </div>
    <div v-if="!invitation" class="mx-auto w-full max-w-2xl px-4 py-20 text-center sm:px-6">
      <UIcon name="i-lucide-mail-x" class="wedding-accent mx-auto size-12" aria-hidden="true" />
      <h1 class="mt-4 text-2xl font-bold">{{ L.invalidTitle }}</h1>
      <p class="wedding-muted mt-2">{{ L.invalidText }}</p>
      <UButton to="/" color="primary" class="mt-6">{{ L.home }}</UButton>
    </div>

    <div v-else class="mx-auto w-full max-w-3xl px-4 py-12 sm:px-6">
      <header class="text-center">
        <p class="wedding-accent text-sm font-semibold tracking-widest uppercase">{{ L.kicker }}</p>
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
            {{ L.invited }}
            <strong class="wedding-accent">{{ invitation.household.name }}</strong>
          </p>
          <p v-if="invitation.household.invitedCount" class="wedding-muted mt-1">
            {{ L.guestCount }}: {{ invitation.household.invitedCount }} {{ L.people }}
          </p>
          <p v-if="invitation.project.weddingDate" class="mt-2 font-medium">
            {{ L.weddingDate }}: {{ publicFormatDate(lang, invitation.project.weddingDate) }}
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
          {{ L.rsvpHeading }}
        </h2>
        <p v-if="invitation.events.length === 0" class="wedding-muted mt-3 text-sm">
          {{ L.noEvents }}
        </p>
        <form v-else class="mt-4 space-y-5" novalidate @submit.prevent="submitRsvp">
          <fieldset
            v-for="(event, index) in invitation.events"
            :key="event.id"
            class="rounded-2xl border border-(--wedding-border) p-4"
          >
            <legend class="px-1 font-semibold">
              {{ event.title }}
              <span class="wedding-muted text-sm font-normal">({{ publicEventKindLabel(lang, event.kind) }})</span>
            </legend>
            <p class="text-sm">
              {{ publicFormatDateTime(lang, event.startsAt) }}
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
                {{ L.map }}
              </a>
            </p>
            <p v-if="event.notes" class="mt-1 text-sm">{{ event.notes }}</p>

            <div v-if="rsvpDrafts[index]" class="mt-3 space-y-3">
              <div class="flex flex-wrap gap-2" role="radiogroup" :aria-label="`${L.rsvpHeading}: ${event.title}`">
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
                  {{ option.value === 'attending' ? L.attending : L.notAttending }}
                </label>
                <span
                  v-if="rsvpDrafts[index].status === 'pending'"
                  class="wedding-muted self-center text-sm"
                >
                  {{ L.notConfirmed }}
                </span>
              </div>
              <div v-if="rsvpDrafts[index].status === 'attending'" class="grid gap-3 sm:grid-cols-3">
                <div>
                  <label class="wh-label" :for="`attending-${event.id}`">{{ L.attendingCount }}</label>
                  <input :id="`attending-${event.id}`" v-model="rsvpDrafts[index].attendingCount" class="wh-input" type="number" min="1" />
                </div>
                <div>
                  <label class="wh-label" :for="`children-${event.id}`">{{ L.children }}</label>
                  <input :id="`children-${event.id}`" v-model="rsvpDrafts[index].childrenCount" class="wh-input" type="number" min="0" />
                </div>
                <div>
                  <label class="wh-label" :for="`veg-${event.id}`">{{ L.vegetarian }}</label>
                  <input :id="`veg-${event.id}`" v-model="rsvpDrafts[index].vegetarianCount" class="wh-input" type="number" min="0" />
                </div>
              </div>
              <div>
                <label class="wh-label" :for="`note-${event.id}`">{{ L.note }}</label>
                <input :id="`note-${event.id}`" v-model="rsvpDrafts[index].note" class="wh-input" type="text" :placeholder="L.notePlaceholder" />
              </div>
            </div>
          </fieldset>

          <UAlert
            v-if="rsvpState === 'sent'"
            color="success"
            variant="soft"
            icon="i-lucide-check"
            :title="L.rsvpSent"
            role="status"
          />
          <UAlert v-if="rsvpError" color="error" variant="soft" :title="rsvpError" role="alert" />
          <UButton type="submit" color="primary" size="lg" :loading="rsvpState === 'sending'" :disabled="rsvpState === 'sending'">
            {{ L.rsvpSubmit }}
          </UButton>
        </form>
        <p v-if="invitation.website?.dressCode" class="wedding-soft mt-5 rounded-xl px-4 py-3 text-sm">
          <strong>{{ L.dressCode }}</strong> {{ invitation.website.dressCode }}
        </p>
      </section>

      <!-- FAQ -->
      <section v-if="(invitation.website?.faqs?.length ?? 0) > 0" class="wedding-card mt-6" aria-labelledby="faq-heading">
        <h2 id="faq-heading" class="wedding-names text-2xl font-bold">{{ L.faq }}</h2>
        <div class="mt-3 divide-y divide-(--wedding-border)">
          <details v-for="faq in invitation.website?.faqs ?? []" :key="faq.question" class="py-3">
            <summary class="cursor-pointer font-medium">{{ faq.question }}</summary>
            <p class="wedding-muted mt-1 whitespace-pre-line">{{ faq.answer }}</p>
          </details>
        </div>
      </section>

      <!-- Gift QR -->
      <section v-if="invitation.website?.giftQr?.enabled" class="wedding-card mt-6 text-center" aria-labelledby="gift-heading">
        <h2 id="gift-heading" class="wedding-names text-2xl font-bold">{{ L.gift }}</h2>
        <img
          v-if="invitation.website.giftQr.qrImageUrl"
          :src="invitation.website.giftQr.qrImageUrl"
          :alt="L.gift"
          class="mx-auto mt-4 max-h-64 rounded-2xl border border-(--wedding-border) object-contain"
        />
        <dl class="mx-auto mt-4 max-w-sm space-y-1 text-left text-sm">
          <div v-if="invitation.website.giftQr.bankName" class="flex justify-between gap-4">
            <dt class="wedding-muted">{{ L.bank }}</dt><dd class="font-medium">{{ invitation.website.giftQr.bankName }}</dd>
          </div>
          <div v-if="invitation.website.giftQr.accountName" class="flex justify-between gap-4">
            <dt class="wedding-muted">{{ L.accountName }}</dt><dd class="font-medium">{{ invitation.website.giftQr.accountName }}</dd>
          </div>
          <div v-if="invitation.website.giftQr.accountNumber" class="flex justify-between gap-4">
            <dt class="wedding-muted">{{ L.accountNumber }}</dt>
            <dd class="font-semibold tabular-nums">{{ invitation.website.giftQr.accountNumber }}</dd>
          </div>
        </dl>
        <p v-if="invitation.website.giftQr.note" class="wedding-muted mt-3 text-sm">
          {{ invitation.website.giftQr.note }}
        </p>
      </section>

      <!-- Guestbook -->
      <section class="wedding-card mt-6" aria-labelledby="guestbook-heading">
        <h2 id="guestbook-heading" class="wedding-names text-2xl font-bold">{{ L.guestbook }}</h2>
        <UAlert
          v-if="guestbookState === 'sent'"
          color="success"
          variant="soft"
          icon="i-lucide-heart"
          :title="L.guestbookSent"
          class="mt-4"
          role="status"
        />
        <form v-else class="mt-4 space-y-3" novalidate @submit.prevent="submitGuestbook">
          <UAlert v-if="guestbookError" color="error" variant="soft" :title="guestbookError" role="alert" />
          <div>
            <label class="wh-label" for="gb-name">{{ L.yourName }}</label>
            <input id="gb-name" v-model="guestbookForm.name" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="gb-message">{{ L.wish }}</label>
            <textarea id="gb-message" v-model="guestbookForm.message" class="wh-input" rows="3" :placeholder="L.wishPlaceholder" />
          </div>
          <UButton type="submit" color="primary" :loading="guestbookState === 'sending'" :disabled="guestbookState === 'sending'">
            {{ L.sendWish }}
          </UButton>
        </form>
      </section>

      <!-- Photo -->
      <section class="wedding-card mt-6" aria-labelledby="photo-heading">
        <h2 id="photo-heading" class="wedding-names text-2xl font-bold">{{ L.photoHeading }}</h2>
        <p class="wedding-muted mt-1 text-sm">{{ L.photoText }}</p>
        <UAlert
          v-if="photoState === 'sent'"
          color="success"
          variant="soft"
          icon="i-lucide-image-check"
          :title="L.photoSent"
          class="mt-4"
          role="status"
        />
        <form v-else class="mt-4 space-y-3" novalidate @submit.prevent="submitPhoto">
          <UAlert v-if="photoError" color="error" variant="soft" :title="photoError" role="alert" />
          <div>
            <label class="wh-label" for="photo-name">{{ L.yourNameOptional }}</label>
            <input id="photo-name" v-model="photoForm.name" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="photo-file">{{ L.photoFile }}</label>
            <input id="photo-file" class="wh-input" type="file" accept="image/*" @change="onPhotoFile" />
            <label class="wh-label mt-3" for="photo-url">{{ L.photoUrl }}</label>
            <input id="photo-url" v-model="photoForm.imageUrl" class="wh-input" type="url" placeholder="https://…" />
            <img
              v-if="photoForm.imageUrl.trim()"
              :src="photoForm.imageUrl"
              :alt="L.photoPreview"
              class="mt-2 max-h-48 rounded-xl object-cover"
            />
          </div>
          <div>
            <label class="wh-label" for="photo-caption">{{ L.photoCaption }}</label>
            <input id="photo-caption" v-model="photoForm.caption" class="wh-input" type="text" />
          </div>
          <UButton type="submit" color="primary" :loading="photoState === 'sending'" :disabled="photoState === 'sending'">
            {{ L.sendPhoto }}
          </UButton>
        </form>
      </section>

      <footer class="wedding-muted mt-10 text-center text-sm">
        {{ L.footer }}
      </footer>
    </div>
  </div>
</template>
