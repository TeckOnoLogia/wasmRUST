import { readFileSync } from 'node:fs';
import { createRunner } from './rust_runner.mjs';

export async function createRunnerFromFile(path, options = {}) {
    const bytes = new Uint8Array(readFileSync(path));
    return createRunner(bytes, options);
}
