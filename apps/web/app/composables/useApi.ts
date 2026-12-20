import type { ApiEnvelope, ApiFieldError } from '~/types/api';
import { demoApiRoute } from '~/utils/demoApi';

/** Error thrown for every failed API call, carrying the envelope fields. */
export class ApiError extends Error {
  readonly code: string;
  readonly status: number;
  readonly details: unknown;
  readonly requestId?: string;

  constructor(opts: {
    code: string;
    message: string;
    status: number;
    details?: unknown;
    requestId?: string;
  }) {
    super(opts.message);
    this.name = 'ApiError';
    this.code = opts.code;
    this.status = opts.status;
    this.details = opts.details;
    this.requestId = opts.requestId;
  }

  /** Field-level validation errors, when the backend sent them. */
  get fieldErrors(): ApiFieldError[] {
    const details = this.details as { fields?: unknown } | unknown[] | null;
    const list = Array.isArray(details)
      ? details
      : Array.isArray(details?.fields)
        ? details.fields
        : [];
    return list.filter(
      (item): item is ApiFieldError =>
        typeof item === 'object' &&
        item !== null &&
        'field' in item &&
        'message' in item,
    );
  }
}

export interface ApiRequestOptions {
  method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  body?: unknown;
  query?: Record<string, string | number | boolean | undefined>;
  /** Attach the access token when present. Default: true. */
  auth?: boolean;
}

function apiBaseUrl(): string {
  return (useRuntimeConfig().public.apiBaseUrl as string).replace(/\/$/, '');
}

/**
 * One raw envelope request with no auth header and no refresh retry.
 * The auth store uses this for login/register/refresh/logout so a 401
 * there can never recurse into the refresh path.
 */
export async function rawApiRequest<T>(
  path: string,
  options: ApiRequestOptions = {},
  accessToken?: string | null,
): Promise<T> {
  // Demo mode (static GitHub Pages preview) has no backend: answer
  // every call from the labelled mock data instead of the network.
  if (isDemoMode()) {
    return demoApiRoute(
      options.method ?? 'GET',
      path,
      options.body,
      options.query as Record<string, unknown> | undefined,
    ) as T;
  }
  let envelope: ApiEnvelope<T>;
  try {
    envelope = await $fetch<ApiEnvelope<T>>(`${apiBaseUrl()}${path}`, {
      method: options.method ?? 'GET',
      body: options.body as Record<string, unknown> | undefined,
      query: options.query,
      headers: accessToken
        ? { Authorization: `Bearer ${accessToken}` }
        : undefined,
    });
  } catch (error) {
    throw toApiError(error);
  }
  if (envelope.error) {
    throw new ApiError({
      code: envelope.error.code,
      message: envelope.error.message,
      status: 0,
      details: envelope.error.details,
      requestId: envelope.meta?.requestId,
    });
  }
  return envelope.data as T;
}

function toApiError(error: unknown): ApiError {
  const fetchError = error as {
    status?: number;
    statusCode?: number;
    data?: ApiEnvelope<unknown>;
  };
  const status = fetchError.status ?? fetchError.statusCode ?? 0;
  const body = fetchError.data?.error;
  if (body) {
    return new ApiError({
      code: body.code,
      message: body.message,
      status,
      details: body.details,
      requestId: fetchError.data?.meta?.requestId,
    });
  }
  if (status === 0) {
    return new ApiError({
      code: 'NETWORK_ERROR',
      message:
        'Không kết nối được tới máy chủ. Vui lòng kiểm tra mạng và thử lại.',
      status,
    });
  }
  return new ApiError({
    code: 'HTTP_ERROR',
    message: 'Máy chủ trả về lỗi không mong muốn. Vui lòng thử lại.',
    status,
  });
}

export interface ApiClient {
  get<T>(path: string, options?: ApiRequestOptions): Promise<T>;
  post<T>(path: string, body?: unknown, options?: ApiRequestOptions): Promise<T>;
  request<T>(path: string, options?: ApiRequestOptions): Promise<T>;
}

/**
 * Typed API client: unwraps the `{ data, meta, error }` envelope, attaches
 * the access token from the auth store, and on a single 401
 * UNAUTHENTICATED refreshes the session once and retries the request.
 */
export function useApi(): ApiClient {
  const auth = useAuthStore();

  async function request<T>(
    path: string,
    options: ApiRequestOptions = {},
    retried = false,
  ): Promise<T> {
    const token = options.auth === false ? null : auth.accessToken;
    try {
      return await rawApiRequest<T>(path, options, token);
    } catch (error) {
      const isUnauthenticated =
        error instanceof ApiError &&
        error.status === 401 &&
        error.code === 'UNAUTHENTICATED';
      if (isUnauthenticated && !retried && token) {
        const refreshed = await auth.refresh();
        if (refreshed) {
          return request<T>(path, options, true);
        }
      }
      throw error;
    }
  }

  return {
    request,
    get: (path, options) => request(path, { ...options, method: 'GET' }),
    post: (path, body, options) =>
      request(path, { ...options, method: 'POST', body }),
  };
}
