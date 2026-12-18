<script setup lang="ts">
import type {
  GuestHousehold,
  GuestPhoto,
  InvitationLink,
  WeddingWebsite,
  WeddingWish,
} from '~/types/planning';

// Wedding website editor (features 21, 29–31): template, content,
// gift QR, publish/privacy, wish + photo moderation and personal
// invitation links per household.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Trang cưới & thiệp online', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');
const { basePath } = useWeddingProject(projectId);

const templates = [
  {
    value: 'classic',
    label: 'Cổ điển',
    description: 'Đỏ đô & kem, trang trọng truyền thống',
    swatch: 'linear-gradient(135deg,#9f1239 0%,#fff1f2 100%)',
  },
  {
    value: 'modern',
    label: 'Hiện đại',
    description: 'Tối giản, nhiều khoảng trắng',
    swatch: 'linear-gradient(135deg,#1c1917 0%,#fafaf9 100%)',
  },
  {
    value: 'floral',
    label: 'Hoa lá',
    description: 'Hồng phấn & xanh lá nhẹ nhàng',
    swatch: 'linear-gradient(135deg,#f9a8d4 0%,#bbf7d0 100%)',
  },
];

const form = reactive({
  slug: '',
  template: 'classic',
  published: false,
  privacy: 'public',
  headline: '',
  loveStory: '',
  albumText: '',
  dressCode: '',
  saveTheDateText: '',
  weddingParty: [] as Array<{ name: string; role: string; side: string; photoUrl: string }>,
  faqs: [] as Array<{ question: string; answer: string }>,
  giftQr: {
    enabled: false,
    bankName: '',
    accountName: '',
    accountNumber: '',
    qrImageUrl: '',
    note: '',
  },
});
const websiteLoaded = ref(false);
const loadError = ref<string | null>(null);
const saving = ref(false);
const saveError = ref<string | null>(null);

function fillForm(website: WeddingWebsite) {
  form.slug = website.slug ?? '';
  form.template = website.template ?? 'classic';
  form.published = website.published ?? false;
  form.privacy = website.privacy ?? 'public';
  form.headline = website.headline ?? '';
  form.loveStory = website.loveStory ?? '';
  form.albumText = (website.albumUrls ?? []).join('\n');
  form.dressCode = website.dressCode ?? '';
  form.saveTheDateText = website.saveTheDateText ?? '';
  form.weddingParty = (website.weddingParty ?? []).map((member) => ({
    name: member.name,
    role: member.role ?? '',
    side: member.side ?? 'both',
    photoUrl: member.photoUrl ?? '',
  }));
  form.faqs = (website.faqs ?? []).map((faq) => ({ ...faq }));
  form.giftQr = {
    enabled: website.giftQr?.enabled ?? false,
    bankName: website.giftQr?.bankName ?? '',
    accountName: website.giftQr?.accountName ?? '',
    accountNumber: website.giftQr?.accountNumber ?? '',
    qrImageUrl: website.giftQr?.qrImageUrl ?? '',
    note: website.giftQr?.note ?? '',
  };
}

async function loadWebsite() {
  loadError.value = null;
  try {
    const website = await api.get<WeddingWebsite>(`${basePath}/wedding-website`);
    fillForm(website);
  } catch (err) {
    if (isNotFound(err)) {
      // No website yet: start from a blank draft the couple can save.
      fillForm({});
    } else {
      loadError.value = errorMessage(err, 'Không tải được trang cưới.');
    }
  } finally {
    websiteLoaded.value = true;
  }
}
onMounted(loadWebsite);

const publicUrl = computed(() =>
  form.slug.trim() ? `${siteUrl}/cuoi/${form.slug.trim()}` : null,
);

