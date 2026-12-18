<script setup lang="ts">
import type { MessageThread, ThreadMessage } from '~/types/marketplace';

// Message inbox shared by couples (RFQ page) and vendors (dashboard):
// thread list on the left, conversation + composer on the right. The
// counterpart label flips with `perspective`.
const props = withDefaults(
  defineProps<{ perspective?: 'couple' | 'vendor' }>(),
  { perspective: 'couple' },
);

const api = useApi();
const auth = useAuthStore();

const threads = ref<MessageThread[]>([]);
const threadsLoading = ref(true);
const threadsError = ref<unknown>(null);
const selectedThreadId = ref<string | null>(null);
const messages = ref<ThreadMessage[]>([]);
const messagesLoading = ref(false);
const messagesError = ref<unknown>(null);
const draft = ref('');
const sending = ref(false);
const sendError = ref<string | null>(null);

const selectedThread = computed(
  () => threads.value.find((thread) => thread.id === selectedThreadId.value) ?? null,
);

function counterpartName(thread: MessageThread): string {
  return props.perspective === 'vendor'
    ? (thread.coupleName ?? 'Cặp đôi')
    : (thread.vendorName ?? 'Nhà cung cấp');
}

function isMine(message: ThreadMessage): boolean {
  if (message.mine !== undefined) return message.mine;
  if (message.isMine !== undefined) return message.isMine;
  return Boolean(
    message.senderUserId && auth.user && message.senderUserId === auth.user.id,
  );
}

async function loadThreads() {
  threadsLoading.value = true;
  threadsError.value = null;
  try {
    const payload = await api.get<MessageThread[] | { items: MessageThread[] }>(
      '/message-threads',
    );
    threads.value = Array.isArray(payload) ? payload : (payload.items ?? []);
    if (!selectedThreadId.value && threads.value.length > 0) {
      await selectThread(threads.value[0]!.id);
    }
  } catch (err) {
    threadsError.value = err;
  } finally {
    threadsLoading.value = false;
  }
}

async function selectThread(threadId: string) {
  selectedThreadId.value = threadId;
  messagesLoading.value = true;
  messagesError.value = null;
  try {
    const payload = await api.get<ThreadMessage[] | { items: ThreadMessage[] }>(
      `/message-threads/${threadId}/messages`,
    );
    messages.value = Array.isArray(payload) ? payload : (payload.items ?? []);
  } catch (err) {
    messagesError.value = err;
    messages.value = [];
  } finally {
    messagesLoading.value = false;
  }
}

async function onSend() {
  const body = draft.value.trim();
  if (!body || !selectedThreadId.value) return;
  sending.value = true;
  sendError.value = null;
  try {
    const created = await api.post<ThreadMessage>(
      `/message-threads/${selectedThreadId.value}/messages`,
      { body },
    );
    if (created?.id) {
      messages.value = [...messages.value, created];
    } else {
      await selectThread(selectedThreadId.value);
    }
    draft.value = '';
  } catch (err) {
    sendError.value = errorMessage(err, 'Gửi tin nhắn không thành công.');
  } finally {
    sending.value = false;
  }
}

onMounted(async () => {
  // senderUserId matching needs the current user loaded.
  if (auth.isSignedIn && !auth.user) {
    try {
      await auth.fetchMe();
    } catch {
      // Messages still render; only own-message alignment may be off.
    }
  }
  await loadThreads();
});
defineExpose({ refresh: loadThreads });
</script>

