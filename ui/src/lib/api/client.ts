/**
 * Client de l'API locale de MJQbe (`/api/v1`). La fenêtre TV parle à 127.0.0.1 ;
 * l'accès depuis le LAN (HTTPS, sessions) arrive avec #14.
 */
export const API_BASE = 'http://127.0.0.1:8080/api/v1';

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
  }
}

export async function api<T>(path: string, init?: { method?: 'GET' | 'POST'; body?: unknown }): Promise<T> {
  const response = await fetch(`${API_BASE}${path}`, {
    method: init?.method ?? 'GET',
    headers: init?.body === undefined ? undefined : { 'content-type': 'application/json' },
    body: init?.body === undefined ? undefined : JSON.stringify(init.body),
  });
  if (!response.ok) throw new ApiError(response.status, await response.text());
  const text = await response.text();
  return (text ? JSON.parse(text) : undefined) as T;
}
