// Offline-Cache fuer den serverlosen Builder: network-first, Cache als Fallback.
// Version bei Aenderungen an app.mjs/build_worker.mjs/zip.mjs/opfs.mjs/
// telemetry.mjs/versions.mjs erhoehen.
// compiler.wasm und wasmrust.js werden beim ersten Abruf mitgespeichert.
const VERSION = 'v5';
const CACHE = 'wasmrust-builder-' + VERSION;
const PRECACHE = ['./', './index.html', './app.mjs', './build_worker.mjs', './zip.mjs', './opfs.mjs', './telemetry.mjs', './versions.mjs'];

self.addEventListener('install', (event) => {
    event.waitUntil(
        caches
            .open(CACHE)
            .then((cache) => cache.addAll(PRECACHE))
            .then(() => self.skipWaiting())
    );
});

self.addEventListener('activate', (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
            .then(() => self.clients.claim())
    );
});

self.addEventListener('fetch', (event) => {
    const req = event.request;
    if (req.method !== 'GET') return;
    const url = new URL(req.url);
    if (url.origin !== self.location.origin) return;
    event.respondWith(
        (async () => {
            const cache = await caches.open(CACHE);
            try {
                const res = await fetch(req);
                if (res && res.ok) cache.put(req, res.clone());
                return res;
            } catch (e) {
                const hit = await cache.match(req, { ignoreSearch: true });
                if (hit) return hit;
                throw e;
            }
        })()
    );
});
