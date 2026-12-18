<script setup lang="ts">
// Registration with email and/or VN phone number (at least one required).
useSeoMeta({
  title: 'Đăng ký tài khoản',
  description:
    'Tạo tài khoản Wedding Hub để lên kế hoạch cưới hoặc mở hồ sơ nhà cung cấp dịch vụ cưới.',
  robots: 'noindex',
});

const auth = useAuthStore();

const state = reactive({
  displayName: '',
  email: '',
  phone: '',
  password: '',
  confirmPassword: '',
});
const errors = reactive<Record<string, string>>({});
const formError = ref<string | null>(null);
const submitting = ref(false);

async function onSubmit() {
  formError.value = null;
  for (const key of Object.keys(errors)) delete errors[key];

  const parsed = registerSchema.safeParse(state);
  if (!parsed.success) {
    Object.assign(errors, fieldErrorsFromZod(parsed.error));
    return;
  }

  submitting.value = true;
  try {
    await auth.register({
      displayName: parsed.data.displayName,
      email: parsed.data.email || undefined,
      phone: parsed.data.phone || undefined,
      password: parsed.data.password,
    });
    await navigateTo('/bang-dieu-khien');
  } catch (error) {
    if (error instanceof ApiError) {
      formError.value = error.message;
      for (const fieldError of error.fieldErrors) {
        errors[fieldError.field] = fieldError.message;
      }
    } else {
      formError.value = 'Đăng ký không thành công. Vui lòng thử lại.';
    }
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <div class="mx-auto w-full max-w-md px-4 py-14 sm:px-6">
    <h1 class="text-3xl font-bold">Đăng ký tài khoản</h1>
    <p class="mt-2 text-(--wh-text-muted)">
      Dành cho cặp đôi, gia đình và nhà cung cấp dịch vụ cưới. Nhập email
      hoặc số điện thoại (hoặc cả hai).
    </p>

    <UAlert
      v-if="formError"
      color="error"
      variant="soft"
      icon="i-lucide-circle-alert"
      :title="formError"
      class="mt-6"
      role="alert"
    />

    <form class="mt-6 space-y-5" novalidate @submit.prevent="onSubmit">
      <UFormField
        label="Họ tên hiển thị"
        name="displayName"
        required
        :error="errors.displayName"
      >
        <UInput
          v-model="state.displayName"
          type="text"
          autocomplete="name"
          placeholder="Nguyễn Văn A"
          class="w-full"
        />
      </UFormField>

      <UFormField label="Email" name="email" :error="errors.email">
        <UInput
          v-model="state.email"
          type="email"
          autocomplete="email"
          placeholder="ban@example.com"
          class="w-full"
        />
      </UFormField>

      <UFormField
        label="Số điện thoại"
        name="phone"
        hint="Số di động Việt Nam, ví dụ 0901234567"
        :error="errors.phone"
      >
        <UInput
          v-model="state.phone"
          type="tel"
          autocomplete="tel"
          placeholder="0901234567"
          class="w-full"
        />
      </UFormField>

      <UFormField
        label="Mật khẩu"
        name="password"
        required
        hint="Tối thiểu 8 ký tự, có cả chữ và số"
        :error="errors.password"
      >
        <UInput
          v-model="state.password"
          type="password"
          autocomplete="new-password"
          placeholder="Tạo mật khẩu"
          class="w-full"
        />
      </UFormField>

      <UFormField
        label="Nhập lại mật khẩu"
        name="confirmPassword"
        required
        :error="errors.confirmPassword"
      >
        <UInput
          v-model="state.confirmPassword"
          type="password"
          autocomplete="new-password"
          placeholder="Nhập lại mật khẩu"
          class="w-full"
        />
      </UFormField>

      <UButton
        type="submit"
        color="primary"
        size="lg"
        block
        :loading="submitting"
        :disabled="submitting"
      >
        Tạo tài khoản
      </UButton>
    </form>

    <p class="mt-6 text-center text-sm text-(--wh-text-muted)">
      Đã có tài khoản?
      <NuxtLink to="/dang-nhap" class="font-semibold text-(--wh-brand) hover:underline">
        Đăng nhập
      </NuxtLink>
    </p>
  </div>
</template>
