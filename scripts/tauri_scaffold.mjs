import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

function safeName(name) {
    if (!/^[a-z][a-z0-9_-]*$/.test(name)) {
        throw new Error(
            "name muss mit a-z beginnen und nur a-z, 0-9, '_' oder '-' enthalten: " + name
        );
    }
    return name;
}

function crateName(name) {
    return name.replace(/-/g, '_');
}

export function tauriScaffold(name, outDir) {
    safeName(name);
    const crate = crateName(name);
    const files = new Map();
    files.set(
        'package.json',
        JSON.stringify(
            {
                name,
                private: true,
                version: '0.1.0',
                scripts: { dev: 'tauri dev', build: 'tauri build' },
                devDependencies: { '@tauri-apps/cli': '^2' },
            },
            null,
            2
        ) + '\n'
    );
    files.set(
        'ui/index.html',
        `<!doctype html>
<html lang="de">
<head>
<meta charset="utf-8">
<title>${name}</title>
</head>
<body>
<h1>${name}</h1>
<button id="greet">Begrüßen</button>
<pre id="out"></pre>
<script type="module">
const invoke = window.__TAURI__?.core?.invoke;
document.getElementById('greet').addEventListener('click', async () => {
    if (!invoke) {
        document.getElementById('out').textContent = 'Tauri-Kontext fehlt (im Browser geöffnet)';
        return;
    }
    document.getElementById('out').textContent = await invoke('greet', { name: '${name}' });
});
</script>
</body>
</html>
`
    );
    files.set(
        'src-tauri/Cargo.toml',
        `[package]
name = "${crate}"
version = "0.1.0"
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = [] }
`
    );
    files.set('src-tauri/build.rs', 'fn main() {\n    tauri_build::build()\n}\n');
    files.set(
        'src-tauri/src/main.rs',
        `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[tauri::command]
fn greet(name: &str) -> String {
    format!("hallo {name} von ${name}")
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("tauri-run fehlgeschlagen");
}
`
    );
    files.set(
        'src-tauri/tauri.conf.json',
        JSON.stringify(
            {
                $schema: 'https://schema.tauri.app/config/2',
                productName: name,
                version: '0.1.0',
                identifier: `com.example.${crate}`,
                build: { frontendDist: '../ui' },
                app: {
                    withGlobalTauri: true,
                    windows: [{ title: name, width: 900, height: 600 }],
                    security: { csp: null },
                },
                bundle: { active: true, targets: 'all' },
            },
            null,
            2
        ) + '\n'
    );
    files.set(
        'README.md',
        `# ${name} (Tauri 2)

Gerüst aus \`scripts/tauri_scaffold.mjs\` (Plan-Phase G1). Der Build läuft über den
kanonischen Rust-Agenten (Phase G2): rustc/cargo + Tauri-CLI + Plattform-SDKs.

## Lokal

\`\`\`sh
npm install
npm run dev
\`\`\`

## Kanonischer Build (Agent)

1. Projekt-ZIP an den Rust-Build-Agenten senden (\`scripts/rust_build_agent.mjs\`); für
   Tauri wird der Agent um \`tauri build\` und die jeweiligen SDKs erweitert.
2. Signierung/Notarisierung (E4/E5, G3) folgt im Agent.

Hinweis: Dieses Gerüst nutzt bewusst noch nicht den eigenen Compiler (T4-Pfad); es ist
die Produktbrücke, bis die Teilmenge Tauri-tauglich ist (G4).
`
    );
    files.set('.gitignore', 'node_modules/\ntarget/\ndist/\n');
    mkdirSync(outDir, { recursive: true });
    for (const [rel, text] of files) {
        const path = join(outDir, rel);
        mkdirSync(join(path, '..'), { recursive: true });
        writeFileSync(path, text);
    }
    return { name, files: [...files.keys()] };
}

const entry = process.argv[1];
const isMain = entry !== undefined && import.meta.url === pathToFileURL(entry).href;
if (isMain) {
    const argv = process.argv.slice(2);
    if (argv.length < 2) {
        console.error('aufruf: node tauri_scaffold.mjs <name> <out-dir>');
        process.exit(2);
    }
    try {
        const out = tauriScaffold(argv[0], argv[1]);
        console.log('OK name=' + out.name + ' dateien=' + out.files.length);
    } catch (e) {
        console.error(String(e && e.message ? e.message : e));
        process.exit(1);
    }
}
