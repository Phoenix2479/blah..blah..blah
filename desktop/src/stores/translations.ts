import { writable, derived } from "svelte/store";
import type { Translation } from "../types";

interface TranslationsState {
  items: Translation[];
  isLoading: boolean;
  error: string | null;
}

const initialState: TranslationsState = {
  items: [],
  isLoading: false,
  error: null,
};

function createTranslationsStore() {
  const { subscribe, set, update } = writable<TranslationsState>(initialState);

  return {
    subscribe,
    addTranslation: (translation: Translation) =>
      update((state) => ({
        ...state,
        items: [translation, ...state.items].slice(0, 100), // Keep last 100
      })),
    setTranslations: (translations: Translation[]) =>
      update((state) => ({ ...state, items: translations })),
    clearTranslations: () =>
      update((state) => ({ ...state, items: [] })),
    setLoading: (isLoading: boolean) =>
      update((state) => ({ ...state, isLoading })),
    setError: (error: string | null) =>
      update((state) => ({ ...state, error })),
    reset: () => set(initialState),
  };
}

export const translations = createTranslationsStore();

// Derived stores
export const hasTranslations = derived(
  translations,
  ($translations) => $translations.items.length > 0
);

export const lastTranslation = derived(
  translations,
  ($translations) => $translations.items[0] || null
);
