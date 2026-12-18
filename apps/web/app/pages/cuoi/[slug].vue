<script setup lang="ts">
import type { PublicWeddingPage } from '~/types/planning';

// Public wedding website (features 29–30): SSR for sharing previews,
// no account needed. Only approved wishes/photos are shown.
const route = useRoute();
const slug = String(route.params.slug);

// vi/en static labels (GĐ5): ?lang=en for guests who do not read
// Vietnamese; couple-written content stays as written.
const { lang, toggleLang } = usePublicLang();
const labels = {
  vi: {
    toggle: 'English',
    notFoundTitle: 'Không tìm thấy trang cưới này',
    notFoundText:
      'Trang có thể chưa được xuất bản, đang để chế độ riêng tư, hoặc đường dẫn chưa đúng. Hãy kiểm tra lại link cặp đôi đã gửi cho bạn.',
    home: 'Về trang chủ Wedding Hub',
    countdownDays: (days: number) => `Còn ${days} ngày nữa`,
    countdownToday: 'Hôm nay là ngày cưới',
    countdownPast: (days: number) => `Đã thành hôn ${days} ngày`,
    story: 'Chuyện của chúng mình',
    events: 'Lịch trình các lễ',
    map: 'Xem bản đồ',
    dressCode: 'Trang phục gợi ý:',
    album: 'Album ảnh cưới',
    party: 'Đội phù dâu & phù rể',
    faq: 'Câu hỏi thường gặp',
    gift: 'Mừng cưới',
    giftText:
      'Sự hiện diện của bạn là món quà quý nhất. Nếu muốn gửi mừng cưới từ xa, bạn có thể chuyển khoản theo thông tin dưới đây.',
    bank: 'Ngân hàng',
    accountName: 'Chủ tài khoản',
    accountNumber: 'Số tài khoản',
    copy: 'Sao chép',
    guestPhotos: 'Ảnh khách mời gửi tặng',
    guestbook: 'Sổ lưu bút',
    noWishes:
      'Chưa có lời chúc nào được hiển thị. Hãy là người đầu tiên gửi lời chúc tới cặp đôi.',
    wishSent: 'Cảm ơn bạn! Lời chúc đã được gửi tới cặp đôi.',
    yourName: 'Tên của bạn *',
    wish: 'Lời chúc *',
    sendWish: 'Gửi lời chúc',
    footer: 'Trang cưới được tạo bằng Wedding Hub',
    wishNameError: 'Hãy nhập tên của bạn và lời chúc.',
    wishError: 'Gửi lời chúc không thành công. Vui lòng thử lại.',
  },
  en: {
    toggle: 'Tiếng Việt',
    notFoundTitle: 'Wedding page not found',
    notFoundText:
      'This page may not be published yet, may be private, or the link may be incorrect. Please check the link the couple sent you.',
    home: 'Back to Wedding Hub home',
    countdownDays: (days: number) => `${days} days to go`,
    countdownToday: 'Today is the wedding day',
    countdownPast: (days: number) => `Married for ${days} days`,
    story: 'Our story',
    events: 'Ceremony schedule',
    map: 'View map',
    dressCode: 'Suggested dress code:',
    album: 'Wedding album',
    party: 'Bridesmaids & groomsmen',
    faq: 'Frequently asked questions',
    gift: 'Wedding gift',
    giftText:
      'Your presence is the most precious gift. If you would like to send a gift from afar, you can transfer to the account below.',
    bank: 'Bank',
    accountName: 'Account holder',
    accountNumber: 'Account number',
    copy: 'Copy',
    guestPhotos: 'Photos from guests',
    guestbook: 'Guestbook',
    noWishes: 'No wishes are shown yet. Be the first to send the couple your wishes.',
    wishSent: 'Thank you! Your wishes have been sent to the couple.',
    yourName: 'Your name *',
    wish: 'Your wishes *',
    sendWish: 'Send wishes',
    footer: 'Wedding page created with Wedding Hub',
    wishNameError: 'Please enter your name and wishes.',
    wishError: 'Could not send your wishes. Please try again.',
  },
} as const;
const L = computed(() => labels[lang.value]);
const api = useApi();
const demo = isDemoMode();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

const { data: page, error, refresh } = await useAsyncData(
  `public-wedding-${slug}`,
  async () => {
    if (demo) return slug === DEMO_WEDDING_SLUG ? demoWeddingPage : null;
    try {
      return await api.get<PublicWeddingPage>(
        `/public/wedding-websites/${encodeURIComponent(slug)}`,
        { auth: false },
      );
    } catch {
      return null;
    }
  },
);

const templateClass = computed(
  () => `wh-wedding wh-wedding--${page.value?.website.template ?? 'classic'}`,
);

