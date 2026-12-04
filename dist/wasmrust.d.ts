export class RunnerError extends Error {}

export interface RunnerOptions {
    imports?: WebAssembly.Imports;
    maxSourceBytes?: number;
    maxWasmBytes?: number;
    maxMemoryBytes?: number;
}

export interface Runner {
    compile(src: string): Uint8Array;
    instantiate(
        bytes: Uint8Array | ArrayBuffer,
        imports?: WebAssembly.Imports
    ): Promise<WebAssembly.Instance>;
    run(
        src: string,
        exportName?: string,
        args?: unknown[],
        imports?: WebAssembly.Imports
    ): Promise<unknown>;
    evalNumber(body: string, n?: number): Promise<number>;
    instance: WebAssembly.Instance;
    exports: WebAssembly.Exports;
}

export function createRunner(
    source: Uint8Array | ArrayBuffer | WebAssembly.Module,
    options?: RunnerOptions
): Promise<Runner>;

export function loadRunner(
    url?: string | URL,
    options?: RunnerOptions
): Promise<Runner>;
