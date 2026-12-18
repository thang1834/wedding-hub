<script setup lang="ts">
// Shown instead of signed-in pages in demo mode: those areas need a
// real account and backend, which the static demo does not have.
</script>

<template>
  <div class="mx-auto w-full max-w-2xl px-4 py-20 text-center sm:px-6">
    <UIcon
      name="i-lucide-flask-conical"
      class="mx-auto size-12 text-(--wh-brand)"
      aria-hidden="true"
    />
    <h1 class="mt-4 text-2xl font-bold">Khu vực này chưa mở trong bản demo</h1>
    <p class="mt-2 text-(--wh-text-muted)">
      {{ DEMO_BANNER_TEXT }}. Đăng nhập, kế hoạch cưới, đặt lịch và quản trị
      nhà cung cấp cần máy chủ thật nên không hoạt động trên bản xem trước
      tĩnh này. Bạn vẫn xem được các trang công khai với dữ liệu mẫu được
      gắn nhãn rõ ràng.
    </p>
    <div class="mt-6 flex flex-wrap justify-center gap-3">
      <UButton to="/" color="primary">Về trang chủ demo</UButton>
      <UButton to="/nha-cung-cap" color="neutral" variant="outline">
        Xem nhà cung cấp mẫu
      </UButton>
      <UButton
        :to="`/cuoi/${DEMO_WEDDING_SLUG}`"
        color="neutral"
        variant="outline"
      >
        Xem trang cưới mẫu
      </UButton>
    </div>
  </div>
</template>
