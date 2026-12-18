<script setup lang="ts">
// Public landing page (SSR, SEO). Copy describes the intended product per
// docs/01-product; no invented user counts, prices or vendor listings.
const config = useRuntimeConfig();
const siteUrl = (config.public.siteUrl as string).replace(/\/$/, '');

useSeoMeta({
  title: 'Wedding Hub - Nền tảng cưới trọn gói cho cặp đôi Việt',
  description:
    'Wedding Hub giúp cặp đôi lên kế hoạch cưới, quản lý khách mời, thiệp online và tìm nhà cung cấp dịch vụ cưới theo danh mục, địa bàn tại Việt Nam.',
  ogTitle: 'Wedding Hub - Nền tảng cưới trọn gói',
  ogDescription:
    'Lên kế hoạch cưới, quản lý khách mời, thiệp online và tìm nhà cung cấp dịch vụ cưới tại Việt Nam.',
  ogType: 'website',
  ogUrl: `${siteUrl}/`,
  ogLocale: 'vi_VN',
  twitterCard: 'summary_large_image',
});

const demo = isDemoMode();
const { categories, provinces } = useReferenceData();
await Promise.all([categories, provinces]);

const topCategories = computed(() =>
  [...(categories.data.value ?? [])]
    .filter((category) => !category.parentCode)
    .sort((a, b) => a.sortOrder - b.sortOrder),
);
const provinceNames = computed(() =>
  (provinces.data.value ?? []).map((province) => province.nameVi),
);

const coupleFeatures = [
  {
    icon: 'i-lucide-list-checks',
    title: 'Kế hoạch & checklist',
    text: 'Checklist theo nghi lễ và vùng miền, hạn chót rõ ràng cho từng lễ: dạm ngõ, ăn hỏi, gia tiên, rước dâu.',
  },
  {
    icon: 'i-lucide-users',
    title: 'Khách mời & RSVP',
    text: 'Danh sách khách theo hộ, thiệp online riêng từng hộ và xác nhận tham dự theo từng lễ, khách không cần tạo tài khoản.',
  },
  {
    icon: 'i-lucide-wallet',
    title: 'Ngân sách minh bạch',
    text: 'Dự toán, báo giá, đã trả và còn nợ theo từng hạng mục, tách rõ phần hai nhà cùng quản lý.',
  },
  {
    icon: 'i-lucide-mail-heart',
    title: 'Thiệp & website cưới',
    text: 'Thiệp online mở nhanh trên điện thoại, kèm lịch trình, bản đồ chỉ đường và album ảnh của hai bạn.',
  },
];

const vendorFeatures = [
  {
    icon: 'i-lucide-store',
    title: 'Gian hàng công khai',
    text: 'Hồ sơ nhà cung cấp với portfolio, gói dịch vụ và khu vực phục vụ để cặp đôi tìm thấy theo danh mục, địa bàn.',
  },
  {
    icon: 'i-lucide-calendar-check',
    title: 'Lịch & giữ lịch',
    text: 'Lịch khả dụng theo tài nguyên (sảnh, ekip, váy, xe), giữ lịch tạm và xác nhận đặt chỗ không trùng.',
  },
  {
    icon: 'i-lucide-file-text',
    title: 'Báo giá & hợp đồng',
    text: 'Báo giá theo hạng mục gồm/không gồm, hợp đồng và lịch thanh toán rõ ràng cho cả hai bên.',
  },
  {
    icon: 'i-lucide-briefcase',
    title: 'Vận hành nội bộ',
    text: 'CRM khách hàng, phân công ekip, tồn kho và phiếu vận hành tiệc cho studio, nhà hàng và freelancer.',
  },
];
</script>

