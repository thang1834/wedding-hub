<script setup lang="ts">
import type { Coupon } from '~/types/marketplace';

// One coupon/offer tile with copy-code action. Validity comes from the
// API only; expired coupons are labelled, never hidden silently.
const props = defineProps<{ coupon: Coupon }>();
const toast = useToast();

const expired = computed(() => {
  if (!props.coupon.validUntil) return false;
  const until = parseDate(props.coupon.validUntil);
  return until !== null && until.getTime() < Date.now();
});

async function copyCode() {
  try {
    await navigator.clipboard.writeText(props.coupon.code);
    toast.add({ title: `Đã sao chép mã ${props.coupon.code}`, color: 'success' });
  } catch {
    toast.add({
      title: 'Không sao chép tự động được',
      description: `Mã của bạn: ${props.coupon.code}`,
      color: 'warning',
    });
  }
}
</script>

<template>
  <article
    class="rounded-xl border border-dashed border-(--wh-accent) bg-(--wh-accent-soft) p-4"
  >
    <div class="flex flex-wrap items-center gap-2">
      <UBadge color="warning" variant="soft">
        {{ couponKindLabel(coupon.kind) }}
      </UBadge>
      <UBadge v-if="expired" color="error" variant="soft">Đã hết hạn</UBadge>
    </div>
    <p class="mt-2 font-semibold">{{ coupon.title ?? discountText(coupon) }}</p>
    <p v-if="coupon.title" class="text-sm text-(--wh-text-muted)">
      {{ discountText(coupon) }}
    </p>
    <p
      v-if="coupon.minAmountVnd ?? coupon.minOrderVnd"
      class="mt-1 text-sm text-(--wh-text-muted)"
    >
      Áp dụng cho đơn từ {{ formatMoney(coupon.minAmountVnd ?? coupon.minOrderVnd) }}
    </p>
    <p v-if="coupon.validUntil" class="mt-1 text-sm text-(--wh-text-muted)">
      Hạn dùng: {{ formatDate(coupon.validUntil) }}
    </p>
    <div class="mt-3 flex items-center gap-2">
      <code
        class="rounded-lg border border-(--wh-border) bg-(--wh-surface) px-2.5 py-1 font-mono text-sm font-bold tracking-wide"
      >
        {{ coupon.code }}
      </code>
      <UButton
        color="neutral"
        variant="soft"
        size="sm"
        icon="i-lucide-copy"
        :disabled="expired"
        @click="copyCode"
      >
        Sao chép mã
      </UButton>
    </div>
  </article>
</template>
