// Opt-in, rein lokale Diagnose-Telemetrie fuer den Browser-Builder.
// Standard: aus. Keine Netzwerkaufrufe, keine PII, kein Quelltext, keine URLs.
const ENABLED_KEY = 'wasmrust.builder.telemetry.enabled';
const EVENTS_KEY = 'wasmrust.builder.telemetry.v1';
const MAX_EVENTS = 50;
const KINDS = new Set(['session-start', 'build-start', 'build-done', 'build-error', 'build-cancel']);
const NUM_FIELDS = ['ms', 'inputBytes', 'wasmBytes', 'initialBytes', 'peakBytes', 'errorLen'];
const PHASES = new Set(['compile', 'worker']);

function store() {
    try {
        return typeof localStorage !== 'undefined' ? localStorage : null;
    } catch {
        return null;
    }
}

export function telemetryEnabled() {
    const s = store();
    try {
        return !!s && s.getItem(ENABLED_KEY) === '1';
    } catch {
        return false;
    }
}

export function setTelemetryEnabled(on) {
    const s = store();
    if (!s) return false;
    try {
        s.setItem(ENABLED_KEY, on ? '1' : '0');
        return true;
    } catch {
        return false;
    }
}

export function listEvents() {
    const s = store();
    if (!s) return [];
    try {
        const raw = s.getItem(EVENTS_KEY);
        const a = raw ? JSON.parse(raw) : [];
        return Array.isArray(a) ? a : [];
    } catch {
        return [];
    }
}

function writeEvents(events) {
    const s = store();
    if (!s) return;
    try {
        s.setItem(EVENTS_KEY, JSON.stringify(events.slice(0, MAX_EVENTS)));
    } catch {
        // Quota voll: aeltere Events verwerfen und erneut versuchen.
        try {
            s.setItem(EVENTS_KEY, JSON.stringify(events.slice(0, Math.max(1, MAX_EVENTS >> 1))));
        } catch {}
    }
}

export function recordEvent(kind, data) {
    if (!telemetryEnabled() || !KINDS.has(kind)) return null;
    const d = data && typeof data === 'object' ? data : {};
    const ev = { t: new Date().toISOString(), kind };
    for (const k of NUM_FIELDS) {
        const v = Number(d[k]);
        if (Number.isFinite(v) && v >= 0) ev[k] = Math.round(v);
    }
    if (typeof d.phase === 'string' && PHASES.has(d.phase)) ev.phase = d.phase;
    const events = listEvents();
    events.unshift(ev);
    writeEvents(events);
    return ev;
}

export function clearEvents() {
    const s = store();
    if (!s) return;
    try {
        s.removeItem(EVENTS_KEY);
    } catch {}
}

export function exportEvents() {
    return JSON.stringify(
        {
            schema: 1,
            kind: 'wasmrust-builder-telemetry',
            generated: new Date().toISOString(),
            enabled: telemetryEnabled(),
            events: listEvents(),
        },
        null,
        2
    );
}

export function exportErrorReport() {
    return JSON.stringify(
        {
            schema: 1,
            kind: 'wasmrust-builder-error-report',
            generated: new Date().toISOString(),
            enabled: telemetryEnabled(),
            retention: 'local only; clearTelemetryData removes events and opt-in',
            events: listEvents().filter((e) => e.kind === 'build-error'),
        },
        null,
        2
    );
}

export function clearTelemetryData() {
    const s = store();
    if (!s) return false;
    try {
        s.removeItem(EVENTS_KEY);
        s.removeItem(ENABLED_KEY);
        return true;
    } catch {
        return false;
    }
}
