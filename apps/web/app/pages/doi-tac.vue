<script setup lang="ts">
import type { PartnerCommission, ReferralCode } from '~/types/growth';

// Partner referrals (GĐ5, feature 97): referral codes/links, commission
// ledger and statement for partners, plus claiming someone else's code
// so the referral is attributed. Commission rates are not decided yet.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Đối tác giới thiệu', robots: 'noindex' });

const api = useApi();
const toast = useToast();
const busy = ref<string | null>(null);

const codes = ref<ReferralCode[]>([]);
const codesLoading = ref(true);
const codesError = ref<unknown>(null);
const codeForm = reactive({ label: '' });

const commissions = ref<PartnerCommission[]>([]);
const commissionsLoading = ref(true);
const commissionsError = ref<unknown>(null);

const statement = ref<unknown>(null);
const statementLoading = ref(true);
const statementError = ref<unknown>(null);
const statementRows = computed(() =>
  growthStatRows(statement.value, {
    totalCommissionVnd: 'Tổng hoa hồng',
    pendingVnd: 'Đang chờ thanh toán',
    paidVnd: 'Đã thanh toán',
    availableVnd: 'Có thể rút',
    referrals: 'Lượt giới thiệu',
    conversions: 'Chuyển đổi',
    period: 'Kỳ sao kê',
    currency: 'Đơn vị tiền',
  }),
);

const claimForm = reactive({ code: '' });
const claimResult = ref<string | null>(null);

async function loadCodes() {
  codesLoading.value = true;
  codesError.value = null;
  try {
    codes.value = growthItems(
      await api.get<ReferralCode[] | { items: ReferralCode[] }>(
        '/partner/referral-codes',
      ),
    );
  } catch (err) {
    codesError.value = err;
    codes.value = [];
  } finally {
    codesLoading.value = false;
  }
}

async function loadCommissions() {
  commissionsLoading.value = true;
  commissionsError.value = null;
  try {
    commissions.value = growthItems(
      await api.get<PartnerCommission[] | { items: PartnerCommission[] }>(
        '/partner/commissions',
      ),
    );
  } catch (err) {
    commissionsError.value = err;
    commissions.value = [];
  } finally {
    commissionsLoading.value = false;
  }
}

async function loadStatement() {
  statementLoading.value = true;
  statementError.value = null;
  try {
    statement.value = await api.get('/partner/statement');
  } catch (err) {
    statementError.value = err;
    statement.value = null;
  } finally {
    statementLoading.value = false;
  }
}

