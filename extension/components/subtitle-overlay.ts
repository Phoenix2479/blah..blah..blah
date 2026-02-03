import type { Settings } from '../lib/types';

export class SubtitleOverlayImpl {
  private container: HTMLElement | null = null;
  private translatedElement: HTMLElement | null = null;
  private originalElement: HTMLElement | null = null;
  private settings: Settings;
  private hideTimeout: number | null = null;

  constructor(settings: Settings) {
    this.settings = settings;
  }

  // Mount the overlay to the page
  mount(): void {
    // Create container
    this.container = document.createElement('div');
    this.container.id = 'bbb-subtitle-overlay';
    this.container.style.cssText = this.getContainerStyles();

    // Create translated text element
    this.translatedElement = document.createElement('div');
    this.translatedElement.className = 'bbb-translated';
    this.translatedElement.style.cssText = this.getTranslatedStyles();
    this.container.appendChild(this.translatedElement);

    // Create original text element (if enabled)
    if (this.settings.showOriginal) {
      this.originalElement = document.createElement('div');
      this.originalElement.className = 'bbb-original';
      this.originalElement.style.cssText = this.getOriginalStyles();
      this.container.appendChild(this.originalElement);
    }

    // Mount to body
    document.body.appendChild(this.container);

    // Ensure it stays on top
    this.ensureOnTop();
  }

  // Show translation
  show(translatedText: string, originalText?: string): void {
    if (!this.container || !this.translatedElement) return;

    // Update text
    this.translatedElement.textContent = translatedText;
    if (this.originalElement && originalText) {
      this.originalElement.textContent = originalText;
    }

    // Show container
    this.container.style.opacity = '1';
    this.container.style.transform = 'translateX(-50%) translateY(0)';

    // Clear hide timeout
    if (this.hideTimeout) {
      clearTimeout(this.hideTimeout);
    }

    // Auto-hide after delay
    this.hideTimeout = window.setTimeout(() => {
      this.hide();
    }, 5000);
  }

  // Hide overlay
  hide(): void {
    if (!this.container) return;
    this.container.style.opacity = '0';
    this.container.style.transform = 'translateX(-50%) translateY(20px)';
  }

  // Update settings
  updateSettings(settings: Partial<Settings>): void {
    this.settings = { ...this.settings, ...settings };
    
    // Update styles
    if (this.container) {
      this.container.style.cssText = this.getContainerStyles();
    }
    if (this.translatedElement) {
      this.translatedElement.style.cssText = this.getTranslatedStyles();
    }
    if (this.originalElement) {
      this.originalElement.style.cssText = this.getOriginalStyles();
    }

    // Show/hide original text element
    if (this.originalElement && !this.settings.showOriginal) {
      this.originalElement.style.display = 'none';
    } else if (this.originalElement && this.settings.showOriginal) {
      this.originalElement.style.display = 'block';
    }
  }

  // Update position
  updatePosition(position: 'top' | 'bottom'): void {
    this.settings.subtitlePosition = position;
    if (this.container) {
      this.container.style.cssText = this.getContainerStyles();
    }
  }

  // Destroy the overlay
  destroy(): void {
    if (this.hideTimeout) {
      clearTimeout(this.hideTimeout);
    }
    if (this.container && this.container.parentNode) {
      this.container.parentNode.removeChild(this.container);
    }
    this.container = null;
    this.translatedElement = null;
    this.originalElement = null;
  }

  // Get container styles
  private getContainerStyles(): string {
    const isTop = this.settings.subtitlePosition === 'top';
    
    return `
      position: fixed;
      ${isTop ? 'top: 60px' : 'bottom: 60px'};
      left: 50%;
      transform: translateX(-50%) translateY(0);
      z-index: 2147483647;
      max-width: 80%;
      min-width: 300px;
      padding: 16px 24px;
      background: rgba(0, 0, 0, ${this.settings.subtitleOpacity / 100});
      backdrop-filter: blur(8px);
      border-radius: 12px;
      box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
      color: white;
      text-align: center;
      transition: opacity 0.3s ease, transform 0.3s ease;
      pointer-events: none;
    `;
  }

  // Get translated text styles
  private getTranslatedStyles(): string {
    return `
      font-size: ${this.settings.subtitleFontSize}px;
      font-weight: 500;
      line-height: 1.5;
      text-shadow: 0 2px 4px rgba(0, 0, 0, 0.5);
    `;
  }

  // Get original text styles
  private getOriginalStyles(): string {
    return `
      font-size: ${this.settings.subtitleFontSize * 0.75}px;
      font-weight: 400;
      line-height: 1.4;
      margin-top: 8px;
      opacity: 0.8;
      font-style: italic;
      text-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);
      display: ${this.settings.showOriginal ? 'block' : 'none'};
    `;
  }

  // Ensure overlay stays on top of other elements
  private ensureOnTop(): void {
    const observer = new MutationObserver(() => {
      if (this.container && document.body.lastChild !== this.container) {
        document.body.appendChild(this.container);
      }
    });

    observer.observe(document.body, {
      childList: true,
    });
  }
}

// Global type declaration
declare global {
  function defineContentScript(script: { matches: string[]; main(): void }): void;
  const browser: typeof import('webextension-polyfill');
}