async function saveWebsite() {
  saveError.value = null;
  if (form.published && !form.slug.trim()) {
    saveError.value = 'Hãy đặt đường dẫn (slug) cho trang cưới trước khi xuất bản.';
    return;
  }
  saving.value = true;
  try {
    const saved = await api.request<WeddingWebsite>(`${basePath}/wedding-website`, {
      method: 'PUT',
      body: {
        slug: optionalText(form.slug),
        template: form.template,
        published: form.published,
        privacy: form.privacy,
        headline: optionalText(form.headline),
        loveStory: optionalText(form.loveStory),
        albumUrls: form.albumText.split('\n').map((line) => line.trim()).filter(Boolean),
        weddingParty: form.weddingParty
          .filter((member) => member.name.trim())
          .map((member) => ({
            name: member.name.trim(),
            role: optionalText(member.role),
            side: member.side,
            photoUrl: optionalText(member.photoUrl),
          })),
        dressCode: optionalText(form.dressCode),
        faqs: form.faqs
          .filter((faq) => faq.question.trim() && faq.answer.trim())
          .map((faq) => ({ question: faq.question.trim(), answer: faq.answer.trim() })),
        saveTheDateText: optionalText(form.saveTheDateText),
        giftQr: {
          enabled: form.giftQr.enabled,
          bankName: optionalText(form.giftQr.bankName),
          accountName: optionalText(form.giftQr.accountName),
          accountNumber: optionalText(form.giftQr.accountNumber),
          qrImageUrl: optionalText(form.giftQr.qrImageUrl),
          note: optionalText(form.giftQr.note),
        },
      },
    });
    fillForm(saved);
    toast.add({
      title: form.published ? 'Đã lưu và xuất bản trang cưới' : 'Đã lưu bản nháp trang cưới',
      color: 'success',
    });
  } catch (err) {
    saveError.value = errorMessage(err, 'Lưu trang cưới không thành công.');
  } finally {
    saving.value = false;
  }
}

async function copyText(text: string, label: string) {
  try {
    await navigator.clipboard.writeText(text);
    toast.add({ title: `Đã sao chép ${label}`, color: 'success' });
  } catch {
    toast.add({ title: 'Không sao chép được, hãy sao chép thủ công.', color: 'error' });
  }
}

// --- Moderation: wishes + guest photos -----------------------------------
const wishes = ref<WeddingWish[]>([]);
const photos = ref<GuestPhoto[]>([]);
const moderationError = ref<string | null>(null);

async function loadModeration() {
  moderationError.value = null;
  try {
    [wishes.value, photos.value] = await Promise.all([
      api.get<WeddingWish[]>(`${basePath}/wishes`),
      api.get<GuestPhoto[]>(`${basePath}/guest-photos`),
    ]);
  } catch (err) {
    moderationError.value = errorMessage(err, 'Không tải được lời chúc / ảnh khách gửi.');
  }
}
onMounted(loadModeration);

async function moderateWish(wish: WeddingWish, status: string) {
  try {
    await api.request(`${basePath}/wishes/${wish.id}`, { method: 'PATCH', body: { status } });
    await loadModeration();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Duyệt lời chúc không thành công.'), color: 'error' });
  }
}

async function moderatePhoto(photo: GuestPhoto, status: string) {
  try {
    await api.request(`${basePath}/guest-photos/${photo.id}`, { method: 'PATCH', body: { status } });
    await loadModeration();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Duyệt ảnh không thành công.'), color: 'error' });
  }
}

// --- Invitation links -----------------------------------------------------
const households = ref<GuestHousehold[]>([]);
const links = ref<InvitationLink[]>([]);
const linksError = ref<string | null>(null);
const linkHouseholdId = ref('');
const generatingLink = ref(false);
const freshLink = ref<{ url: string; householdName: string } | null>(null);

async function loadLinks() {
  linksError.value = null;
  try {
    [households.value, links.value] = await Promise.all([
      api.get<GuestHousehold[]>(`${basePath}/guest-households`).catch(() => []),
      api.get<InvitationLink[]>(`${basePath}/invitation-links`),
    ]);
  } catch (err) {
    linksError.value = errorMessage(err, 'Không tải được link thiệp mời.');
  }
}
onMounted(loadLinks);

