// Zero-dependency Node SDK for the wasmRUSTwasm build server and CLI daemon.
// Works with Node >= 18 (global fetch). No network access except the base URL.
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';

export class SdkError extends Error {
    constructor(message, status = 0, body = '') {
        super(message);
        this.name = 'SdkError';
        this.status = status;
        this.body = body;
    }
}

function authHeaders(token) {
    return token ? { authorization: 'Bearer ' + token } : {};
}

export class BuildServerClient {
    constructor(baseUrl = 'http://127.0.0.1:8787', opts = {}) {
        this.baseUrl = String(baseUrl).replace(/\/+$/, '');
        this.token = String(opts.token ?? '');
        this.fetchImpl = opts.fetchImpl ?? globalThis.fetch;
        if (typeof this.fetchImpl !== 'function') {
            throw new SdkError('fetch ist nicht verfuegbar (Node >= 18)');
        }
    }

    async _getJson(path) {
        const r = await this.fetchImpl(this.baseUrl + path, {
            headers: { ...authHeaders(this.token) },
        });
        if (!r.ok) throw new SdkError('GET ' + path + ' fehlgeschlagen', r.status, await r.text());
        return r.json();
    }

    health() {
        return this._getJson('/health');
    }

    capabilities() {
        return this._getJson('/capabilities');
    }

    async probe(manifest) {
        const r = await this.fetchImpl(this.baseUrl + '/probe', {
            method: 'POST',
            headers: { 'content-type': 'text/plain', ...authHeaders(this.token) },
            body: String(manifest),
        });
        if (!r.ok) throw new SdkError('probe fehlgeschlagen', r.status, await r.text());
        return r.json();
    }

    async _build(path, body, contentType, query) {
        const url = this.baseUrl + path + (query ? '?' + query : '');
        const r = await this.fetchImpl(url, {
            method: 'POST',
            headers: { 'content-type': contentType, ...authHeaders(this.token) },
            body,
        });
        if (!r.ok) throw new SdkError('POST ' + path + ' fehlgeschlagen', r.status, await r.text());
        return {
            zip: Buffer.from(await r.arrayBuffer()),
            headers: Object.fromEntries(r.headers.entries()),
            artifactName: r.headers.get('x-artifact-name') ?? '',
            cache: r.headers.get('x-cache') ?? '',
        };
    }

    build(zip, opts = {}) {
        const name = String(opts.name ?? '');
        const query = name ? 'name=' + encodeURIComponent(name) : '';
        return this._build('/build', zip, 'application/zip', query);
    }

    buildSource(source, opts = {}) {
        const name = String(opts.name ?? '');
        const query = name ? 'name=' + encodeURIComponent(name) : '';
        return this._build('/build-source', String(source), 'text/plain', query);
    }

    buildNative(zip, opts = {}) {
        const name = String(opts.name ?? '');
        const main = String(opts.main ?? 'run');
        const query =
            'name=' + encodeURIComponent(name) + '&main=' + encodeURIComponent(main);
        return this._build('/build-native', zip, 'application/zip', query);
    }
}

export class DaemonClient {
    constructor(cliPath = 'target/debug/wasmrustwasm', opts = {}) {
        this.cliPath = cliPath;
        this.args = Array.isArray(opts.args) ? opts.args.slice() : [];
        this.defaultTimeoutMs = Number(opts.timeoutMs ?? 30000);
        this.child = null;
        this.nextId = 1;
        this.pending = new Map();
        this.stderr = '';
    }

    start() {
        if (this.child) return Promise.resolve(this);
        return new Promise((resolve, reject) => {
            const child = spawn(this.cliPath, ['daemon', ...this.args], {
                stdio: ['pipe', 'pipe', 'pipe'],
            });
            this.child = child;
            child.once('error', (e) => reject(new SdkError('daemon start: ' + e.message)));
            child.once('exit', (code) => {
                const err = new SdkError('daemon beendet (code ' + code + '): ' + this.stderr.slice(0, 200));
                for (const p of this.pending.values()) p.reject(err);
                this.pending.clear();
            });
            child.stderr.on('data', (c) => {
                this.stderr += String(c);
            });
            const rl = createInterface({ input: child.stdout });
            rl.on('line', (line) => {
                let msg;
                try {
                    msg = JSON.parse(line);
                } catch {
                    return;
                }
                const p = this.pending.get(msg.id);
                if (!p) return;
                this.pending.delete(msg.id);
                if (msg.ok === true) p.resolve(msg);
                else p.reject(new SdkError(msg.error ?? 'daemon-fehler', 0, line));
            });
            child.once('spawn', () => resolve(this));
        });
    }

    request(method, params = {}, opts = {}) {
        if (!this.child) throw new SdkError('daemon nicht gestartet');
        const id = this.nextId++;
        const timeoutMs = Number(opts.timeoutMs ?? this.defaultTimeoutMs);
        const line = JSON.stringify({ id, method, params }) + "\n";
        return new Promise((resolve, reject) => {
            const timer = setTimeout(() => {
                this.pending.delete(id);
                reject(new SdkError('daemon-timeout: ' + method));
            }, timeoutMs);
            this.pending.set(id, {
                resolve: (v) => {
                    clearTimeout(timer);
                    resolve(v);
                },
                reject: (e) => {
                    clearTimeout(timer);
                    reject(e);
                },
            });
            this.child.stdin.write(line);
        });
    }

    ping() {
        return this.request('ping');
    }

    check(path) {
        return this.request('check', { path });
    }

    probe(path) {
        return this.request('probe', { path });
    }

    build(path, out) {
        return this.request('build', { path, out });
    }

    native(path, out, opts = {}) {
        return this.request('native', { path, out, ...opts });
    }

    close() {
        if (this.child) {
            this.child.kill();
            this.child = null;
        }
    }
}
