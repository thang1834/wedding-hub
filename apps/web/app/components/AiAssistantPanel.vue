<script setup lang="ts">
import type {
  AiAssistantReply,
  ImportSuggestion,
  ImportSuggestionKind,
} from '~/types/growth';

// AI assistant panel (GĐ5, features 99–100): chat over the couple's own
// project data plus paste-to-import suggestions that only apply after
// explicit approval. The backend answers with local heuristics
// (`localHeuristic: true`) — no project data leaves Wedding Hub for an
// external AI provider, and the panel says so honestly.
const props = defineProps<{
  /** Wedding project to ground answers in; defaults to the selected/first project. */
  projectId?: string;
}>();

const api = useApi();
const toast = useToast();
const {
  projects,
  selectedProjectId,
  selectedProject,
  load: loadProjects,
} = useMyProjects();

const effectiveProjectId = computed(
  () => props.projectId ?? selectedProject.value?.id ?? null,
);

interface ChatMessage {
  role: 'user' | 'assistant';
  text: string;
  basis?: string[];
  localHeuristic?: boolean;
}

const messages = ref<ChatMessage[]>([]);
const draft = ref('');
const sending = ref(false);
const chatError = ref<string | null>(null);

async function sendMessage() {
  const message = draft.value.trim();
  if (!message) return;
  if (!effectiveProjectId.value) {
    chatError.value =
      'Hãy tạo hoặc chọn một kế hoạch cưới trước để trợ lý có dữ liệu của bạn mà trả lời.';
    return;
  }
  chatError.value = null;
  messages.value.push({ role: 'user', text: message });
  draft.value = '';
  sending.value = true;
  try {
    const reply = await api.post<AiAssistantReply>('/ai/assistant/messages', {
      projectId: effectiveProjectId.value,
      message,
    });
    messages.value.push({
      role: 'assistant',
      text: reply.reply,
      basis: reply.basis ?? [],
      localHeuristic: reply.localHeuristic,
    });
  } catch (err) {
    chatError.value = errorMessage(
      err,
      'Trợ lý chưa trả lời được. Vui lòng thử lại.',
    );
  } finally {
    sending.value = false;
  }
}

// --- Import suggestions -------------------------------------------------------
const suggestionKinds: Array<{ label: string; value: ImportSuggestionKind }> = [
  { label: 'Danh sách khách mời', value: 'guests' },
  { label: 'Báo giá nhà cung cấp', value: 'quote' },
  { label: 'Sơ đồ bàn', value: 'seating' },
  { label: 'Ngân sách', value: 'budget' },
];
const suggestionForm = reactive({
  kind: 'guests' as ImportSuggestionKind,
  text: '',
});
const suggestion = ref<ImportSuggestion | null>(null);
const suggestionBusy = ref<'create' | 'approve' | null>(null);
const suggestionError = ref<string | null>(null);

function suggestionItemText(item: unknown): string {
  if (typeof item === 'string') return item;
  if (item && typeof item === 'object') {
    const record = item as Record<string, unknown>;
    const name =
      record.name ?? record.title ?? record.label ?? record.householdName;
    const detail = Object.entries(record)
      .filter(
        ([key, value]) =>
          !['name', 'title', 'label', 'householdName'].includes(key) &&
          (typeof value === 'string' || typeof value === 'number'),
      )
      .map(([key, value]) => `${key}: ${value}`)
      .join(' · ');
    if (typeof name === 'string') {
      return detail ? `${name} (${detail})` : name;
    }
    return detail || JSON.stringify(item);
  }
  return String(item);
}

async function createSuggestion() {
  if (!effectiveProjectId.value) {
    suggestionError.value =
      'Hãy tạo hoặc chọn một kế hoạch cưới trước khi nhập dữ liệu bằng trợ lý.';
    return;
  }
  if (!suggestionForm.text.trim()) {
    suggestionError.value = 'Hãy dán nội dung bạn muốn trợ lý phân tích.';
    return;
  }
  suggestionError.value = null;
  suggestionBusy.value = 'create';
  try {
    suggestion.value = await api.post<ImportSuggestion>(
      '/ai/import-suggestions',
      {
        kind: suggestionForm.kind,
        projectId: effectiveProjectId.value,
        text: suggestionForm.text.trim(),
      },
    );
  } catch (err) {
    suggestionError.value = errorMessage(
      err,
      'Trợ lý chưa phân tích được nội dung. Vui lòng thử lại.',
    );
  } finally {
    suggestionBusy.value = null;
  }
}