const coupleNames = computed(() =>
  page.value
    ? `${page.value.project.groomName} & ${page.value.project.brideName}`
    : 'Trang cưới',
);

useSeoMeta({
  title: () => (page.value ? `Đám cưới ${coupleNames.value}` : 'Trang cưới'),
  description: () =>
    page.value?.website.headline ??
    (page.value
      ? `Trang cưới của ${coupleNames.value}: lịch trình các lễ, album ảnh và lời chúc.`
      : 'Trang cưới trên Wedding Hub.'),
  ogTitle: () => `Đám cưới ${coupleNames.value}`,
  ogDescription: () =>
    page.value?.website.headline ?? 'Mời bạn xem lịch trình và gửi lời chúc tới cặp đôi.',
  ogType: 'website',
  ogUrl: `${siteUrl}/cuoi/${slug}`,
  ogLocale: 'vi_VN',
  ogImage: () => page.value?.website.albumUrls?.[0],
  robots: () => (page.value ? undefined : 'noindex'),
});

const mapLink = (event: { mapUrl?: string | null; address?: string | null; venueName?: string | null }) => {
  if (event.mapUrl) return event.mapUrl;
  const query = [event.venueName, event.address].filter(Boolean).join(' ');
  return query
    ? `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(query)}`
    : null;
};

// Wish form
const wishForm = reactive({ name: '', message: '' });
const wishState = ref<'idle' | 'sending' | 'sent' | 'error'>('idle');
const wishError = ref<string | null>(null);

async function submitWish() {
  wishError.value = null;
  if (!wishForm.name.trim() || !wishForm.message.trim()) {
    wishError.value = L.value.wishNameError;
    return;
  }
  wishState.value = 'sending';
  if (demo) {
    // Demo: acknowledge locally, nothing is sent or stored.
    wishState.value = 'sent';
    wishForm.message = '';
    return;
  }
  try {
    await api.post(
      `/public/wedding-websites/${encodeURIComponent(slug)}/wishes`,
      { name: wishForm.name.trim(), message: wishForm.message.trim() },
      { auth: false },
    );
    wishState.value = 'sent';
    wishForm.message = '';
    await refresh();
  } catch (err) {
    wishState.value = 'error';
    wishError.value = errorMessage(err, L.value.wishError);
  }
}

async function copyAccountNumber() {
  const accountNumber = page.value?.website.giftQr?.accountNumber;
  if (!accountNumber) return;
  try {
    await navigator.clipboard.writeText(accountNumber);
  } catch {
    // Clipboard can be unavailable in some in-app browsers; the number
    // stays visible for manual copying.
  }
}
</script>

