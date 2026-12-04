# NEXT-WEEK — öffentlicher Wochenplan

**Stand:** 04.12.2026 (v2.613)
**Planungswoche:** 07.–11.12.2026
**Nächste Aktualisierung:** Freitag, 11.12.2026 (vor dem Public-Snapshot)

Dieses Dokument ist der öffentliche Arbeitsplan. Es wird **jeden Freitag vor
dem Upload** aktualisiert. Die Reihenfolge ist eine Priorisierung, keine
Garantie: Wenn ein Gate rot wird oder ein Blocker auftaucht, kann die Woche
umsortiert werden.

## 1. Kurzlage

| Kennzahl | Stand 04.12.2026 |
|---|---|
| Version | v2.613 |
| Compiler-Tests | **693** |
| Oracle | **276** = 211 grün / 9 rot / 32 abgelehnt / 24 Extension |
| Prep (C9/C10/C3/D4/P7) | **290** = 112 grün / 160 rot / 17 abgelehnt |
| Korpus | **469/469** |
| Apps | **50/50** |
| Security | **480/471 PASS, 0 FINDING, 9 INFO** |
| Fixpoint | **19.125.539 B / 42,14 s** (`c2 == c3`) |
| goal.md-Metrik | **29,4 % done-only / 63,0 % gewichtet** |

**Kurzfazit:** T0/T1 sind produktiv nutzbar, T2 ist eine breite Teilmenge,
Selfhosting und Browser-Builder laufen. Die größten Lücken sind **C9
Unsafe/FFI**, **D4 IO/Netz**, **D7 async**, **C10 Drop-Rest** und **C3
Trait-Objekte**. Die Oracle-Rotfälle sind auf **0** gefallen; 32 Fälle sind
bewusst abgelehnt, 32 sind Extension-/Grenzfälle (davon viele `d7-future`).

## 2. Ziele dieser Woche (vermutlich)

| Prio | Bereich | Ziel | Fertig, wenn … |
|---:|---|---|---|
| 1 | **D7 async** | `d7-future`-Extensions in tragfähige Features überführen | mindestens 2–3 Extension-Fälle grün; Async-Closure/Struct-Return/Executor-Grenzen dokumentiert; 0 rote Oracle-Fälle halten |
| 2 | **C9 Unsafe/Pointer** | Pointer-Syntax + `unsafe`-Block-Subset starten | erste Prep-C9-Fälle grün; klare Grenzen für Raw-Pointer/FFI |
| 3 | **D4 IO/FS** | `hostabi`-File/Handle-ABI in den Kern-Pfad bringen | `File`/`OpenOptions`/`fs::read`/`write`-E2E; Prep-D4 erste Fälle grün |
| 4 | **C10/C3** | Drop-Randfälle + Trait-Objekt-Dispatch | Prep-C10/C3 netto ≥ +10 grün; keine Regressionen |
| 5 | **C7/C12** | letzten C7-Rotfall + abgelehnte C12-Attribute prüfen | Oracle-C7 100 % grün oder klar abgelehnt; C12-Grenzen dokumentiert |
| 6 | **Kernel-Rest** | `String::parse`, `entry`-Default-Deref, Push-Performance | Kandidaten aus `WEITER.md` grün; Bench nicht schlechter |
| 7 | **Freitags-Release** | Snapshot aktualisieren, prüfen, als Pre-Release hochladen | `gate.sh --full` grün, Fixpoint, Dist, `NEXT-WEEK.md` aktualisiert |

## 3. Konkrete Arbeitspakete

### 3.1 D7 async (höchste Oracle-Ausbeute)
- Verbleibende Fälle in `oracle/cases/d7-future/` durchgehen.
- Fokus: `async`-Closures, `async` Struct-Return, `await`-Grenzen,
  `join!`/Ready-Future-Kombinationen.
- Ziel: echte Executor-/`spawn`-Grenzen sauber dokumentieren, nicht still
  falsch kompilieren.

### 3.2 C9 Unsafe/Pointer
- `unsafe`-Blöcke, Rohzeiger-Syntax und einfache Pointer-Reads/Write als
  Teilmenge prüfen.
- Prep-C9-Fälle (aktuell 2/65 grün) als Leitschnur; zuerst die Fälle mit
  klarer Semantik und ohne FFI-Abhängigkeit.
- Kein `build.rs`/Proc-Macro-Ausbau (bleibt T4).

### 3.3 D4 IO/FS
- `hostabi/` (FileTable, `file_*`, VFS/OPFS/Node) in den Compiler-/Glue-Pfad
  integrieren.
- `std::fs::File`/`OpenOptions`-Teilmenge, `read`/`write`/`seek`/`flush`,
  Fehlerabbildung.
