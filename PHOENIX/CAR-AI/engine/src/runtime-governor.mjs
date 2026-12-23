function requireOfflineAdapter(adapter, kind, method) {
  if (!adapter || adapter.offline !== true || typeof adapter[method] !== "function") {
    throw new TypeError(`${kind} must provide ${method}() and explicitly declare offline: true`);
  }
}

export function estimateAssetBytes(assets = []) {
  if (!Array.isArray(assets)) throw new TypeError("assets must be an array");
  return assets.reduce((total, asset) => {
    const bytes = Number(asset?.bytes);
    if (!Number.isSafeInteger(bytes) || bytes < 0) {
      throw new TypeError("each asset must declare a non-negative integer byte size");
    }
    return total + bytes;
  }, 0);
}

export function fitsAssetBudget(assets, maxBytes = 300 * 1024 * 1024) {
  if (!Number.isSafeInteger(maxBytes) || maxBytes <= 0) {
    throw new TypeError("maxBytes must be a positive integer");
  }
  return estimateAssetBytes(assets) <= maxBytes;
}

/** Lifecycle policy only; the Android host owns microphone and app lifecycle. */
export function createRuntimeGovernor({ onStateChange = () => {}, maxConcurrentTasks = 1 } = {}) {
  if (maxConcurrentTasks !== 1) throw new RangeError("constrained profile supports one inference task at a time");
  if (typeof onStateChange !== "function") throw new TypeError("onStateChange must be a function");

  let awake = false;
  let busy = false;
  let activeKind = null;
  const adapters = new Map();
  const loaded = new Set();

  function emit() {
    onStateChange({ awake, busy, activeKind, loadedModels: [...loaded] });
  }

  async function ensureLoaded(kind, adapter) {
    const previous = adapters.get(kind);
    if (previous && previous !== adapter && loaded.has(kind)) {
      throw new Error(`${kind} adapter cannot be replaced while its model is loaded`);
    }
    adapters.set(kind, adapter);
    if (!loaded.has(kind)) {
      if (typeof adapter.load === "function") await adapter.load();
      loaded.add(kind);
      emit();
    }
  }

  async function run(kind, adapter, method, input) {
    requireOfflineAdapter(adapter, kind, method);
    if (!awake) throw new Error("runtime is asleep; call wake() before inference");
    if (busy) return { ok: false, reason: "busy" };
    busy = true;
    activeKind = kind;
    emit();
    try {
      await ensureLoaded(kind, adapter);
      return { ok: true, value: await adapter[method](input) };
    } finally {
      busy = false;
      activeKind = null;
      emit();
    }
  }

  async function unload(kind) {
    if (!loaded.has(kind)) return;
    const adapter = adapters.get(kind);
    if (typeof adapter?.unload === "function") await adapter.unload();
    loaded.delete(kind);
    emit();
  }

  return {
    get snapshot() { return { awake, busy, activeKind, loadedModels: [...loaded] }; },
    async wake() { awake = true; emit(); return this.snapshot; },
    runRecognition(adapter, audio) { return run("recognizer", adapter, "transcribe", audio); },
    runSynthesis(adapter, text) { return run("synthesizer", adapter, "synthesize", text); },
    async trimMemory() {
      if (busy) return { ok: false, reason: "busy" };
      await unload("synthesizer");
      await unload("recognizer");
      return { ok: true, released: true };
    },
    async sleep() {
      if (busy) return { ok: false, reason: "busy" };
      await unload("synthesizer");
      await unload("recognizer");
      awake = false;
      emit();
      return { ok: true, asleep: true };
    }
  };
}
