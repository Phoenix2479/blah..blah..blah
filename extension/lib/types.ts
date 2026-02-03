/// Type definitions for the browser extension

export interface ExtensionState {
  isRecording: boolean;
  sourceLang: string;
  targetLang: string;
  showOriginal: boolean;
  useCloud: boolean;
}

export interface Settings {
  sourceLang: string;
  targetLang: string;
  showOriginal: boolean;
  useCloud: boolean;
  subtitlePosition: 'top' | 'bottom';
  subtitleFontSize: number;
  subtitleOpacity: number;
}

export type TranslationMessage = 
  | { type: 'TRANSLATION'; originalText: string; translatedText: string; language: string }
  | { type: 'STATUS'; status: string; language?: string }
  | { type: 'ERROR'; error: string };

export type BackgroundMessage =
  | { type: 'START_RECORDING'; tabId: number; settings: Settings }
  | { type: 'STOP_RECORDING'; tabId: number }
  | { type: 'GET_STATUS' };

export interface SubtitleOverlay {
  show(text: string, originalText?: string): void;
  hide(): void;
  updatePosition(position: 'top' | 'bottom'): void;
  updateStyle(style: Partial<CSSStyleDeclaration>): void;
}