<template>
  <div :class="templateClass">
    <div class="mx-auto flex w-full max-w-4xl justify-end px-4 pt-4 sm:px-6">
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
    <div v-if="!page" class="mx-auto w-full max-w-2xl px-4 py-20 text-center sm:px-6">
      <UIcon name="i-lucide-heart-crack" class="mx-auto size-12 wedding-accent" aria-hidden="true" />
      <h1 class="mt-4 text-2xl font-bold">{{ L.notFoundTitle }}</h1>
      <p class="wedding-muted mt-2">{{ L.notFoundText }}</p>
      <UButton to="/" color="primary" class="mt-6">{{ L.home }}</UButton>
    </div>

    <div v-else class="mx-auto w-full max-w-4xl px-4 py-12 sm:px-6">
      <!-- Hero -->
      <header class="text-center">
        <p v-if="page.website.saveTheDateText" class="wedding-accent text-sm font-semibold tracking-widest uppercase">
          {{ page.website.saveTheDateText }}
        </p>
        <h1 class="wedding-names mt-3 text-4xl font-bold sm:text-5xl">
          {{ page.project.groomName }}
          <span class="wedding-accent" aria-hidden="true">&amp;</span>
          {{ page.project.brideName }}
        </h1>
        <p v-if="page.website.headline" class="wedding-muted mt-3 text-lg">
          {{ page.website.headline }}
        </p>
        <p v-if="page.project.weddingDate" class="mt-4 text-lg font-medium">
          {{ publicFormatDate(lang, page.project.weddingDate) }}
        </p>
        <p
          v-if="page.countdownDays !== null && page.countdownDays !== undefined"
          class="wedding-soft mx-auto mt-4 inline-block rounded-full px-4 py-1.5 font-semibold"
        >
          <template v-if="page.countdownDays > 0">{{ L.countdownDays(page.countdownDays) }}</template>
          <template v-else-if="page.countdownDays === 0">{{ L.countdownToday }}</template>
          <template v-else>{{ L.countdownPast(Math.abs(page.countdownDays)) }}</template>
        </p>
        <img
          v-if="(page.website.albumUrls?.length ?? 0) > 0"
          :src="page.website.albumUrls?.[0]"
          :alt="`Ảnh cưới của ${coupleNames}`"
          class="mt-8 max-h-[28rem] w-full rounded-3xl object-cover"
        />
      </header>

      <!-- Love story -->
      <section v-if="page.website.loveStory" class="wedding-card mt-10" aria-labelledby="story-heading">
        <h2 id="story-heading" class="wedding-names text-2xl font-bold">{{ L.story }}</h2>
        <p class="mt-3 leading-relaxed whitespace-pre-line">{{ page.website.loveStory }}</p>
      </section>

      <!-- Events -->
      <section v-if="page.events.length > 0" class="wedding-card mt-6" aria-labelledby="events-heading">
        <h2 id="events-heading" class="wedding-names text-2xl font-bold">{{ L.events }}</h2>
        <ol class="mt-4 space-y-4">
          <li v-for="event in page.events" :key="event.id" class="flex flex-wrap justify-between gap-2 border-b border-(--wedding-border) pb-4 last:border-0 last:pb-0">
            <div>
              <p class="font-semibold">
                {{ event.title }}
                <span class="wedding-muted text-sm font-normal">({{ publicEventKindLabel(lang, event.kind) }})</span>
              </p>
              <p v-if="event.venueName || event.address" class="wedding-muted text-sm">
                {{ [event.venueName, event.address].filter(Boolean).join(' · ') }}
              </p>
              <p v-if="event.notes" class="mt-1 text-sm">{{ event.notes }}</p>
              <a
                v-if="mapLink(event)"
                :href="mapLink(event) ?? undefined"
                target="_blank"
                rel="noopener noreferrer"
                class="wedding-accent mt-1 inline-block text-sm font-medium hover:underline"
              >
                {{ L.map }}
              </a>
            </div>
            <div class="text-right">
              <p class="font-medium">{{ publicFormatDateTime(lang, event.startsAt) }}</p>
              <p v-if="event.lunarDateText" class="wedding-muted text-sm">{{ event.lunarDateText }}</p>
            </div>
          </li>
        </ol>
        <p v-if="page.website.dressCode" class="wedding-soft mt-5 rounded-xl px-4 py-3 text-sm">
          <strong>{{ L.dressCode }}</strong> {{ page.website.dressCode }}
        </p>
      </section>

      <!-- Album -->
      <section
        v-if="(page.website.albumUrls?.length ?? 0) > 1"
        class="mt-10"
        aria-labelledby="album-heading"
      >
        <h2 id="album-heading" class="wedding-names text-center text-2xl font-bold">{{ L.album }}</h2>
        <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-3">
          <img
            v-for="(url, index) in (page.website.albumUrls ?? []).slice(1)"
            :key="url"
            :src="url"
            :alt="`Ảnh cưới ${index + 2} của ${coupleNames}`"
            class="aspect-square w-full rounded-2xl object-cover"
            loading="lazy"
          />
        </div>
      </section>

      <!-- Wedding party -->
      <section
        v-if="(page.website.weddingParty?.length ?? 0) > 0"
        class="wedding-card mt-6"
        aria-labelledby="party-heading"
      >
        <h2 id="party-heading" class="wedding-names text-2xl font-bold">{{ L.party }}</h2>
        <ul class="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
          <li v-for="member in page.website.weddingParty ?? []" :key="member.name" class="text-center">
            <img
              v-if="member.photoUrl"
              :src="member.photoUrl"
              :alt="`Ảnh ${member.name}`"
              class="mx-auto size-24 rounded-full object-cover"
              loading="lazy"
            />
            <p class="mt-2 font-semibold">{{ member.name }}</p>
            <p class="wedding-muted text-sm">
              {{ [member.role, member.side ? publicSideLabel(lang, member.side) : null].filter(Boolean).join(' · ') }}
            </p>
          </li>
        </ul>
      </section>

      <!-- FAQ -->
      <section v-if="(page.website.faqs?.length ?? 0) > 0" class="wedding-card mt-6" aria-labelledby="faq-heading">
        <h2 id="faq-heading" class="wedding-names text-2xl font-bold">{{ L.faq }}</h2>
        <div class="mt-3 divide-y divide-(--wedding-border)">
          <details v-for="faq in page.website.faqs ?? []" :key="faq.question" class="py-3">
            <summary class="cursor-pointer font-medium">{{ faq.question }}</summary>
            <p class="wedding-muted mt-1 whitespace-pre-line">{{ faq.answer }}</p>
          </details>
        </div>
      </section>

      <!-- Gift QR -->
      <section
        v-if="page.website.giftQr?.enabled"
        class="wedding-card mt-6 text-center"
        aria-labelledby="gift-heading"
      >
        <h2 id="gift-heading" class="wedding-names text-2xl font-bold">{{ L.gift }}</h2>
        <p class="wedding-muted mt-2 text-sm">{{ L.giftText }}</p>
        <img
          v-if="page.website.giftQr.qrImageUrl"
          :src="page.website.giftQr.qrImageUrl"
          :alt="L.gift"
          class="mx-auto mt-4 max-h-64 rounded-2xl border border-(--wedding-border) object-contain"
        />
        <dl class="mx-auto mt-4 max-w-sm space-y-1 text-left text-sm">
          <div v-if="page.website.giftQr.bankName" class="flex justify-between gap-4">
            <dt class="wedding-muted">{{ L.bank }}</dt><dd class="font-medium">{{ page.website.giftQr.bankName }}</dd>
          </div>
          <div v-if="page.website.giftQr.accountName" class="flex justify-between gap-4">
            <dt class="wedding-muted">{{ L.accountName }}</dt><dd class="font-medium">{{ page.website.giftQr.accountName }}</dd>
          </div>
          <div v-if="page.website.giftQr.accountNumber" class="flex items-center justify-between gap-4">
            <dt class="wedding-muted">{{ L.accountNumber }}</dt>
            <dd class="flex items-center gap-2 font-semibold tabular-nums">
              {{ page.website.giftQr.accountNumber }}
              <UButton color="neutral" variant="soft" size="xs" @click="copyAccountNumber">{{ L.copy }}</UButton>
            </dd>
          </div>
        </dl>
        <p v-if="page.website.giftQr.note" class="wedding-muted mt-3 text-sm">{{ page.website.giftQr.note }}</p>
      </section>

      <!-- Guest photos -->
      <section v-if="(page.photos?.length ?? 0) > 0" class="mt-10" aria-labelledby="photos-heading">
        <h2 id="photos-heading" class="wedding-names text-center text-2xl font-bold">{{ L.guestPhotos }}</h2>
        <div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-3">
          <figure v-for="photo in page.photos ?? []" :key="photo.id">
            <img
              :src="photo.imageUrl"
              :alt="photo.caption ?? 'Ảnh khách mời gửi tặng cặp đôi'"
              class="aspect-square w-full rounded-2xl object-cover"
              loading="lazy"
            />
            <figcaption v-if="photo.caption || photo.name" class="wedding-muted mt-1 text-center text-sm">
              {{ [photo.caption, photo.name].filter(Boolean).join(' — ') }}
            </figcaption>
          </figure>
        </div>
      </section>

      <!-- Wishes -->
      <section class="wedding-card mt-6" aria-labelledby="wishes-heading">
        <h2 id="wishes-heading" class="wedding-names text-2xl font-bold">{{ L.guestbook }}</h2>
        <ul v-if="(page.wishes?.length ?? 0) > 0" class="mt-4 space-y-3">
          <li v-for="wish in page.wishes ?? []" :key="wish.id" class="wedding-soft rounded-xl px-4 py-3">
            <p class="whitespace-pre-line">{{ wish.message }}</p>
            <p class="wedding-muted mt-1 text-sm">— {{ wish.name }}</p>
          </li>
        </ul>
        <p v-else class="wedding-muted mt-3 text-sm">{{ L.noWishes }}</p>

        <UAlert
          v-if="wishState === 'sent'"
          color="success"
          variant="soft"
          icon="i-lucide-heart"
          :title="L.wishSent"
          class="mt-5"
          role="status"
        />
        <form v-else class="mt-5 space-y-3" novalidate @submit.prevent="submitWish">
          <UAlert v-if="wishError" color="error" variant="soft" :title="wishError" role="alert" />
          <div>
            <label class="wh-label" for="wish-name">{{ L.yourName }}</label>
            <input id="wish-name" v-model="wishForm.name" class="wh-input" type="text" />
          </div>
          <div>
            <label class="wh-label" for="wish-message">{{ L.wish }}</label>
            <textarea id="wish-message" v-model="wishForm.message" class="wh-input" rows="3" placeholder="Chúc hai bạn trăm năm hạnh phúc…" />
          </div>
          <UButton type="submit" color="primary" :loading="wishState === 'sending'" :disabled="wishState === 'sending'">
            {{ L.sendWish }}
          </UButton>
        </form>
      </section>

      <footer class="wedding-muted mt-10 text-center text-sm">
        {{ L.footer }}
      </footer>
    </div>
  </div>
</template>
