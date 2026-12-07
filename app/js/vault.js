// Encrypts the cloud backup on this phone before it leaves, with a key made
// from the access code (PBKDF2, 600,000 rounds of SHA-256) and AES-GCM.
// The server only ever holds { v, z, salt, iv, data }; without the code
// nobody can read it. Rust calls these through `sync.rs`.
(() => {
  const ROUNDS = 600_000;
  const enc = new TextEncoder();
  const dec = new TextDecoder();

  const toB64 = (buf) => {
    const bytes = new Uint8Array(buf);
    let s = '';
    for (let i = 0; i < bytes.length; i += 0x8000) s += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return btoa(s);
  };
  const fromB64 = (b64) => Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));

  // Deriving a key takes a moment on a phone, so each code and salt is done once.
  const keys = new Map();
  function key(code, salt) {
    const id = `${code}\u0000${toB64(salt)}`;
    if (!keys.has(id)) {
      keys.set(
        id,
        crypto.subtle
          .importKey('raw', enc.encode(code), 'PBKDF2', false, ['deriveKey'])
          .then((base) =>
            crypto.subtle.deriveKey(
              { name: 'PBKDF2', salt, iterations: ROUNDS, hash: 'SHA-256' },
              base,
              { name: 'AES-GCM', length: 256 },
              false,
              ['encrypt', 'decrypt'],
            ),
          ),
      );
    }
    return keys.get(id);
  }

  const canZip = typeof CompressionStream === 'function' && typeof DecompressionStream === 'function';
  const pipe = (bytes, stream) => new Response(new Blob([bytes]).stream().pipeThrough(stream)).arrayBuffer();

  window.gtVault = {
    /** Encrypts `text`. Reuses `salt` (base64) from the last backup when given. */
    async seal(code, text, salt) {
      const s = salt ? fromB64(salt) : crypto.getRandomValues(new Uint8Array(16));
      const iv = crypto.getRandomValues(new Uint8Array(12));
      let bytes = enc.encode(text);
      if (canZip) bytes = await pipe(bytes, new CompressionStream('gzip'));
      const data = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, await key(code, s), bytes);
      return JSON.stringify({ v: 1, z: canZip ? 1 : 0, salt: toB64(s), iv: toB64(iv), data: toB64(data) });
    },

    /** Decrypts a backup. Throws "wrong code" when the code doesn't open it. */
    async open(code, sealed) {
      const box = JSON.parse(sealed);
      if (box.v !== 1) throw new Error('unknown backup format');
      let bytes;
      try {
        bytes = await crypto.subtle.decrypt(
          { name: 'AES-GCM', iv: fromB64(box.iv) },
          await key(code, fromB64(box.salt)),
          fromB64(box.data),
        );
      } catch {
        throw new Error('wrong code');
      }
      if (box.z) {
        if (!canZip) throw new Error('this browser cannot unpack the backup');
        bytes = await pipe(bytes, new DecompressionStream('gzip'));
      }
      return dec.decode(bytes);
    },

    /** The salt of a stored backup, so the next one can reuse its key. */
    saltOf(sealed) {
      return JSON.parse(sealed).salt;
    },
  };
})();