async function approveSuggestion() {
  if (!suggestion.value) return;
  suggestionBusy.value = 'approve';
  try {
    const approved = await api.post<ImportSuggestion>(
      `/ai/import-suggestions/${suggestion.value.id}/approve`,
      {},
    );
    suggestion.value = { ...suggestion.value, ...approved, status: 'approved' };
    toast.add({
      title: 'Đã duyệt và áp dụng gợi ý nhập liệu',
      color: 'success',
    });
  } catch (err) {
    suggestionError.value = errorMessage(
      err,
      'Duyệt gợi ý không thành công. Vui lòng thử lại.',
    );
  } finally {
    suggestionBusy.value = null;
  }
}

onMounted(() => {
  if (!props.projectId) loadProjects();
});
</script>

<template>
  <section
    aria-labelledby="ai-assistant-heading"
    class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-6"
  >
    <div class="flex flex-wrap items-center gap-2">
      <UIcon
        name="i-lucide-sparkles"
        class="size-6 text-(--wh-brand)"
        aria-hidden="true"
      />
      <h2 id="ai-assistant-heading" class="text-xl font-bold">
        Trợ lý kế hoạch cưới
      </h2>
      <UBadge color="neutral" variant="soft">
        Trợ lý cục bộ — dữ liệu không gửi ra AI bên ngoài
      </UBadge>
    </div>
    <p class="mt-1 text-sm text-(--wh-text-muted)">
      Hỏi về checklist, ngân sách, khách mời của chính kế hoạch của bạn,
      hoặc dán danh sách/báo giá để trợ lý gợi ý nhập liệu — chỉ áp dụng
      khi bạn duyệt.
    </p>

    <div v-if="!projectId && projects.length > 1" class="mt-4 max-w-sm">
      <label class="wh-label" for="ai-project-select">Kế hoạch cưới</label>
      <select
        id="ai-project-select"
        v-model="selectedProjectId"
        class="wh-input"
      >
        <option v-for="project in projects" :key="project.id" :value="project.id">
          {{ project.title || `${project.groomName} & ${project.brideName}` }}
        </option>
      </select>
    </div>
    <UAlert
      v-else-if="!effectiveProjectId"
      class="mt-4"
      color="warning"
      variant="soft"
      icon="i-lucide-heart-plus"
      title="Chưa có kế hoạch cưới nào"
      description="Tạo kế hoạch cưới trước, trợ lý sẽ trả lời dựa trên dữ liệu của chính bạn."
      :actions="[{ label: 'Tạo kế hoạch cưới', to: '/ke-hoach' }]"
    />

    <!-- Chat -->
    <div
      v-if="messages.length > 0"
      class="mt-5 space-y-3"
      aria-live="polite"
      aria-label="Hội thoại với trợ lý"
    >
      <div
        v-for="(message, index) in messages"
        :key="index"
        class="max-w-[85%] rounded-2xl px-4 py-3"
        :class="
          message.role === 'user'
            ? 'ml-auto bg-(--wh-brand-soft)'
            : 'bg-(--wh-surface-muted)'
        "
      >
        <p class="whitespace-pre-line">{{ message.text }}</p>
        <template v-if="message.role === 'assistant'">
          <p
            v-if="(message.basis?.length ?? 0) > 0"
            class="mt-2 text-sm text-(--wh-text-muted)"
          >
            Căn cứ: {{ message.basis?.join(' · ') }}
          </p>
          <p v-if="message.localHeuristic" class="mt-1 text-xs text-(--wh-text-muted)">
            Câu trả lời từ trợ lý cục bộ (heuristic) trên dữ liệu của bạn —
            hãy kiểm tra lại trước khi quyết định chi tiêu.
          </p>
        </template>
      </div>
    </div>
    <UAlert
      v-if="chatError"
      class="mt-4"
      color="error"
      variant="soft"
      :title="chatError"
      role="alert"
    />
    <form class="mt-4 flex flex-wrap items-end gap-3" @submit.prevent="sendMessage">
      <div class="min-w-60 flex-1">
        <label class="wh-label" for="ai-message">Hỏi trợ lý</label>
        <input
          id="ai-message"
          v-model="draft"
          class="wh-input"
          type="text"
          placeholder="Ví dụ: Ngân sách còn lại bao nhiêu? Việc nào sắp đến hạn?"
          :disabled="sending"
        />
      </div>
      <UButton
        type="submit"
        color="primary"
        icon="i-lucide-send"
        :loading="sending"
        :disabled="sending || !draft.trim()"
      >
        Gửi
      </UButton>
    </form>

    <!-- Import suggestion -->
    <div class="mt-8 border-t border-(--wh-border) pt-6">
      <h3 class="font-bold">Nhập liệu bằng trợ lý</h3>
      <p class="mt-1 text-sm text-(--wh-text-muted)">
        Dán danh sách khách, báo giá, sơ đồ bàn hoặc ngân sách dạng văn bản;
        trợ lý tách thành các mục để bạn xem và duyệt trước khi áp dụng.
      </p>
      <UAlert
        v-if="suggestionError"
        class="mt-4"
        color="error"
        variant="soft"
        :title="suggestionError"
        role="alert"
      />
      <form class="mt-4 space-y-3" @submit.prevent="createSuggestion">
        <div class="max-w-xs">
          <label class="wh-label" for="ai-suggestion-kind">Loại dữ liệu</label>
          <select
            id="ai-suggestion-kind"
            v-model="suggestionForm.kind"
            class="wh-input"
          >
            <option
              v-for="kind in suggestionKinds"
              :key="kind.value"
              :value="kind.value"
            >
              {{ kind.label }}
            </option>
          </select>
        </div>
        <div>
          <label class="wh-label" for="ai-suggestion-text">Nội dung dán vào</label>
          <textarea
            id="ai-suggestion-text"
            v-model="suggestionForm.text"
            class="wh-input"
            rows="5"
            placeholder="Mỗi dòng một mục, ví dụ:&#10;Nguyễn Văn A — 2 người&#10;Trần Thị B — 1 người, ăn chay"
          />
        </div>
        <UButton
          type="submit"
          color="primary"
          variant="soft"
          icon="i-lucide-wand-sparkles"
          :loading="suggestionBusy === 'create'"
          :disabled="suggestionBusy !== null"
        >
          Phân tích thành gợi ý
        </UButton>
      </form>

      <div
        v-if="suggestion"
        class="mt-5 rounded-2xl bg-(--wh-surface-muted) p-4"
        aria-live="polite"
      >
        <div class="flex flex-wrap items-center gap-2">
          <span class="font-semibold">
            Gợi ý {{ suggestionKinds.find((k) => k.value === suggestion?.kind)?.label ?? suggestion.kind }}
          </span>
          <UBadge
            :color="suggestion.status === 'approved' ? 'success' : 'warning'"
            variant="soft"
          >
            {{
              suggestion.status === 'approved'
                ? 'Đã duyệt & áp dụng'
                : 'Chờ bạn duyệt'
            }}
          </UBadge>
        </div>
        <ul
          v-if="(suggestion.items?.length ?? 0) > 0"
          class="mt-3 list-disc space-y-1 pl-5 text-sm"
        >
          <li v-for="(item, index) in suggestion.items" :key="index">
            {{ suggestionItemText(item) }}
          </li>
        </ul>
        <p v-else class="mt-3 text-sm text-(--wh-text-muted)">
          Trợ lý chưa tách được mục nào từ nội dung trên. Hãy thử định dạng
          mỗi dòng một mục.
        </p>
        <div v-if="suggestion.status !== 'approved'" class="mt-4 flex flex-wrap gap-2">
          <UButton
            color="primary"
            icon="i-lucide-check"
            :loading="suggestionBusy === 'approve'"
            :disabled="suggestionBusy !== null"
            @click="approveSuggestion"
          >
            Duyệt &amp; áp dụng
          </UButton>
          <UButton
            color="neutral"
            variant="ghost"
            :disabled="suggestionBusy !== null"
            @click="suggestion = null"
          >
            Bỏ gợi ý này
          </UButton>
        </div>
      </div>
    </div>
  </section>
</template>
