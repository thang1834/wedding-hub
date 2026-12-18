import { z } from 'zod';

/**
 * Shared account validation, mirroring docs/02-design-frontend/
 * validation-rules.md §2.1. The backend re-validates everything; these
 * schemas only give fast, Vietnamese feedback in the form.
 */

/** Normalise a Vietnamese phone number to the stored `0xxxxxxxxx` form. */
export function normalizePhone(raw: string): string {
  const compact = raw.replace(/[\s.()-]/g, '');
  if (compact.startsWith('+84')) return `0${compact.slice(3)}`;
  if (compact.startsWith('84') && compact.length === 11) {
    return `0${compact.slice(2)}`;
  }
  return compact;
}

const phonePattern = /^0[35789]\d{8}$/;

export const emailSchema = z
  .string()
  .trim()
  .max(254, 'Email tối đa 254 ký tự.')
  .email('Email chưa đúng định dạng.');

export const phoneSchema = z
  .string()
  .trim()
  .transform(normalizePhone)
  .refine(
    (value) => phonePattern.test(value),
    'Số điện thoại di động Việt Nam chưa đúng (10 số, bắt đầu 03/05/07/08/09).',
  );

/** Login identifier: either an email address or a VN mobile number. */
export const identifierSchema = z
  .string()
  .trim()
  .min(1, 'Vui lòng nhập email hoặc số điện thoại.')
  .refine(
    (value) =>
      emailSchema.safeParse(value).success ||
      phonePattern.test(normalizePhone(value)),
    'Hãy nhập email hợp lệ hoặc số điện thoại di động Việt Nam.',
  );

export const passwordSchema = z
  .string()
  .min(8, 'Mật khẩu tối thiểu 8 ký tự.')
  .regex(/[A-Za-zÀ-ỹ]/, 'Mật khẩu cần có ít nhất một chữ cái.')
  .regex(/\d/, 'Mật khẩu cần có ít nhất một chữ số.');

export const displayNameSchema = z
  .string()
  .trim()
  .min(2, 'Họ tên tối thiểu 2 ký tự.')
  .max(100, 'Họ tên tối đa 100 ký tự.');

export const loginSchema = z.object({
  identifier: identifierSchema,
  password: z.string().min(1, 'Vui lòng nhập mật khẩu.'),
});

export const registerSchema = z
  .object({
    displayName: displayNameSchema,
    // One contact channel is required; the other may stay empty.
    email: z.union([z.literal(''), emailSchema]),
    phone: z.union([z.literal(''), phoneSchema]),
    password: passwordSchema,
    confirmPassword: z.string(),
  })
  .refine((value) => value.email !== '' || value.phone !== '', {
    message: 'Cần nhập email hoặc số điện thoại để tạo tài khoản.',
    path: ['email'],
  })
  .refine((value) => value.password === value.confirmPassword, {
    message: 'Mật khẩu nhập lại chưa khớp.',
    path: ['confirmPassword'],
  });

/** Map zod issues to a `{ field: message }` record for form display. */
export function fieldErrorsFromZod(
  error: z.ZodError,
): Record<string, string> {
  const errors: Record<string, string> = {};
  for (const issue of error.issues) {
    const field = String(issue.path[0] ?? 'form');
    if (!errors[field]) errors[field] = issue.message;
  }
  return errors;
}
