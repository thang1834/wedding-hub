<script setup lang="ts">
import type { ProjectMember, ProjectPermissions } from '~/types/planning';

// Members & permissions (feature 16): invite partner/family with
// per-section access. Budget and gift book default to "none" so
// sensitive money data is never shared by accident.
definePageMeta({ middleware: 'auth' });
useSeoMeta({ title: 'Thành viên kế hoạch cưới', robots: 'noindex' });

const route = useRoute();
const projectId = String(route.params.id);
const api = useApi();
const toast = useToast();
const { basePath } = useWeddingProject(projectId);

const { data: members, loading, error, refresh } = useSectionData(() =>
  api.get<ProjectMember[]>(`${basePath}/members`),
);

type PermissionMap = Record<string, string>;

function defaultPermissions(role: string): PermissionMap {
  const level = role === 'partner' ? 'edit' : 'view';
  return {
    guests: level,
    checklist: level,
    schedule: level,
    documents: level,
    budget: 'none',
    giftBook: 'none',
  };
}

const inviteForm = reactive({
  identifier: '',
  role: 'family',
  permissions: defaultPermissions('family'),
});
const inviteError = ref<string | null>(null);
const inviting = ref(false);

watch(
  () => inviteForm.role,
  (role) => {
    inviteForm.permissions = defaultPermissions(role);
  },
);

async function onInvite() {
  inviteError.value = null;
  if (!inviteForm.identifier.trim()) {
    inviteError.value = 'Nhập email hoặc số điện thoại của người được mời.';
    return;
  }
  inviting.value = true;
  try {
    await api.post(`${basePath}/members/invite`, {
      identifier: inviteForm.identifier.trim(),
      role: inviteForm.role,
      permissions: inviteForm.permissions,
    });
    toast.add({ title: 'Đã gửi lời mời tham gia kế hoạch', color: 'success' });
    inviteForm.identifier = '';
    await refresh();
  } catch (err) {
    inviteError.value = errorMessage(err, 'Mời thành viên không thành công.');
  } finally {
    inviting.value = false;
  }
}

// --- Edit member ----------------------------------------------------------
const editingId = ref<string | null>(null);
const editForm = reactive({
  role: 'family',
  status: 'active',
  permissions: defaultPermissions('family'),
});
const saving = ref(false);

const memberStatusOptions = [
  { label: 'Đang hoạt động', value: 'active' },
  { label: 'Đã mời, chờ chấp nhận', value: 'invited' },
  { label: 'Tạm khoá', value: 'suspended' },
];
const memberStatusLabel = (status?: string | null) =>
  memberStatusOptions.find((o) => o.value === status)?.label ?? status ?? '—';

function startEdit(member: ProjectMember) {
  editingId.value = member.id;
  editForm.role = member.role;
  editForm.status = member.status ?? 'active';
  editForm.permissions = {
    ...defaultPermissions(member.role),
    ...((member.permissions ?? {}) as PermissionMap),
  };
}

