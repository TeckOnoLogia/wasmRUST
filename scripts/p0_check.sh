#!/usr/bin/env bash
# P0-Check: Standard-, Offline- und Stress-Browser-Smoke + optional Cross-Browser.
# Nicht Teil von check_all; fuer den woechentlichen P0-Lauf gedacht.
set -uo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.local/bin:$PATH"

fail=0

echo "== P0: Builder-Speicher (Versionen/Telemetrie) =="
node scripts/builder_storage_test.mjs --out compat/builder-storage.json || fail=1

echo "== P0: Standard-Smoke =="
node scripts/browser_smoke.mjs --require --out compat/browser-smoke.json || fail=1

echo "== P0: Offline-Smoke =="
node scripts/browser_smoke.mjs --require --offline --out compat/browser-smoke-offline.json || fail=1

echo "== P0: Stress-Smoke =="
node scripts/browser_smoke.mjs --require --stress --out compat/browser-smoke-stress.json || fail=1

echo "== P0: Cross-Browser (optional) =="
if node -e "import('playwright').then(()=>process.exit(0)).catch(()=>process.exit(1))" 2>/dev/null; then
    node scripts/browser_smoke_cross.mjs --browser firefox --require \
        --out compat/browser-smoke-cross.json || fail=1
    rm -f compat/browser-smoke-cross-webkit.json
    node scripts/browser_smoke_cross.mjs --browser webkit --allow-known-stack-limit \
        --out compat/browser-smoke-cross-webkit.json || fail=1
else
    rm -f compat/browser-smoke-cross.json compat/browser-smoke-cross-webkit.json
    echo "skip (playwright fehlt: npm i playwright && npx playwright install firefox webkit)"
fi

node -e '
const fs = require("fs");
function read(p) {
    try { return JSON.parse(fs.readFileSync(p, "utf8")); } catch { return null; }
}
const report = {
    schema: 1,
    kind: "p0-report",
    generated: new Date().toISOString(),
    standard: read("compat/browser-smoke.json"),
    offline: read("compat/browser-smoke-offline.json"),
    stress: read("compat/browser-smoke-stress.json"),
    cross: read("compat/browser-smoke-cross.json"),
    webkit: read("compat/browser-smoke-cross-webkit.json"),
    storage: read("compat/builder-storage.json"),
};
const has = (r) => !!(r && r.ok === true);
const peakOf = (r) => {
    const g = r && r.guest;
    if (!g) return null;
    const v = g.mobilePeakBytes ?? g.memoryBytes ?? g.peakBytes;
    return typeof v === "number" ? v : null;
};
const peaks = [report.standard, report.offline, report.stress]
    .map(peakOf)
    .filter((v) => typeof v === "number");
const mobilePeak = peaks.length ? Math.max(...peaks) : null;
const mobileBudget = 512 * 1024 * 1024;
report.summary = {
    chrome: report.standard && report.standard.browser ? report.standard.browser.cdp : null,
    firefox: report.cross ? report.cross.browserVersion || null : null,
    webkit: report.webkit ? report.webkit.browserVersion || null : null,
    mobilePeakBytes: mobilePeak,
    mobileBudgetBytes: mobileBudget,
    mobileOk: mobilePeak === null ? null : mobilePeak <= mobileBudget,
    builderDefaultsOk: has(report.standard && report.standard.builderDefaults),
    builderSubpathOk: has(report.standard && report.standard.builderSubpath),
    storageOk: has(report.storage),
    offlineOk: !!(report.offline && report.offline.offline && report.offline.offline.ok),
    stressOk: !!(report.stress && report.stress.stress && report.stress.stress.ok),
    webkitStatus: report.webkit ? (report.webkit.skipped ? "skip" : report.webkit.ok ? "ok" : "fail") : "absent",
    webkitKnownLimitation: report.webkit ? report.webkit.knownLimitation || null : null,
};
report.ok = has(report.standard) && has(report.offline) && has(report.stress) &&
    has(report.storage) &&
    (report.cross ? has(report.cross) : true) &&
    (report.webkit ? has(report.webkit) : true) &&
    (report.summary.mobileOk !== false) &&
    report.summary.builderDefaultsOk === true &&
    report.summary.builderSubpathOk === true;
fs.writeFileSync("compat/p0-report.json", JSON.stringify(report, null, 2) + "\n");
console.log("P0-Report: compat/p0-report.json ok=" + report.ok +
    " (mobile " + (report.summary.mobileOk ? "ok" : "FAIL") +
    " " + (mobilePeak === null ? "?" : Math.round(mobilePeak / 1048576)) + "/512 MiB, webkit " +
    report.summary.webkitStatus + ", defaults " +
    (report.summary.builderDefaultsOk ? "ok" : "FAIL") + ", subpath " +
    (report.summary.builderSubpathOk ? "ok" : "FAIL") + ", storage " +
    (report.summary.storageOk ? "ok" : "FAIL") + ")");
process.exit(report.ok ? 0 : 1);
' || fail=1

if [ "$fail" != "0" ]; then
    echo
    echo "P0 FAIL"
    exit 1
fi
echo
echo "P0 OK"
