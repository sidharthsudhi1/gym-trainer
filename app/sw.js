// Offline support. Opens instantly from cache, then refreshes in the background.
// A new build is cached in full before it replaces the old one, so the app
// never ends up half-updated when the gym has no signal.
const CACHE = 'gym-trainer-v1';
const SCOPE = self.registration.scope;

async function refresh() {
  const res = await fetch(SCOPE, { cache: 'no-store' });
  if (!res.ok) return;
  const html = await res.clone().text();
  const urls = [...html.matchAll(/(?:href|src)="([^"#]+)"/g)]
    .map((m) => new URL(m[1], SCOPE).href)
    .filter((u) => u.startsWith(SCOPE));
  const cache = await caches.open(CACHE);
  // Build files have hashed names, so anything already cached is current.
  for (const url of urls) {
    if (!(await cache.match(url))) await cache.add(url);
  }
  await cache.put(SCOPE, res);
  const keep = new Set([SCOPE, ...urls]);
  for (const req of await cache.keys()) {
    if (!keep.has(req.url)) await cache.delete(req);
  }
}

self.addEventListener('install', (event) => {
  self.skipWaiting();
  event.waitUntil(refresh());
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter((n) => n !== CACHE).map((n) => caches.delete(n))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET' || !req.url.startsWith(SCOPE)) return;
  if (req.mode === 'navigate') {
    event.waitUntil(refresh().catch(() => {}));
    event.respondWith(caches.match(SCOPE).then((hit) => hit || fetch(req)));
    return;
  }
  event.respondWith(caches.match(req).then((hit) => hit || fetch(req)));
});
