import { defineStore } from 'pinia';
import type {
  AuthResponse,
  MeResponse,
  Membership,
  User,
} from '~/types/api';

/**
 * Session store (GĐ0).
 *
 * Tokens are persisted in cookies via `useCookie` so SSR and the route
 * middleware can see the session. A refresh cookie set from client code
 * cannot be `httpOnly` — any XSS could read it — so this is a stopgap:
 * the access token is short-lived, and once the backend sets an httpOnly
 * refresh cookie itself, the client-side refresh copy must be dropped
 * and refresh should rely on that cookie alone.
 */
const ACCESS_COOKIE = 'wh_access_token';
const REFRESH_COOKIE = 'wh_refresh_token';

function tokenCookie(name: string, maxAgeSeconds: number) {
  return useCookie<string | null>(name, {
    path: '/',
    sameSite: 'lax',
    // Secure cookies are dropped over plain http in some browsers;
    // production is expected to run behind https.
    secure: process.env.NODE_ENV === 'production',
    maxAge: maxAgeSeconds,
    default: () => null,
  });
}

interface AuthState {
  user: User | null;
  memberships: Membership[];
  accessToken: string | null;
  refreshToken: string | null;
}

export const useAuthStore = defineStore('auth', {
  state: (): AuthState => ({
    user: null,
    memberships: [],
    accessToken: null,
    refreshToken: null,
  }),
  getters: {
    isSignedIn: (state) => state.accessToken !== null,
  },
  actions: {
    /** Mirror cookie tokens into state (safe during SSR setup). */
    syncFromCookies() {
      this.accessToken = tokenCookie(ACCESS_COOKIE, 60 * 60).value;
      this.refreshToken = tokenCookie(REFRESH_COOKIE, 60 * 60 * 24 * 30).value;
    },
    persistTokens(tokens: AuthResponse) {
      this.user = tokens.user;
      this.accessToken = tokens.accessToken;
      this.refreshToken = tokens.refreshToken;
      tokenCookie(ACCESS_COOKIE, 60 * 60).value = tokens.accessToken;
      tokenCookie(REFRESH_COOKIE, 60 * 60 * 24 * 30).value =
        tokens.refreshToken;
    },
    clearSession() {
      this.user = null;
      this.memberships = [];
      this.accessToken = null;
      this.refreshToken = null;
      tokenCookie(ACCESS_COOKIE, 60 * 60).value = null;
      tokenCookie(REFRESH_COOKIE, 60 * 60 * 24 * 30).value = null;
    },
    async register(payload: {
      email?: string;
      phone?: string;
      password: string;
      displayName: string;
    }): Promise<User> {
      const tokens = await rawApiRequest<AuthResponse>('/auth/register', {
        method: 'POST',
        body: payload,
      });
      this.persistTokens(tokens);
      return tokens.user;
    },
    async login(identifier: string, password: string): Promise<User> {
      const tokens = await rawApiRequest<AuthResponse>('/auth/login', {
        method: 'POST',
        body: { identifier, password, deviceLabel: 'web' },
      });
      this.persistTokens(tokens);
      return tokens.user;
    },
    /** Exchange the refresh token once; returns false when signed out. */
    async refresh(): Promise<boolean> {
      if (!this.refreshToken) this.syncFromCookies();
      if (!this.refreshToken) return false;
      try {
        const tokens = await rawApiRequest<AuthResponse>('/auth/refresh', {
          method: 'POST',
          body: { refreshToken: this.refreshToken },
        });
        this.persistTokens(tokens);
        return true;
      } catch {
        this.clearSession();
        return false;
      }
    },
    async fetchMe(): Promise<MeResponse> {
      const me = await useApi().get<MeResponse>('/me');
      this.user = me.user;
      this.memberships = me.memberships ?? [];
      return me;
    },
    async logout(): Promise<void> {
      const refreshToken = this.refreshToken;
      try {
        if (refreshToken) {
          await rawApiRequest(
            '/auth/logout',
            { method: 'POST', body: { refreshToken } },
            this.accessToken,
          );
        }
      } catch {
        // The local session is dropped either way; the server session
        // expires on its own if the revoke call never landed.
      }
      this.clearSession();
    },
  },
});
