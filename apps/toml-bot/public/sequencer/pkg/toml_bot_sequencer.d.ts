/* tslint:disable */
/* eslint-disable */

export class WebSequencer {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Async constructor (`await WebSequencer.create(canvas, sampleRate)` in JS).
     */
    static create(canvas: HTMLCanvasElement, sample_rate: number): Promise<WebSequencer>;
    process(now_us: number, out: Float32Array): void;
    render(): void;
    set_freq(freq_hz: number): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_websequencer_free: (a: number, b: number) => void;
    readonly websequencer_create: (a: any, b: number) => any;
    readonly websequencer_process: (a: number, b: number, c: number, d: number, e: any) => void;
    readonly websequencer_render: (a: number) => void;
    readonly websequencer_set_freq: (a: number, b: number) => void;
    readonly wasm_bindgen__convert__closures_____invoke__h0bc13ea930fd8ee3: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen__convert__closures_____invoke__h63f4c5abcb1c5d6d: (a: number, b: number, c: any, d: any) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