async function generateLink() {
  if (!linkHouseholdId.value) {
    toast.add({ title: 'Hãy chọn hộ khách để tạo link thiệp riêng.', color: 'error' });
    return;
  }
  generatingLink.value = true;
  try {
    const created = await api.post<InvitationLink>(`${basePath}/invitation-links`, {
      householdId: linkHouseholdId.value,
    });
    const path = created.path ?? (created.token ? `/thiep/${created.token}` : '');
    const url = path.startsWith('http') ? path : `${siteUrl}${path}`;
    const household = households.value.find((h) => h.id === linkHouseholdId.value);
    freshLink.value = { url, householdName: household?.name ?? 'Hộ khách' };
    await loadLinks();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Tạo link thiệp không thành công.'), color: 'error' });
  } finally {
    generatingLink.value = false;
  }
}

async function revokeLink(link: InvitationLink) {
  if (!window.confirm(`Thu hồi link thiệp của "${link.householdName ?? 'hộ khách'}"? Khách sẽ không mở được link cũ nữa.`)) return;
  try {
    await api.request(`${basePath}/invitation-links/${link.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã thu hồi link thiệp', color: 'success' });
    await loadLinks();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Thu hồi không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <div class="space-y-6">
      <UAlert v-if="loadError" color="error" variant="soft" :title="loadError" role="alert"
        :actions="[{ label: 'Thử lại', onClick: loadWebsite }]" />
      <div v-if="!websiteLoaded" class="space-y-4" aria-busy="true">
        <USkeleton class="h-40 w-full" />
        <USkeleton class="h-40 w-full" />
      </div>

      <template v-else>
        <!-- Editor -->
        <section class="wh-card" aria-labelledby="editor-heading">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <h2 id="editor-heading" class="text-lg font-bold">Trang cưới của hai bạn</h2>
            <span v-if="publicUrl" class="flex items-center gap-2 text-sm">
              <a :href="publicUrl" target="_blank" rel="noopener noreferrer" class="font-medium text-(--wh-brand) hover:underline">
                {{ publicUrl }}
              </a>
              <UButton color="neutral" variant="soft" size="xs" @click="copyText(publicUrl, 'link trang cưới')">
                Sao chép
              </UButton>
            </span>
          </div>
          <UAlert v-if="saveError" color="error" variant="soft" :title="saveError" class="mt-3" role="alert" />

          <form class="mt-5 space-y-6" novalidate @submit.prevent="saveWebsite">
            <fieldset>
              <legend class="wh-label">Giao diện trang cưới</legend>
              <div class="grid gap-3 sm:grid-cols-3">
                <label
                  v-for="template in templates"
                  :key="template.value"
                  class="cursor-pointer rounded-2xl border p-3"
                  :class="form.template === template.value ? 'border-(--wh-brand) ring-2 ring-(--wh-brand)' : 'border-(--wh-border)'"
                >
                  <input v-model="form.template" type="radio" :value="template.value" class="sr-only" />
                  <span class="block h-20 rounded-xl" :style="{ background: template.swatch }" aria-hidden="true" />
                  <span class="mt-2 block font-semibold">{{ template.label }}</span>
                  <span class="block text-sm text-(--wh-text-muted)">{{ template.description }}</span>
                </label>
              </div>
            </fieldset>

            <div class="grid gap-4 sm:grid-cols-3">
              <div>
                <label class="wh-label" for="ws-slug">Đường dẫn trang cưới (slug)</label>
                <input id="ws-slug" v-model="form.slug" class="wh-input" type="text" placeholder="Ví dụ: minh-va-lan" />
                <p class="mt-1 text-xs text-(--wh-text-muted)">Trang sẽ ở {{ siteUrl }}/cuoi/&lt;slug&gt;</p>
              </div>
              <div>
                <label class="wh-label" for="ws-privacy">Quyền riêng tư</label>
                <select id="ws-privacy" v-model="form.privacy" class="wh-input">
                  <option value="public">Công khai (ai có link đều xem được)</option>
                  <option value="link_only">Chỉ người có link thiệp riêng</option>
                </select>
              </div>
              <label class="flex items-center gap-2 self-end pb-2 text-sm font-medium">
                <input v-model="form.published" type="checkbox" class="size-4 accent-(--wh-brand)" />
                Xuất bản trang cưới
              </label>
            </div>

            <div class="grid gap-4 sm:grid-cols-2">
              <div>
                <label class="wh-label" for="ws-headline">Tiêu đề chính</label>
                <input id="ws-headline" v-model="form.headline" class="wh-input" type="text" placeholder="Ví dụ: Chúng mình cưới nhau!" />
              </div>
              <div>
                <label class="wh-label" for="ws-save-date">Lời nhắn giữ ngày (save the date)</label>
                <input id="ws-save-date" v-model="form.saveTheDateText" class="wh-input" type="text" placeholder="Ví dụ: Hãy giữ ngày này cho chúng mình nhé" />
              </div>
            </div>

            <div>
              <label class="wh-label" for="ws-story">Chuyện tình yêu</label>
              <textarea id="ws-story" v-model="form.loveStory" class="wh-input" rows="5" placeholder="Kể câu chuyện của hai bạn…" />
            </div>

            <div>
              <label class="wh-label" for="ws-album">Album ảnh (mỗi dòng một link ảnh)</label>
              <textarea id="ws-album" v-model="form.albumText" class="wh-input" rows="4" placeholder="https://…" />
            </div>

            <div>
              <label class="wh-label" for="ws-dress">Trang phục gợi ý (dress code)</label>
              <input id="ws-dress" v-model="form.dressCode" class="wh-input" type="text" placeholder="Ví dụ: Tông pastel, tránh màu trắng" />
            </div>

            <fieldset>
              <legend class="wh-label">Đội phù dâu / phù rể</legend>
              <div v-for="(member, index) in form.weddingParty" :key="index" class="mb-2 grid gap-2 sm:grid-cols-12">
                <input v-model="member.name" class="wh-input sm:col-span-3" type="text" placeholder="Tên" :aria-label="`Tên thành viên ${index + 1}`" />
                <input v-model="member.role" class="wh-input sm:col-span-3" type="text" placeholder="Vai trò (phù dâu…)" :aria-label="`Vai trò thành viên ${index + 1}`" />
                <select v-model="member.side" class="wh-input sm:col-span-2" :aria-label="`Bên của thành viên ${index + 1}`">
                  <option v-for="o in sideOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                </select>
                <input v-model="member.photoUrl" class="wh-input sm:col-span-3" type="url" placeholder="Link ảnh" :aria-label="`Ảnh thành viên ${index + 1}`" />
                <UButton color="error" variant="soft" size="sm" class="sm:col-span-1" @click="form.weddingParty.splice(index, 1)">
                  Xoá
                </UButton>
              </div>
              <UButton color="neutral" variant="soft" size="sm" @click="form.weddingParty.push({ name: '', role: '', side: 'both', photoUrl: '' })">
                Thêm thành viên
              </UButton>
            </fieldset>

            <fieldset>
              <legend class="wh-label">Câu hỏi thường gặp</legend>
              <div v-for="(faq, index) in form.faqs" :key="index" class="mb-2 grid gap-2 sm:grid-cols-12">
                <input v-model="faq.question" class="wh-input sm:col-span-4" type="text" placeholder="Câu hỏi" :aria-label="`Câu hỏi ${index + 1}`" />
                <input v-model="faq.answer" class="wh-input sm:col-span-7" type="text" placeholder="Trả lời" :aria-label="`Trả lời ${index + 1}`" />
                <UButton color="error" variant="soft" size="sm" class="sm:col-span-1" @click="form.faqs.splice(index, 1)">
                  Xoá
                </UButton>
              </div>
              <UButton color="neutral" variant="soft" size="sm" @click="form.faqs.push({ question: '', answer: '' })">
                Thêm câu hỏi
              </UButton>
            </fieldset>

            <fieldset class="rounded-2xl border border-(--wh-border) p-4">
              <legend class="wh-label px-1">Mừng cưới qua QR ngân hàng</legend>
              <label class="flex items-center gap-2 text-sm font-medium">
                <input v-model="form.giftQr.enabled" type="checkbox" class="size-4 accent-(--wh-brand)" />
                Hiển thị QR mừng cưới trên trang cưới và thiệp
              </label>
              <div v-if="form.giftQr.enabled" class="mt-4 grid gap-4 sm:grid-cols-2">
                <div>
                  <label class="wh-label" for="qr-bank">Ngân hàng</label>
                  <input id="qr-bank" v-model="form.giftQr.bankName" class="wh-input" type="text" />
                </div>
                <div>
                  <label class="wh-label" for="qr-account-name">Tên chủ tài khoản</label>
                  <input id="qr-account-name" v-model="form.giftQr.accountName" class="wh-input" type="text" />
                </div>
                <div>
                  <label class="wh-label" for="qr-account-number">Số tài khoản</label>
                  <input id="qr-account-number" v-model="form.giftQr.accountNumber" class="wh-input" type="text" inputmode="numeric" />
                </div>
                <div>
                  <label class="wh-label" for="qr-image">Link ảnh QR</label>
                  <input id="qr-image" v-model="form.giftQr.qrImageUrl" class="wh-input" type="url" placeholder="https://…" />
                </div>
                <div class="sm:col-span-2">
                  <label class="wh-label" for="qr-note">Lời nhắn kèm</label>
                  <input id="qr-note" v-model="form.giftQr.note" class="wh-input" type="text" placeholder="Ví dụ: Ghi nội dung: Mừng cưới Minh Lan" />
                </div>
                <img
                  v-if="form.giftQr.qrImageUrl.trim()"
                  :src="form.giftQr.qrImageUrl"
                  alt="Xem trước mã QR mừng cưới"
                  class="max-h-48 rounded-xl border border-(--wh-border) object-contain"
                />
              </div>
            </fieldset>

            <UButton type="submit" color="primary" size="lg" :loading="saving" :disabled="saving">
              Lưu trang cưới
            </UButton>
          </form>
        </section>

        <!-- Invitation links -->
        <section class="wh-card" aria-labelledby="links-heading">
          <h2 id="links-heading" class="text-lg font-bold">Link thiệp riêng cho từng hộ khách</h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Mỗi hộ khách một link riêng để xem đúng sự kiện được mời và xác nhận
            tham dự, không cần tài khoản. Link đầy đủ chỉ hiển thị một lần khi tạo.
          </p>
          <UAlert v-if="linksError" color="error" variant="soft" :title="linksError" class="mt-3" role="alert" />
          <div class="mt-4 flex flex-wrap items-end gap-3">
            <div class="min-w-64">
              <label class="wh-label" for="link-household">Hộ khách</label>
              <select id="link-household" v-model="linkHouseholdId" class="wh-input">
                <option value="">Chọn hộ khách</option>
                <option v-for="household in households" :key="household.id" :value="household.id">
                  {{ household.name }}
                </option>
              </select>
            </div>
            <UButton color="primary" :loading="generatingLink" @click="generateLink">
              Tạo link thiệp
            </UButton>
          </div>
          <UAlert
            v-if="freshLink"
            color="success"
            variant="soft"
            icon="i-lucide-mail-heart"
            :title="`Link thiệp cho ${freshLink.householdName} (chỉ hiện một lần)`"
            :description="freshLink.url"
            class="mt-4"
            :actions="[{ label: 'Sao chép link', onClick: () => copyText(freshLink!.url, 'link thiệp') }]"
          />
          <p v-if="links.length === 0" class="mt-4 text-sm text-(--wh-text-muted)">
            Chưa tạo link thiệp nào.
          </p>
          <ul v-else class="mt-4 divide-y divide-(--wh-border)">
            <li v-for="link in links" :key="link.id" class="flex flex-wrap items-center justify-between gap-2 py-3">
              <div>
                <p class="font-medium">
                  {{ link.householdName ?? 'Hộ khách' }}
                  <UBadge v-if="link.revokedAt" color="error" variant="soft" class="ml-1">Đã thu hồi</UBadge>
                  <UBadge v-else color="success" variant="soft" class="ml-1">Đang hoạt động</UBadge>
                </p>
                <p class="text-sm text-(--wh-text-muted)">
                  Tạo {{ formatDateTime(link.createdAt) }}
                  <template v-if="link.lastViewedAt"> · khách mở lần cuối {{ formatDateTime(link.lastViewedAt) }}</template>
                  <template v-else> · khách chưa mở</template>
                </p>
              </div>
              <UButton v-if="!link.revokedAt" color="error" variant="soft" size="sm" @click="revokeLink(link)">
                Thu hồi
              </UButton>
            </li>
          </ul>
        </section>

        <!-- Moderation -->
        <section class="wh-card" aria-labelledby="moderation-heading">
          <h2 id="moderation-heading" class="text-lg font-bold">Duyệt lời chúc &amp; ảnh khách gửi</h2>
          <UAlert v-if="moderationError" color="error" variant="soft" :title="moderationError" class="mt-3" role="alert" />
          <div class="mt-4 grid items-start gap-6 lg:grid-cols-2">
            <div>
              <h3 class="font-semibold">Lời chúc ({{ wishes.length }})</h3>
              <p v-if="wishes.length === 0" class="mt-2 text-sm text-(--wh-text-muted)">
                Chưa có lời chúc nào từ khách.
              </p>
              <ul v-else class="mt-2 space-y-2">
                <li v-for="wish in wishes" :key="wish.id" class="rounded-xl border border-(--wh-border) p-3">
                  <p class="text-sm">
                    <strong>{{ wish.name }}</strong>
                    <UBadge
                      :color="wish.status === 'approved' ? 'success' : wish.status === 'hidden' ? 'error' : 'warning'"
                      variant="soft"
                      class="ml-1"
                    >
                      {{ moderationLabel(wish.status) }}
                    </UBadge>
                    <span class="text-(--wh-text-muted)"> · {{ formatDateTime(wish.createdAt) }}</span>
                  </p>
                  <p class="mt-1 text-sm whitespace-pre-line">{{ wish.message }}</p>
                  <div class="mt-2 flex gap-1.5">
                    <UButton v-if="wish.status !== 'approved'" color="success" variant="soft" size="xs" @click="moderateWish(wish, 'approved')">Duyệt</UButton>
                    <UButton v-if="wish.status !== 'hidden'" color="error" variant="soft" size="xs" @click="moderateWish(wish, 'hidden')">Ẩn</UButton>
                    <UButton v-if="wish.status !== 'pending'" color="neutral" variant="soft" size="xs" @click="moderateWish(wish, 'pending')">Chờ duyệt</UButton>
                  </div>
                </li>
              </ul>
            </div>
            <div>
              <h3 class="font-semibold">Ảnh khách gửi ({{ photos.length }})</h3>
              <p v-if="photos.length === 0" class="mt-2 text-sm text-(--wh-text-muted)">
                Chưa có ảnh nào từ khách.
              </p>
              <div v-else class="mt-2 grid gap-3 sm:grid-cols-2">
                <figure v-for="photo in photos" :key="photo.id" class="overflow-hidden rounded-xl border border-(--wh-border)">
                  <img :src="photo.imageUrl" :alt="photo.caption ?? 'Ảnh khách gửi'" class="h-36 w-full object-cover" loading="lazy" />
                  <figcaption class="p-3">
                    <p class="text-sm">
                      <strong>{{ photo.name ?? 'Khách mời' }}</strong>
                      <UBadge
                        :color="photo.status === 'approved' ? 'success' : photo.status === 'hidden' ? 'error' : 'warning'"
                        variant="soft"
                        class="ml-1"
                      >
                        {{ moderationLabel(photo.status) }}
                      </UBadge>
                    </p>
                    <p v-if="photo.caption" class="mt-0.5 text-sm">{{ photo.caption }}</p>
                    <div class="mt-2 flex gap-1.5">
                      <UButton v-if="photo.status !== 'approved'" color="success" variant="soft" size="xs" @click="moderatePhoto(photo, 'approved')">Duyệt</UButton>
                      <UButton v-if="photo.status !== 'hidden'" color="error" variant="soft" size="xs" @click="moderatePhoto(photo, 'hidden')">Ẩn</UButton>
                    </div>
                  </figcaption>
                </figure>
              </div>
            </div>
          </div>
        </section>
      </template>
    </div>
  </PlanningProjectShell>
</template>
