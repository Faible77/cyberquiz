// Service Worker: speichert die App beim ersten Besuch auf dem Gerät,
// damit sie danach auch ohne Internet startet.
//
// Das ist die einzige JavaScript-Datei mit eigener Logik. Ein Service Worker
// muss JavaScript sein, Rust/WebAssembly kann diese Rolle nicht übernehmen.

// Beim Veröffentlichen ersetzt GitHub "__VERSION__" durch die Commit-Nummer.
// Neuer Name = neuer Speicher: So kommt jede neue Version aufs Handy.
const CACHE = "cyberquiz-__VERSION__";

// Alles, was die App braucht. Die Namen sind fest (filehash = false in Trunk.toml).
const DATEIEN = [
  "./",
  "./index.html",
  "./quiz-web.js",
  "./quiz-web_bg.wasm",
  "./manifest.webmanifest",
  "./icon-192.png",
  "./icon-512.png",
];

// Installieren: alle Dateien in den Speicher legen.
// `cache: "reload"` holt jede Datei frisch vom Server, am HTTP-Zwischenspeicher des
// Browsers vorbei. Sonst könnte eine neue Version mit alten Dateien gefüllt werden.
// Alte und neue Dateien gemischt würden an den Prüfsummen (integrity) in
// index.html scheitern, und die App startete nicht mehr.
self.addEventListener("install", (ereignis) => {
  ereignis.waitUntil(
    caches.open(CACHE)
      .then((speicher) => speicher.addAll(DATEIEN.map((url) => new Request(url, { cache: "reload" }))))
      .then(() => self.skipWaiting())
  );
});

// Aktivieren: Speicher älterer Versionen löschen.
self.addEventListener("activate", (ereignis) => {
  ereignis.waitUntil(
    caches.keys()
      .then((namen) => Promise.all(
        namen.filter((name) => name.startsWith("cyberquiz-") && name !== CACHE)
             .map((name) => caches.delete(name))
      ))
      .then(() => self.clients.claim())
  );
});

// Abrufe: zuerst im Speicher nachsehen, sonst aus dem Netz holen.
// Nur eigene Dateien. Fremde Adressen gibt es in dieser App ohnehin nicht.
self.addEventListener("fetch", (ereignis) => {
  const anfrage = ereignis.request;
  if (anfrage.method !== "GET" || new URL(anfrage.url).origin !== self.location.origin) {
    return;
  }
  ereignis.respondWith(
    caches.match(anfrage, { ignoreSearch: true }).then((gespeichert) => gespeichert || fetch(anfrage))
  );
});
