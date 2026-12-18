<script setup lang="ts">
import type { Quote } from '~/types/marketplace';

// Side-by-side quote comparison: one column per quote so line items, VAT
// treatment, validity and totals line up. VAT is stated explicitly —
// "đã gồm VAT" vs "chưa gồm VAT" — because totals are not comparable
// otherwise.
const props = defineProps<{ quotes: Quote[] }>();

const lowestTotal = computed(() => {
  const totals = props.quotes
    .map((quote) => quote.totalVnd)
    .filter((total): total is number => total !== null && total !== undefined);
  return totals.length > 1 ? Math.min(...totals) : null;
});

function lineAmount(item: {
  quantity?: number | null;
  unitPriceVnd?: number | null;
  amountVnd?: number | null;
}): number | null {
  if (item.amountVnd !== null && item.amountVnd !== undefined) {
    return item.amountVnd;
  }
  if (
    item.quantity !== null &&
    item.quantity !== undefined &&
    item.unitPriceVnd !== null &&
    item.unitPriceVnd !== undefined
  ) {
    return item.quantity * item.unitPriceVnd;
  }
  return null;
}
</script>

<template>
  <div class="overflow-x-auto">
    <table class="wh-table min-w-[640px]">
      <thead>
        <tr>
          <th scope="col" class="w-40">Hạng mục so sánh</th>
          <th v-for="quote in quotes" :key="quote.id" scope="col">
            <span class="block text-base font-bold text-(--wh-text)">
              {{ quote.vendorName ?? 'Nhà cung cấp' }}
            </span>
            <span class="mt-1 flex flex-wrap gap-1">
              <UBadge color="neutral" variant="soft">
                {{ quoteStatusLabel(quote.status) }}
              </UBadge>
              <UBadge v-if="quote.version" color="neutral" variant="soft">
                Bản {{ quote.version }}
              </UBadge>
              <UBadge
                v-if="lowestTotal !== null && quote.totalVnd === lowestTotal"
                color="success"
                variant="soft"
              >
                Tổng thấp nhất
              </UBadge>
            </span>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr>
          <th scope="row">Chi tiết hạng mục</th>
          <td v-for="quote in quotes" :key="quote.id">
            <ul v-if="(quote.lineItems?.length ?? 0) > 0" class="space-y-1.5">
              <li
                v-for="(item, index) in quote.lineItems"
                :key="index"
                class="flex items-baseline justify-between gap-3"
              >
                <span>
                  {{ item.label }}
                  <span
                    v-if="item.quantity && item.quantity !== 1"
                    class="text-(--wh-text-muted)"
                  >
                    × {{ item.quantity }}
                    <template v-if="item.unitPriceVnd">
                      ({{ formatMoney(item.unitPriceVnd) }}/đơn vị)
                    </template>
                  </span>
                </span>
                <span class="tabular-nums whitespace-nowrap">
                  {{ formatMoney(lineAmount(item)) }}
                </span>
              </li>
            </ul>
            <span v-else class="text-(--wh-text-muted)">
              Báo giá không kèm chi tiết hạng mục.
            </span>
          </td>
        </tr>
        <tr>
          <th scope="row">Tạm tính</th>
          <td v-for="quote in quotes" :key="quote.id" class="num">
            {{ formatMoney(quote.subtotalVnd) }}
          </td>
        </tr>
        <tr>
          <th scope="row">VAT</th>
          <td v-for="quote in quotes" :key="quote.id">
            <template v-if="quote.vatIncluded">
              <UBadge color="success" variant="soft">Đã gồm VAT</UBadge>
              <span v-if="quote.vatAmountVnd" class="ml-1 tabular-nums">
                ({{ formatMoney(quote.vatAmountVnd) }})
              </span>
            </template>
            <template v-else>
              <UBadge color="warning" variant="soft">VAT tính thêm</UBadge>
              <span v-if="quote.vatAmountVnd" class="ml-1 tabular-nums">
                + {{ formatMoney(quote.vatAmountVnd) }}
                <template v-if="quote.vatRatePercent">
                  ({{ quote.vatRatePercent }}%)
                </template>
                đã cộng vào tổng
              </span>
            </template>
          </td>
        </tr>
        <tr>
          <th scope="row">Tổng cộng</th>
          <td
            v-for="quote in quotes"
            :key="quote.id"
            class="num text-base font-bold text-(--wh-brand)"
          >
            {{ formatMoney(quote.totalVnd) }}
            <span class="block text-xs font-normal text-(--wh-text-muted)">
              {{ quote.vatIncluded ? 'đã gồm VAT' : 'đã cộng VAT vào tổng' }}
            </span>
          </td>
        </tr>
        <tr>
          <th scope="row">Hiệu lực báo giá</th>
          <td v-for="quote in quotes" :key="quote.id">
            <template v-if="quote.validUntil">
              Đến {{ formatDate(quote.validUntil) }}
            </template>
            <span v-else class="text-(--wh-text-muted)">Không ghi hạn</span>
          </td>
        </tr>
        <tr>
          <th scope="row">Không bao gồm</th>
          <td v-for="quote in quotes" :key="quote.id">
            <ul
              v-if="(quote.excludes?.length ?? 0) > 0"
              class="list-disc space-y-0.5 pl-4"
            >
              <li v-for="item in quote.excludes" :key="item">{{ item }}</li>
            </ul>
            <span v-else class="text-(--wh-text-muted)">Không ghi</span>
          </td>
        </tr>
        <tr>
          <th scope="row">Điều khoản</th>
          <td v-for="quote in quotes" :key="quote.id" class="whitespace-pre-line">
            {{ quote.terms || 'Không ghi' }}
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>
