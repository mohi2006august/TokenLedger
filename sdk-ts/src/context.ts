import { AsyncLocalStorage } from "node:async_hooks";

export interface FinOpsTags {
  customerId?: string;
  feature?: string;
  plan?: string;
  [key: string]: unknown;
}

const storage = new AsyncLocalStorage<FinOpsTags>();

/**
 * Execute an asynchronous function within a FinOps tagging scope.
 */
export function withTag<T>(tags: FinOpsTags, callback: () => Promise<T>): Promise<T> {
  const current = storage.getStore() || {};
  const merged = { ...current, ...tags };
  return storage.run(merged, callback);
}

/**
 * Retrieve current active FinOps tags.
 */
export function getCurrentTags(): FinOpsTags {
  return storage.getStore() || {};
}