<template>
  <div>
    <!-- Hero -->
    <section class="bg-(--wh-brand-soft)">
      <div class="mx-auto w-full max-w-6xl px-4 py-16 sm:px-6 sm:py-20">
        <p class="font-semibold text-(--wh-accent)">
          Nền tảng cưới cho cặp đôi và nhà cung cấp Việt Nam
        </p>
        <h1 class="mt-3 max-w-3xl text-4xl font-bold leading-tight sm:text-5xl">
          Chuẩn bị đám cưới gọn gàng, từ kế hoạch đến ngày trọng đại
        </h1>
        <p class="mt-4 max-w-2xl text-lg text-(--wh-text-muted)">
          Wedding Hub đang được xây dựng theo từng giai đoạn: hiện tại đã có
          tài khoản, tổ chức và danh mục dịch vụ; kế hoạch cưới, khách mời,
          thiệp online và đặt dịch vụ sẽ mở dần ở các giai đoạn tiếp theo.
        </p>
        <div class="mt-8 flex flex-wrap gap-3">
          <UButton to="/dang-ky" color="primary" size="lg">
            Tạo tài khoản miễn phí
          </UButton>
          <UButton to="/danh-muc" color="neutral" variant="outline" size="lg">
            Xem danh mục dịch vụ
          </UButton>
        </div>
      </div>
    </section>

    <!-- Demo shortcuts (demo mode only) -->
    <section v-if="demo" class="border-b border-(--wh-border)">
      <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
        <h2 class="text-2xl font-bold">Xem trước bản demo</h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Các trang dưới đây dùng dữ liệu mẫu được gắn nhãn demo để bạn xem
          trước giao diện; chưa có dữ liệu thật hay đặt lịch thật.
        </p>
        <div class="mt-5 flex flex-wrap gap-3">
          <UButton to="/nha-cung-cap" color="primary">
            Nhà cung cấp mẫu
          </UButton>
          <UButton
            to="/nha-cung-cap/studio-anh-cuoi-demo"
            color="neutral"
            variant="outline"
          >
            Hồ sơ nhà cung cấp mẫu
          </UButton>
          <UButton to="/cam-nang" color="neutral" variant="outline">
            Cẩm nang mẫu
          </UButton>
          <UButton to="/bang-gia" color="neutral" variant="outline">
            Bảng giá (giá giả định)
          </UButton>
          <UButton
            :to="`/cuoi/${DEMO_WEDDING_SLUG}`"
            color="neutral"
            variant="outline"
          >
            Trang cưới mẫu
          </UButton>
          <UButton
            :to="`/thiep/${DEMO_INVITATION_TOKEN}`"
            color="neutral"
            variant="outline"
          >
            Thiệp mời mẫu
          </UButton>
        </div>
      </div>
    </section>

    <!-- Service categories -->
    <section class="mx-auto w-full max-w-6xl px-4 py-14 sm:px-6">
      <div class="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h2 class="text-2xl font-bold sm:text-3xl">Danh mục dịch vụ cưới</h2>
          <p class="mt-1 text-(--wh-text-muted)">
            Từ studio, váy cưới đến nhà hàng, tráp lễ vật và đội bê tráp.
          </p>
        </div>
        <UButton to="/danh-muc" color="primary" variant="soft">
          Tất cả danh mục
        </UButton>
      </div>
      <div class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <CategoryCard
          v-for="category in topCategories"
          :key="category.code"
          :category="category"
        />
      </div>
    </section>

    <!-- For couples -->
    <section class="bg-(--wh-surface-muted)">
      <div class="mx-auto w-full max-w-6xl px-4 py-14 sm:px-6">
        <h2 class="text-2xl font-bold sm:text-3xl">Cho cặp đôi và gia đình</h2>
        <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
          Một nơi để hai nhà cùng theo dõi tiến độ, thay cho sổ tay và bảng
          tính rời rạc.
        </p>
        <div class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
          <article
            v-for="feature in coupleFeatures"
            :key="feature.title"
            class="rounded-xl border border-(--wh-border) bg-(--wh-surface) p-5"
          >
            <UIcon :name="feature.icon" class="size-7 text-(--wh-brand)" aria-hidden="true" />
            <h3 class="mt-3 font-semibold">{{ feature.title }}</h3>
            <p class="mt-1 text-sm text-(--wh-text-muted)">{{ feature.text }}</p>
          </article>
        </div>
      </div>
    </section>

    <!-- For vendors -->
    <section class="mx-auto w-full max-w-6xl px-4 py-14 sm:px-6">
      <h2 class="text-2xl font-bold sm:text-3xl">Cho nhà cung cấp dịch vụ cưới</h2>
      <p class="mt-1 max-w-2xl text-(--wh-text-muted)">
        Studio, nhà hàng, makeup, xe hoa, freelancer: quản lý lịch, báo giá và
        vận hành trên cùng một hệ thống với gian hàng công khai của bạn.
      </p>
      <div class="mt-8 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <article
          v-for="feature in vendorFeatures"
          :key="feature.title"
          class="rounded-xl border border-(--wh-border) bg-(--wh-surface) p-5"
        >
          <UIcon :name="feature.icon" class="size-7 text-(--wh-accent)" aria-hidden="true" />
          <h3 class="mt-3 font-semibold">{{ feature.title }}</h3>
          <p class="mt-1 text-sm text-(--wh-text-muted)">{{ feature.text }}</p>
        </article>
      </div>
      <div class="mt-8">
        <UButton to="/dang-ky" color="primary" size="lg">
          Đăng ký tài khoản nhà cung cấp
        </UButton>
      </div>
    </section>

    <!-- Provinces strip -->
    <section class="border-t border-(--wh-border) bg-(--wh-accent-soft)">
      <div class="mx-auto w-full max-w-6xl px-4 py-12 sm:px-6">
        <h2 class="text-2xl font-bold">Địa bàn phục vụ</h2>
        <p class="mt-1 text-(--wh-text-muted)">
          Danh mục tỉnh/thành đang mở trên hệ thống:
        </p>
        <ul class="mt-5 flex flex-wrap gap-2" aria-label="Danh sách tỉnh thành">
          <li
            v-for="name in provinceNames"
            :key="name"
            class="rounded-full border border-(--wh-border) bg-(--wh-surface) px-3 py-1 text-sm"
          >
            {{ name }}
          </li>
        </ul>
      </div>
    </section>
  </div>
</template>
