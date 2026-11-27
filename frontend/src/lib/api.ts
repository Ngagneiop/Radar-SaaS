import type {
  AuthResponse,
  DashboardSummary,
  NicheStatus,
  NicheView,
  PublicUser,
  TimeHorizon,
} from "./types";

const API_BASE =
  process.env.NEXT_PUBLIC_API_URL?.replace(/\/$/, "") ?? "http://127.0.0.1:8080";

export class ApiError extends Error {
  public readonly status: number;
  public readonly code: string;
  public readonly retryAfterSecs?: number;

  constructor(
    status: number,
    code: string,
    message: string,
    retryAfterSecs?: number
  ) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.retryAfterSecs = retryAfterSecs;
  }
}

function formatFriendlyError(
  status: number,
  fallbackMessage: string,
  retryAfter?: number
): string {
  switch (status) {
    case 401:
      return "Session expirée ou identifiants invalides. Veuillez vous reconnecter.";
    case 403:
      return "Accès refusé : cette ressource n'appartient pas à votre organisation.";
    case 422:
      return `Données invalides : ${fallbackMessage}`;
    case 429:
      return retryAfter
        ? `Trop de requêtes. Veuillez patienter ${retryAfter}s avant de réessayer.`
        : "Trop de requêtes. Veuillez ralentir et réessayer dans quelques instants.";
    default:
      return fallbackMessage || "Une erreur serveur est survenue.";
  }
}

async function parseErrorResponse(res: Response): Promise<ApiError> {
  const retryHeader = res.headers.get("retry-after");
  const retryAfter = retryHeader ? Number.parseInt(retryHeader, 10) : undefined;
  let code = "HTTP_ERROR";
  let rawMessage = res.statusText;

  try {
    const data = (await res.json()) as {
      error?: { code?: string; message?: string };
    };
    if (data.error?.code) code = data.error.code;
    if (data.error?.message) rawMessage = data.error.message;
  } catch {
    // Response was not JSON; keep fallback statusText.
  }

  return new ApiError(
    res.status,
    code,
    formatFriendlyError(res.status, rawMessage, retryAfter),
    Number.isFinite(retryAfter) ? retryAfter : undefined
  );
}

async function apiFetch<T>(
  path: string,
  token: string | null,
  init: RequestInit = {}
): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
  }

  const res = await fetch(`${API_BASE}${path}`, {
    ...init,
    headers,
    credentials: "include",
  });

  if (!res.ok) {
    throw await parseErrorResponse(res);
  }

  if (res.status === 204) {
    return undefined as T;
  }

  return (await res.json()) as T;
}

export const apiClient = {
  login(email: string, password: string): Promise<AuthResponse> {
    return apiFetch<AuthResponse>("/api/v1/auth/login", null, {
      method: "POST",
      body: JSON.stringify({ email, password }),
    });
  },

  register(payload: {
    email: string;
    password: string;
    full_name: string;
    organization_name: string;
  }): Promise<AuthResponse> {
    return apiFetch<AuthResponse>("/api/v1/auth/register", null, {
      method: "POST",
      body: JSON.stringify(payload),
    });
  },

  logout(token: string | null): Promise<void> {
    return apiFetch<void>("/api/v1/auth/logout", token, { method: "POST" });
  },

  me(token: string | null): Promise<PublicUser> {
    return apiFetch<PublicUser>("/api/v1/auth/me", token);
  },

  getSummary(
    token: string | null,
    horizon: TimeHorizon
  ): Promise<DashboardSummary> {
    return apiFetch<DashboardSummary>(
      `/api/v1/dashboard/summary?horizon=${encodeURIComponent(horizon)}`,
      token
    );
  },

  listNiches(
    token: string | null,
    params: {
      horizon: TimeHorizon;
      status?: NicheStatus | "all";
      search?: string;
    }
  ): Promise<NicheView[]> {
    const qs = new URLSearchParams({ horizon: params.horizon });
    if (params.status && params.status !== "all") {
      qs.set("status", params.status);
    }
    if (params.search && params.search.trim().length > 0) {
      qs.set("search", params.search.trim());
    }
    return apiFetch<NicheView[]>(`/api/v1/niches?${qs.toString()}`, token);
  },

  async downloadNichePdf(
    token: string | null,
    nicheId: string,
    slug: string,
    horizon: TimeHorizon
  ): Promise<void> {
    const headers = new Headers();
    if (token) {
      headers.set("Authorization", `Bearer ${token}`);
    }

    const res = await fetch(
      `${API_BASE}/api/v1/niches/${encodeURIComponent(
        nicheId
      )}/report.pdf?horizon=${encodeURIComponent(horizon)}`,
      {
        method: "GET",
        headers,
        credentials: "include",
      }
    );

    if (!res.ok) {
      throw await parseErrorResponse(res);
    }

    const blob = await res.blob();
    const url = window.URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = `nicheradar-${slug}-${horizon}.pdf`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    window.URL.revokeObjectURL(url);
  },
};
