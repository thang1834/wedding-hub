<script setup lang="ts">
// Login with email or VN phone number as the identifier.
useSeoMeta({
  title: 'Đăng nhập',
  description: 'Đăng nhập Wedding Hub bằng email hoặc số điện thoại.',
  robots: 'noindex',
});

const auth = useAuthStore();
const route = useRoute();

const state = reactive({ identifier: '', password: '' });
const errors = reactive<Record<string, string>>({});
const formError = ref<string | null>(null);
const submitting = ref(false);

async function onSubmit() {
  formError.value = null;
  for (const key of Object.keys(errors)) delete errors[key];

  const parsed = loginSchema.safeParse(state);
  if (!parsed.success) {
    Object.assign(errors, fieldErrorsFromZod(parsed.error));
    return;
  }

  submitting.value = true;
  try {
    const identifier = parsed.data.identifier.includes('@')
      ? parsed.data.identifier
      : normalizePhone(parsed.data.identifier);
    await auth.login(identifier, parsed.data.password);
    const redirect =
      typeof route.query.redirect === 'string' &&
      route.query.redirect.startsWith('/')
        ? route.query.redirect
        : '/bang-dieu-khien';
    await navigateTo(redirect);
  } catch (error) {
    if (error instanceof ApiError) {
      formError.value = error.message;
      for (const fieldError of error.fieldErrors) {
        errors[fieldError.field] = fieldError.message;
      }
    } else {
      formError.value = 'Đăng nhập không thành công. Vui lòng thử lại.';
    }
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <div class="mx-auto w-full max-w-md px-4 py-14 sm:px-6">
    <h1 class="text-3xl font-bold">Đăng nhập</h1>
    <p class="mt-2 text-(--wh-text-muted)">
      Chào mừng bạn quay lại Wedding Hub.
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
        label="Email hoặc số điện thoại"
        name="identifier"
        required
        :error="errors.identifier"
      >
        <UInput
          v-model="state.identifier"
          type="text"
          autocomplete="username"
          placeholder="ban@example.com hoặc 0901234567"
          class="w-full"
        />
      </UFormField>

      <UFormField
        label="Mật khẩu"
        name="password"
        required
        :error="errors.password"
      >
        <UInput
          v-model="state.password"
          type="password"
          autocomplete="current-password"
          placeholder="Nhập mật khẩu"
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
        Đăng nhập
      </UButton>
    </form>

    <p class="mt-6 text-center text-sm text-(--wh-text-muted)">
      Chưa có tài khoản?
      <NuxtLink to="/dang-ky" class="font-semibold text-(--wh-brand) hover:underline">
        Đăng ký ngay
      </NuxtLink>
    </p>
  </div>
</template>