async function saveMember(member: ProjectMember) {
  saving.value = true;
  try {
    await api.request(`${basePath}/members/${member.id}`, {
      method: 'PATCH',
      body: {
        role: editForm.role,
        status: editForm.status,
        permissions: editForm.permissions as ProjectPermissions,
      },
    });
    editingId.value = null;
    toast.add({ title: 'Đã cập nhật quyền thành viên', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Cập nhật không thành công.'), color: 'error' });
  } finally {
    saving.value = false;
  }
}

async function removeMember(member: ProjectMember) {
  const label = member.displayName ?? member.email ?? 'thành viên này';
  if (!window.confirm(`Xoá ${label} khỏi kế hoạch cưới? Họ sẽ mất quyền truy cập ngay.`)) return;
  try {
    await api.request(`${basePath}/members/${member.id}`, { method: 'DELETE' });
    toast.add({ title: 'Đã xoá thành viên', color: 'success' });
    await refresh();
  } catch (err) {
    toast.add({ title: errorMessage(err, 'Xoá thành viên không thành công.'), color: 'error' });
  }
}
</script>

<template>
  <PlanningProjectShell :project-id="projectId">
    <PlanningState :loading="loading" :error="error" error-fallback="Không tải được danh sách thành viên." @retry="refresh">
      <div class="grid items-start gap-6 lg:grid-cols-5">
        <section class="wh-card lg:col-span-2" aria-labelledby="invite-heading">
          <h2 id="invite-heading" class="text-lg font-bold">Mời người thân cùng chuẩn bị</h2>
          <p class="mt-1 text-sm text-(--wh-text-muted)">
            Mời bạn đời hoặc gia đình bằng email/số điện thoại đã đăng ký.
            Ngân sách và sổ tiền mừng mặc định không chia sẻ — bạn có thể mở
            quyền riêng nếu muốn.
          </p>
          <UAlert v-if="inviteError" color="error" variant="soft" :title="inviteError" class="mt-3" role="alert" />
          <form class="mt-4 space-y-4" novalidate @submit.prevent="onInvite">
            <div>
              <label class="wh-label" for="invite-identifier">Email hoặc số điện thoại *</label>
              <input id="invite-identifier" v-model="inviteForm.identifier" class="wh-input" type="text" placeholder="Ví dụ: me@example.com hoặc 0901234567" />
            </div>
            <div>
              <label class="wh-label" for="invite-role">Vai trò</label>
              <select id="invite-role" v-model="inviteForm.role" class="wh-input">
                <option value="partner">Bạn đời (cô dâu / chú rể)</option>
                <option value="family">Gia đình</option>
              </select>
            </div>
            <fieldset>
              <legend class="wh-label">Quyền theo từng mục</legend>
              <div class="space-y-2">
                <label v-for="section in permissionSections" :key="section.key" class="flex items-center justify-between gap-3 text-sm">
                  <span>{{ section.label }}</span>
                  <select v-model="inviteForm.permissions[section.key]" class="wh-input w-36">
                    <option v-for="o in permissionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                  </select>
                </label>
              </div>
            </fieldset>
            <UButton type="submit" color="primary" :loading="inviting" :disabled="inviting">
              Gửi lời mời
            </UButton>
          </form>
        </section>

        <section class="lg:col-span-3" aria-labelledby="members-heading">
          <h2 id="members-heading" class="text-lg font-bold">Thành viên kế hoạch</h2>
          <p
            v-if="(members?.length ?? 0) === 0"
            class="mt-4 rounded-2xl border border-dashed border-(--wh-border) bg-(--wh-surface-muted) p-6 text-center text-(--wh-text-muted)"
          >
            Chưa có thành viên nào ngoài bạn. Mời bạn đời hoặc gia đình để cùng chuẩn bị.
          </p>
          <ul v-else class="mt-4 space-y-3">
            <li v-for="member in members ?? []" :key="member.id" class="wh-card">
              <div class="flex flex-wrap items-start justify-between gap-2">
                <div>
                  <p class="font-semibold">
                    {{ member.displayName ?? member.email ?? 'Thành viên' }}
                    <UBadge color="primary" variant="soft" class="ml-1">{{ roleLabel(member.role) }}</UBadge>
                    <UBadge color="neutral" variant="soft" class="ml-1">{{ memberStatusLabel(member.status) }}</UBadge>
                  </p>
                  <p v-if="member.email" class="text-sm text-(--wh-text-muted)">{{ member.email }}</p>
                  <p v-if="member.role !== 'owner'" class="mt-2 flex flex-wrap gap-1.5">
                    <UBadge
                      v-for="section in permissionSections"
                      :key="section.key"
                      :color="member.permissions?.[section.key] === 'edit' ? 'success' : member.permissions?.[section.key] === 'view' ? 'neutral' : 'error'"
                      variant="soft"
                    >
                      {{ section.label }}: {{ permissionLabel(member.permissions?.[section.key] ?? 'none') }}
                    </UBadge>
                  </p>
                  <p v-else class="mt-2 text-sm text-(--wh-text-muted)">Chủ kế hoạch có toàn quyền.</p>
                </div>
                <div v-if="member.role !== 'owner'" class="flex gap-1.5">
                  <UButton color="neutral" variant="soft" size="sm" @click="startEdit(member)">Sửa quyền</UButton>
                  <UButton color="error" variant="soft" size="sm" @click="removeMember(member)">Xoá</UButton>
                </div>
              </div>

              <form
                v-if="editingId === member.id"
                class="mt-4 space-y-4 border-t border-(--wh-border) pt-4"
                @submit.prevent="saveMember(member)"
              >
                <div class="grid gap-4 sm:grid-cols-2">
                  <div>
                    <label class="wh-label" :for="`role-${member.id}`">Vai trò</label>
                    <select :id="`role-${member.id}`" v-model="editForm.role" class="wh-input">
                      <option value="partner">Bạn đời</option>
                      <option value="family">Gia đình</option>
                    </select>
                  </div>
                  <div>
                    <label class="wh-label" :for="`status-${member.id}`">Trạng thái</label>
                    <select :id="`status-${member.id}`" v-model="editForm.status" class="wh-input">
                      <option v-for="o in memberStatusOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                    </select>
                  </div>
                </div>
                <fieldset>
                  <legend class="wh-label">Quyền theo từng mục</legend>
                  <div class="grid gap-2 sm:grid-cols-2">
                    <label v-for="section in permissionSections" :key="section.key" class="flex items-center justify-between gap-3 text-sm">
                      <span>{{ section.label }}</span>
                      <select v-model="editForm.permissions[section.key]" class="wh-input w-36">
                        <option v-for="o in permissionOptions" :key="o.value" :value="o.value">{{ o.label }}</option>
                      </select>
                    </label>
                  </div>
                </fieldset>
                <div class="flex gap-2">
                  <UButton type="submit" color="primary" :loading="saving" :disabled="saving">Lưu quyền</UButton>
                  <UButton color="neutral" variant="ghost" @click="editingId = null">Huỷ</UButton>
                </div>
              </form>
            </li>
          </ul>
        </section>
      </div>
    </PlanningState>
  </PlanningProjectShell>
</template>
