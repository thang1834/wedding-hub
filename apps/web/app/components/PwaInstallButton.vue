<script setup lang="ts">
// PWA install prompt (feature 101): captures `beforeinstallprompt` and
// offers a real install button; hides itself when the browser does not
// support installation or the app is already installed.
interface BeforeInstallPromptEvent extends Event {
  prompt: () => Promise<void>;
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

const deferredPrompt = ref<BeforeInstallPromptEvent | null>(null);
const installed = ref(false);

function onBeforeInstallPrompt(event: Event) {
  event.preventDefault();
  deferredPrompt.value = event as BeforeInstallPromptEvent;
}

function onAppInstalled() {
  installed.value = true;
  deferredPrompt.value = null;
}

onMounted(() => {
  installed.value =
    window.matchMedia('(display-mode: standalone)').matches ||
    (window.navigator as { standalone?: boolean }).standalone === true;
  window.addEventListener('beforeinstallprompt', onBeforeInstallPrompt);
  window.addEventListener('appinstalled', onAppInstalled);
});

onBeforeUnmount(() => {
  window.removeEventListener('beforeinstallprompt', onBeforeInstallPrompt);
  window.removeEventListener('appinstalled', onAppInstalled);
});

async function install() {
  if (!deferredPrompt.value) return;
  await deferredPrompt.value.prompt();
  const choice = await deferredPrompt.value.userChoice;
  if (choice.outcome === 'accepted') installed.value = true;
  deferredPrompt.value = null;
}
</script>

<template>
  <UButton
    v-if="deferredPrompt && !installed"
    color="neutral"
    variant="outline"
    icon="i-lucide-download"
    @click="install"
  >
    Cài Wedding Hub lên màn hình chính
  </UButton>
</template>
