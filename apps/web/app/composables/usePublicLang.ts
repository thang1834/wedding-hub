/**
 * vi/en language for public wedding pages (GĐ5): the couple's guests may
 * not read Vietnamese, so the invitation and wedding website translate
 * their static labels. The language lives in `?lang=en` so a couple can
 * share an English link directly; dynamic content (names, FAQ, dress
 * code) stays as the couple wrote it.
 */
export type PublicLang = 'vi' | 'en';

export function usePublicLang() {
  const route = useRoute();
  const router = useRouter();

  const lang = computed<PublicLang>(() =>
    route.query.lang === 'en' ? 'en' : 'vi',
  );

  async function toggleLang() {
    const query = { ...route.query };
    if (lang.value === 'en') {
      delete query.lang;
    } else {
      query.lang = 'en';
    }
    await router.replace({ query });
  }

  return { lang, toggleLang };
}

const eventKindEn: Record<string, string> = {
  dam_ngo: 'Family introduction',
  an_hoi: 'Engagement ceremony',
  gia_tien: 'Ancestral ceremony',
  ruoc_dau: 'Bride procession',
  tiec_nha_gai: "Bride's reception",
  tiec_nha_trai: "Groom's reception",
  bao_hy: 'Wedding announcement party',
  lai_mat: 'Post-wedding visit',
  other: 'Other',
};

const sideEn: Record<string, string> = {
  groom: "Groom's side",
  bride: "Bride's side",
  both: 'Both families',
};

/** Event-kind label in the public page language (vi via planning utils). */
export function publicEventKindLabel(
  lang: PublicLang,
  kind?: string | null,
): string {
  if (lang === 'en' && kind) return eventKindEn[kind] ?? kind;
  return eventKindLabel(kind);
}

/** Family-side label in the public page language. */
export function publicSideLabel(
  lang: PublicLang,
  side?: string | null,
): string {
  if (lang === 'en' && side) return sideEn[side] ?? side;
  return sideLabel(side);
}

/** Date in the public page language, Asia/Saigon like the vi helpers. */
export function publicFormatDate(
  lang: PublicLang,
  value?: string | null,
): string {
  if (lang === 'vi') return formatDate(value);
  const date = parseDate(value);
  if (!date) return '—';
  return new Intl.DateTimeFormat('en-GB', {
    weekday: 'short',
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    timeZone: 'Asia/Saigon',
  }).format(date);
}

/** Datetime in the public page language. */
export function publicFormatDateTime(
  lang: PublicLang,
  value?: string | null,
): string {
  if (lang === 'vi') return formatDateTime(value);
  const date = parseDate(value);
  if (!date) return '—';
  return new Intl.DateTimeFormat('en-GB', {
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    timeZone: 'Asia/Saigon',
  }).format(date);
}
