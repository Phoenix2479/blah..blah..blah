import { writable, derived } from "svelte/store";
import type { ConversationTranslation } from "../types";

interface ConversationState {
  isActive: boolean;
  languageA: string;
  languageB: string;
  speakerAActive: boolean;
  speakerBActive: boolean;
  translations: ConversationTranslation[];
}

function createConversationStore() {
  const { subscribe, set, update } = writable<ConversationState>({
    isActive: false,
    languageA: "en",
    languageB: "es",
    speakerAActive: false,
    speakerBActive: false,
    translations: [],
  });

  return {
    subscribe,
    setActive: (active: boolean) =>
      update((s) => ({ ...s, isActive: active })),
    setLanguages: (a: string, b: string) =>
      update((s) => ({ ...s, languageA: a, languageB: b })),
    setSpeakerActivity: (speaker: "A" | "B", active: boolean) =>
      update((s) => ({
        ...s,
        speakerAActive: speaker === "A" ? active : s.speakerAActive,
        speakerBActive: speaker === "B" ? active : s.speakerBActive,
      })),
    addTranslation: (t: ConversationTranslation) =>
      update((s) => ({
        ...s,
        translations: [t, ...s.translations].slice(0, 100),
      })),
    clearTranslations: () =>
      update((s) => ({ ...s, translations: [] })),
    reset: () =>
      set({
        isActive: false,
        languageA: "en",
        languageB: "es",
        speakerAActive: false,
        speakerBActive: false,
        translations: [],
      }),
  };
}

export const conversationState = createConversationStore();
