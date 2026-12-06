// Thin wrapper over the Tauri IPC. The WebView never talks to the network.

const T = window.__TAURI__;
export const inTauri = Boolean(T && T.core && T.core.invoke);

export async function call(cmd, args = {}) {
  if (!inTauri) {
    throw { kind: 'no_tauri', message: 'Ten interfejs działa wewnątrz aplikacji Torchy (Tauri). Uruchom ją poleceniem z README.' };
  }
  return T.core.invoke(cmd, args);
}

export function on(event, handler) {
  if (!inTauri) return Promise.resolve(() => {});
  return T.event.listen(event, (e) => handler(e.payload));
}

export function errText(e) {
  if (e && typeof e === 'object' && typeof e.message === 'string') return e.message;
  return String(e);
}

export function errKind(e) {
  return e && typeof e === 'object' ? e.kind : undefined;
}

export const EV = {
  progress: 'torchy://progress',
  log: 'torchy://log',
  game: 'torchy://game',
  account: 'torchy://account',
};