- Prep-D4 (18/59 grün) als Checkliste; Netz/Threads bleiben vorerst Grenze.

### 3.4 C10/C3
- C10: Callee-Arg-Drops/Tail-vor-Drop-Rest, Drop-Glue in verschachtelten
  Feldern/Vecs.
- C3: Trait-Objekte/`dyn`-Dispatch, Default-Methoden, assoziierte Typen.
- Prep-C10/C3 als Fortschrittsmaß; keine stillen Miscompiles.

### 3.5 Kernel-Rest und Doku
- `String::parse`, `entry`-Default-Deref, Push-/String-Wachstum-Rest.
- `goal.md`-Statuszellen nur mit Beleg ändern (Compat-Matrix).
- `NEXT-WEEK.md` und `docs/releases.md` jede Woche nachziehen.

## 4. Gates und Definition of Done

Jede Woche muss vor dem Upload erfüllt sein:

```sh
cargo +1.100.0 build --workspace          # 0 Warnungen
./scripts/gate.sh --full                  # GATE OK
./scripts/corpus.sh --report               # Korpus PASS
cargo +1.100.0 test -p compiler --test selfhost -- --ignored
# Fixpoint c2 == c3 byte-identisch
./scripts/dist.sh
./scripts/public_sync.sh                   # Staging, kein Push
```

Der Push bleibt **Owner-Entscheidung** (manuell, als Pre-Release).

## 5. Offene Entscheidungen und Blocker

- **Signierung/Notarisierung:** Zertifikate/Apple-ID fehlen; native Artefakte
  sind unsigniert. Owner-Env und Prozess siehe unten.
- **Toolchains:** MSVC/Windows-SDK und Zig-Cross-Link sind teilweise
  Skip/optional; kein harter Blocker für den WASM-Kern.
- **T4:** `build.rs`, Proc-Macros und native Link-Deps bleiben im
  1.0-Vertrag abgelehnt.
- **`goal-fast-track.md`:** existiert im Repo nicht; falls es zusätzlichen
  Scope definiert, muss es vor der Planung geliefert werden.
- **String-Wachstum:** Stufe 1 (lokale Strings) ist amortisiert; Felder/Vec/
  `&mut`/Rückgaben können weiter O(n²) sein.

## 6. Übergabe (für eine Nachfolge)

Wenn jemand anders übernimmt:

1. `WEITER.md` §0 (letzter Pausenstand), `STAND.md` und diese Datei lesen.
2. `docs/README.md` → Architektur, Testing, Subset; `SELFHOST_STYLE.md` für
   die Teilmenge.
3. Mit `./scripts/gate.sh --quick` starten; vor Änderungen ein Snapshot der
   heißen Dateien anlegen.
4. Pro Inkrement: kleines Feature + Regression/Orakel + `gate --quick`;
   `gate --full` + Fixpoint nur pro Batch.
5. Jede Woche: `NEXT-WEEK.md` aktualisieren, dann Freitags-Snapshot.

### 6.1 Organisatorische Secret-Namen (nur Namen, keine Werte)

Diese Namen sind **keine Secrets**, sondern Organisations-/Env-Namen für den
Release-Owner. Werte stehen ausschließlich im Owner-Environment, nie im Repo.

| Name | Zweck |
|---|---|
| `MACOS_CERT_P12_BASE64` | macOS-Developer-ID-Zertifikat (base64) |
| `MACOS_CERT_PASSWORD` | Passwort zum `.p12` |
| `MACOS_IDENTITY` | codesign-Identität |
| `NOTARY_PROFILE` | Keychain-Profil für `notarytool` |
| `NOTARY_APPLE_ID` | Apple-ID für die Notarisierung |
| `NOTARY_TEAM_ID` | Apple-Team-ID |
| `NOTARY_PASSWORD` | app-spezifisches Notary-Passwort |
| `WINDOWS_CERT_PFX_BASE64` | Windows-Code-Signing-Zertifikat (base64) |
| `WINDOWS_CERT_PASSWORD` | Passwort zum `.pfx` |
| `WINDOWS_CERT_SHA1` | Zertifikat-Thumbprint für `signtool` |

**Nicht im Public-Repo:** Secret-Werte, Tokens, private Schlüssel. Die
öffentlichen Reports enthalten diese Namen nicht; sie stehen nur in dieser
Übergabe-Übersicht.

## 7. Nächste Aktualisierung

**Freitag, 11.12.2026:** Ergebnisse der Woche eintragen, Ziele für
14.–18.12.2026 setzen, Snapshot prüfen und als Pre-Release veröffentlichen.
