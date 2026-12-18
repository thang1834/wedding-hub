<script setup lang="ts">
// Site footer: short honest description and public links only.
const year = new Date().getFullYear();
</script>

<template>
  <footer class="border-t border-(--wh-border) bg-(--wh-surface-muted)">
    <div class="mx-auto grid w-full max-w-6xl gap-8 px-4 py-10 sm:grid-cols-3 sm:px-6">
      <div>
        <p class="flex items-center gap-2 font-bold text-(--wh-brand)">
          <UIcon name="i-lucide-heart-handshake" class="size-5" aria-hidden="true" />
          Wedding Hub
        </p>
        <p class="mt-2 text-sm text-(--wh-text-muted)">
          Nền tảng cưới trọn gói cho cặp đôi và nhà cung cấp dịch vụ cưới tại
          Việt Nam, đang được xây dựng theo từng giai đoạn.
        </p>
      </div>
      <nav aria-label="Khám phá">
        <p class="font-semibold">Khám phá</p>
        <ul class="mt-2 space-y-1 text-sm text-(--wh-text-muted)">
          <li><NuxtLink to="/danh-muc" class="hover:text-(--wh-brand)">Danh mục dịch vụ cưới</NuxtLink></li>
          <li><NuxtLink to="/ke-hoach" class="hover:text-(--wh-brand)">Kế hoạch cưới cho cặp đôi</NuxtLink></li>
          <li><NuxtLink to="/dang-ky" class="hover:text-(--wh-brand)">Tạo tài khoản</NuxtLink></li>
          <li><NuxtLink to="/dang-nhap" class="hover:text-(--wh-brand)">Đăng nhập</NuxtLink></li>
        </ul>
      </nav>
      <div>
        <p class="font-semibold">Giai đoạn hiện tại</p>
        <p class="mt-2 text-sm text-(--wh-text-muted)">
          Đã mở kế hoạch cưới cho cặp đôi: checklist, ngân sách, khách mời,
          sơ đồ bàn, trang cưới và thiệp online. Marketplace nhà cung cấp sẽ
          mở ở giai đoạn tiếp theo.
        </p>
      </div>
    </div>
    <div class="border-t border-(--wh-border) py-4 text-center text-sm text-(--wh-text-muted)">
      © {{ year }} Wedding Hub
    </div>
  </footer>
</template>