async function createCode() {
  busy.value = 'code-create';
  try {
    await api.post('/partner/referral-codes', {
      label: optionalText(codeForm.label),
    });
    codeForm.label = '';
    toast.add({ title: 'Đã tạo mã giới thiệu', color: 'success' });
    await loadCodes();
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Tạo mã giới thiệu không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function claimCode() {
  const code = claimForm.code.trim();
  if (!code) {
    toast.add({ title: 'Hãy nhập mã giới thiệu', color: 'warning' });
    return;
  }
  busy.value = 'claim';
  claimResult.value = null;
  try {
    await api.post('/referrals/claim', { code });
    claimResult.value = `Đã ghi nhận mã giới thiệu “${code}” cho tài khoản của bạn.`;
    claimForm.code = '';
    toast.add({ title: 'Đã ghi nhận mã giới thiệu', color: 'success' });
  } catch (err) {
    toast.add({
      title: errorMessage(err, 'Ghi nhận mã giới thiệu không thành công.'),
      color: 'error',
    });
  } finally {
    busy.value = null;
  }
}

async function copyText(text: string, label: string) {
  try {
    await navigator.clipboard.writeText(text);
    toast.add({ title: `Đã sao chép ${label}`, color: 'success' });
  } catch {
    toast.add({
      title: 'Không sao chép tự động được, hãy chọn và sao chép thủ công',
      color: 'warning',
    });
  }
}

function referralLink(code: ReferralCode): string | null {
  if (code.url) return code.url;
  if (!code.code) return null;
  const origin =
    typeof window !== 'undefined' ? window.location.origin : '';
  return `${origin}/dang-ky?ref=${encodeURIComponent(code.code)}`;
}

onMounted(() => {
  loadCodes();
  loadCommissions();
  loadStatement();
});
</script>

<template>
  <div class="mx-auto w-full max-w-6xl px-4 py-10 sm:px-6">
    <h1 class="text-3xl font-bold">Đối tác giới thiệu</h1>
    <p class="mt-2 max-w-2xl text-(--wh-text-muted)">
      Tạo mã/link giới thiệu, theo dõi hoa hồng và sao kê đối tác. Tỷ lệ
      hoa hồng hiện là mặc định giả định — chờ chốt, chưa phải cam kết chi
      trả chính thức.
    </p>

    <div class="mt-8 grid gap-6 lg:grid-cols-2">
      <!-- Referral codes -->
      <section aria-labelledby="codes-heading" class="wh-card self-start">
        <h2 id="codes-heading" class="text-xl font-bold">Mã giới thiệu của tôi</h2>
        <div class="mt-4">
          <PlanningState
            :loading="codesLoading"
            :error="codesError"
            :empty="codes.length === 0"
            empty-text="Chưa có mã giới thiệu nào. Tạo mã đầu tiên ở biểu mẫu bên dưới."
            error-fallback="Không tải được mã giới thiệu."
            @retry="loadCodes"
          >
            <ul class="space-y-3">
              <li
                v-for="code in codes"
                :key="code.id"
                class="rounded-xl bg-(--wh-surface-muted) px-4 py-3"
              >
                <div class="flex flex-wrap items-center gap-2">
                  <code class="font-bold">{{ code.code ?? code.id }}</code>
                  <span v-if="code.label" class="text-sm text-(--wh-text-muted)">
                    {{ code.label }}
                  </span>
                  <span class="ml-auto flex gap-1">
                    <UButton
                      v-if="code.code"
                      size="xs"
                      color="neutral"
                      variant="soft"
                      icon="i-lucide-copy"
                      @click="copyText(code.code, 'mã giới thiệu')"
                    >
                      Sao chép mã
                    </UButton>
                    <UButton
                      v-if="referralLink(code)"
                      size="xs"
                      color="primary"
                      variant="soft"
                      icon="i-lucide-link"
                      @click="copyText(referralLink(code) ?? '', 'link giới thiệu')"
                    >
                      Sao chép link
                    </UButton>
                  </span>
                </div>
                <p
                  v-if="code.clicks !== undefined || code.conversions !== undefined"
                  class="mt-1 text-sm text-(--wh-text-muted)"
                >
                  {{ code.clicks ?? 0 }} lượt mở · {{ code.conversions ?? 0 }}
                  chuyển đổi
                </p>
                <p
                  v-if="referralLink(code)"
                  class="mt-1 text-sm break-all text-(--wh-text-muted)"
                >
                  {{ referralLink(code) }}
                </p>
              </li>
            </ul>
          </PlanningState>
        </div>

        <form class="mt-5 space-y-3" @submit.prevent="createCode">
          <div>
            <label class="wh-label" for="referral-label">
              Nhãn mã (để bạn phân biệt kênh chia sẻ)
            </label>
            <input
              id="referral-label"
              v-model="codeForm.label"
              class="wh-input"
              type="text"
              placeholder="Ví dụ: Facebook cá nhân, hội nhóm cưới"
            />
          </div>
          <UButton
            type="submit"
            color="primary"
            :loading="busy === 'code-create'"
            :disabled="busy !== null"
          >
            Tạo mã giới thiệu
          </UButton>
        </form>
      </section>

      <!-- Claim + statement -->
      <div class="space-y-6">
        <section aria-labelledby="claim-heading" class="wh-card">
          <h2 id="claim-heading" class="text-xl font-bold">
            Nhập mã giới thiệu
          </h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Bạn được ai đó giới thiệu tới Wedding Hub? Nhập mã của họ để
            lượt giới thiệu được ghi nhận đúng người.
          </p>
          <UAlert
            v-if="claimResult"
            class="mt-4"
            color="success"
            variant="soft"
            icon="i-lucide-check"
            :title="claimResult"
            role="status"
          />
          <form class="mt-4 flex flex-wrap items-end gap-3" @submit.prevent="claimCode">
            <div class="min-w-52 flex-1">
              <label class="wh-label" for="claim-code">Mã giới thiệu *</label>
              <input
                id="claim-code"
                v-model="claimForm.code"
                class="wh-input"
                type="text"
                autocomplete="off"
                placeholder="Ví dụ: WH-ABC123"
              />
            </div>
            <UButton
              type="submit"
              color="primary"
              :loading="busy === 'claim'"
              :disabled="busy !== null"
            >
              Ghi nhận mã
            </UButton>
          </form>
        </section>

        <section aria-labelledby="statement-heading" class="wh-card">
          <h2 id="statement-heading" class="text-xl font-bold">Sao kê đối tác</h2>
          <div class="mt-4">
            <PlanningState
              :loading="statementLoading"
              :error="statementError"
              :empty="statementRows.length === 0"
              empty-text="Chưa có số liệu sao kê. Hoa hồng sẽ xuất hiện khi mã giới thiệu của bạn tạo chuyển đổi."
              error-fallback="Không tải được sao kê đối tác."
              @retry="loadStatement"
            >
              <dl class="grid gap-3 sm:grid-cols-2">
                <div
                  v-for="row in statementRows"
                  :key="row.label"
                  class="rounded-xl bg-(--wh-surface-muted) px-4 py-3"
                >
                  <dt class="text-sm text-(--wh-text-muted)">{{ row.label }}</dt>
                  <dd class="mt-1 font-semibold tabular-nums">{{ row.value }}</dd>
                </div>
              </dl>
            </PlanningState>
          </div>
        </section>
      </div>
    </div>

    <!-- Commissions -->
    <section aria-labelledby="commissions-heading" class="mt-10">
      <h2 id="commissions-heading" class="text-2xl font-bold">
        Hoa hồng
        <UBadge v-if="commissions.length > 0" color="neutral" variant="soft">
          {{ commissions.length }}
        </UBadge>
      </h2>
      <div class="mt-4">
        <PlanningState
          :loading="commissionsLoading"
          :error="commissionsError"
          :empty="commissions.length === 0"
          empty-text="Chưa có khoản hoa hồng nào."
          error-fallback="Không tải được danh sách hoa hồng."
          @retry="loadCommissions"
        >
          <div class="overflow-x-auto rounded-2xl border border-(--wh-border) bg-(--wh-surface)">
            <table class="wh-table">
              <thead>
                <tr>
                  <th scope="col">Thời gian</th>
                  <th scope="col">Nội dung</th>
                  <th scope="col">Mã giới thiệu</th>
                  <th scope="col" class="num">Hoa hồng</th>
                  <th scope="col">Trạng thái</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="commission in commissions" :key="commission.id">
                  <td class="whitespace-nowrap">
                    {{ formatDateTime(commission.createdAt) }}
                  </td>
                  <td>{{ commission.description ?? 'Hoa hồng giới thiệu' }}</td>
                  <td><code v-if="commission.referralCode">{{ commission.referralCode }}</code></td>
                  <td class="num font-semibold">
                    {{
                      formatMoney(
                        commission.amountVnd ?? commission.commissionVnd,
                      )
                    }}
                  </td>
                  <td>
                    <UBadge color="neutral" variant="soft">
                      {{ growthStatusLabel(commission.status) }}
                    </UBadge>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </PlanningState>
      </div>
    </section>
  </div>
</template>