<template>
  <PlanningState
    :loading="threadsLoading"
    :error="threadsError"
    :empty="threads.length === 0"
    empty-text="Chưa có cuộc trò chuyện nào. Tin nhắn sẽ xuất hiện khi bạn gửi yêu cầu báo giá và nhà cung cấp phản hồi."
    error-fallback="Không tải được hộp thư tin nhắn."
    @retry="loadThreads"
  >
    <div class="grid items-start gap-4 md:grid-cols-3">
      <ul class="space-y-2" aria-label="Danh sách cuộc trò chuyện">
        <li v-for="thread in threads" :key="thread.id">
          <button
            type="button"
            class="w-full rounded-xl border p-3 text-left transition"
            :class="
              thread.id === selectedThreadId
                ? 'border-(--wh-brand) bg-(--wh-brand-soft)'
                : 'border-(--wh-border) bg-(--wh-surface) hover:border-(--wh-brand)'
            "
            :aria-current="thread.id === selectedThreadId ? 'true' : undefined"
            @click="selectThread(thread.id)"
          >
            <span class="flex items-center gap-2 font-medium">
              <span class="min-w-0 flex-1 truncate">{{ counterpartName(thread) }}</span>
              <UBadge v-if="thread.unreadCount" color="primary" variant="solid">
                {{ thread.unreadCount }} mới
              </UBadge>
            </span>
            <span
              v-if="thread.lastMessagePreview"
              class="mt-0.5 block truncate text-sm text-(--wh-text-muted)"
            >
              {{ thread.lastMessagePreview }}
            </span>
            <span
              v-if="thread.lastMessageAt"
              class="mt-0.5 block text-xs text-(--wh-text-muted)"
            >
              {{ formatDateTime(thread.lastMessageAt) }}
            </span>
          </button>
        </li>
      </ul>

      <section
        class="rounded-2xl border border-(--wh-border) bg-(--wh-surface) p-4 md:col-span-2"
        :aria-label="
          selectedThread
            ? `Trò chuyện với ${counterpartName(selectedThread)}`
            : 'Trò chuyện'
        "
      >
        <template v-if="selectedThread">
          <h3 class="font-semibold">{{ counterpartName(selectedThread) }}</h3>
          <PlanningState
            :loading="messagesLoading"
            :error="messagesError"
            :empty="messages.length === 0"
            empty-text="Chưa có tin nhắn nào trong cuộc trò chuyện này. Hãy gửi tin nhắn đầu tiên."
            error-fallback="Không tải được tin nhắn."
            @retry="selectThread(selectedThread.id)"
          >
            <ul class="mt-4 space-y-3" aria-label="Tin nhắn">
              <li
                v-for="message in messages"
                :key="message.id"
                class="flex"
                :class="isMine(message) ? 'justify-end' : 'justify-start'"
              >
                <div
                  class="max-w-[85%] rounded-2xl px-3.5 py-2.5 text-sm"
                  :class="
                    isMine(message)
                      ? 'bg-(--wh-brand) text-white'
                      : 'bg-(--wh-surface-muted) text-(--wh-text)'
                  "
                >
                  <p
                    v-if="!isMine(message) && message.senderName"
                    class="mb-0.5 text-xs font-semibold"
                  >
                    {{ message.senderName }}
                  </p>
                  <p class="whitespace-pre-line">{{ message.body }}</p>
                  <p
                    v-if="message.createdAt"
                    class="mt-1 text-right text-xs opacity-75"
                  >
                    {{ formatDateTime(message.createdAt) }}
                  </p>
                </div>
              </li>
            </ul>
          </PlanningState>

          <form class="mt-4 flex items-end gap-2" @submit.prevent="onSend">
            <div class="flex-1">
              <label class="sr-only" for="message-draft">Nội dung tin nhắn</label>
              <textarea
                id="message-draft"
                v-model="draft"
                rows="2"
                class="wh-input"
                placeholder="Nhập tin nhắn…"
                @keydown.enter.exact.prevent="onSend"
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
          <UAlert
            v-if="sendError"
            class="mt-3"
            color="error"
            variant="soft"
            icon="i-lucide-circle-alert"
            :title="sendError"
            role="alert"
          />
        </template>
        <p v-else class="text-(--wh-text-muted)">
          Chọn một cuộc trò chuyện để xem tin nhắn.
        </p>
      </section>
    </div>
  </PlanningState>
</template>
