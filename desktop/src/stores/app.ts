import { writable, derived } from "svelte/store";
import type { AppStatus, Subscription } from "../types";

interface AppState {
  isRecording: boolean;
  status: AppStatus;
  detectedLanguage: string | null;
  subscription: Subscription;
  isInitialized: boolean;
}

const initialState: AppState = {
  isRecording: false,
  status: { type: "idle" },
  detectedLanguage: null,
  subscription: {
    tier: "free",
    tier_display_name: "Free",
    trial_active: false,
    trial_days_remaining: null,
  },
  isInitialized: false,
};

function createAppStore() {
  const { subscribe, set, update } = writable<AppState>(initialState);

  return {
    subscribe,
    setRecording: (isRecording: boolean) =>
      update((state) => ({ ...state, isRecording })),
    setStatus: (status: AppStatus) =>
      update((state) => ({ ...state, status })),
    setDetectedLanguage: (language: string | null) =>
      update((state) => ({ ...state, detectedLanguage: language })),
    setSubscription: (subscription: Subscription) =>
      update((state) => ({ ...state, subscription })),
    setInitialized: (isInitialized: boolean) =>
      update((state) => ({ ...state, isInitialized })),
    reset: () => set(initialState),
  };
}

export const appState = createAppStore();

// Derived stores for convenience
export const isRecording = derived(
  appState,
  ($appState) => $appState.isRecording
);

export const canUseCloudFeatures = derived(
  appState,
  ($appState) => $appState.subscription.tier !== "free" || $appState.subscription.trial_active
);

export const isPro = derived(
  appState,
  ($appState) => $appState.subscription.tier === "pro" || $appState.subscription.tier === "enterprise"
);
