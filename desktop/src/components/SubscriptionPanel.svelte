<script lang="ts">
  import type { Subscription } from "../types";

  export let subscription: Subscription;

  const plans = [
    {
      id: "free",
      name: "Beta (Free)",
      price: "$0",
      period: "during beta",
      features: [
        "✅ Local AI models (Whisper, NLLB, Piper)",
        "✅ Unlimited local transcription",
        "✅ Basic translation",
        "✅ Community support",
        "🎁 Cloud APIs included during beta!",
      ],
      notIncluded: [],
      recommended: true,
      badge: "CURRENT",
    },
    {
      id: "future-pro",
      name: "Pro (Coming Soon)",
      price: "$9.99",
      period: "per month",
      features: [
        "Everything in Free",
        "Cloud API integration",
        "Priority support",
        "Advanced settings",
      ],
      notIncluded: [],
      recommended: false,
      badge: "COMING SOON",
    },
  ];

  function startTrial() {
    // During beta, everyone gets pro features
    console.log("Beta: All features unlocked!");
  }
</script>

<div class="p-6 max-w-4xl mx-auto">
  <div class="bg-gradient-to-r from-primary-500 to-primary-600 rounded-2xl p-8 text-white mb-8">
    <h2 class="text-3xl font-bold mb-2">🎉 Beta Testing Program</h2>
    <p class="text-primary-100 text-lg">
      Welcome to the blah..blah..blah beta! All features are currently free.
      Help us improve by sharing your feedback.
    </p>
  </div>

  <!-- Current Plan -->
  <div class="bg-green-50 dark:bg-green-900/20 border border-green-200 dark:border-green-800 rounded-xl p-6 mb-8">
    <div class="flex items-center justify-between">
      <div>
        <p class="text-sm text-green-600 dark:text-green-400 font-medium mb-1">Your Status</p>
        <h3 class="text-2xl font-bold text-gray-900 dark:text-white">
          Beta Tester 🧪
        </h3>
        <p class="text-sm text-green-600 mt-1">
          You have access to all features during the beta period
        </p>
      </div>
      <div class="text-right">
        <span class="bg-green-500 text-white text-sm font-bold px-4 py-2 rounded-full">
          ALL FEATURES UNLOCKED
        </span>
      </div>
    </div>
  </div>

  <!-- Beta Info -->
  <div class="grid md:grid-cols-2 gap-6 mb-8">
    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5 text-primary-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
        </svg>
        What's Included in Beta
      </h3>
      <ul class="space-y-3">
        <li class="flex items-start gap-3">
          <svg class="w-5 h-5 text-green-500 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
          </svg>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            <strong>Local Models:</strong> Whisper, NLLB, Piper (fully offline)
          </span>
        </li>
        <li class="flex items-start gap-3">
          <svg class="w-5 h-5 text-green-500 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
          </svg>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            <strong>Cloud APIs:</strong> OpenAI, DeepL, ElevenLabs (beta perk!)
          </span>
        </li>
        <li class="flex items-start gap-3">
          <svg class="w-5 h-5 text-green-500 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
          </svg>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            <strong>Desktop App:</strong> Windows, macOS, Linux
          </span>
        </li>
        <li class="flex items-start gap-3">
          <svg class="w-5 h-5 text-green-500 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
            <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
          </svg>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            <strong>Browser Extension:</strong> Chrome, Firefox, Edge
          </span>
        </li>
      </ul>
    </div>

    <div class="bg-white dark:bg-gray-800 rounded-xl p-6 border border-gray-200 dark:border-gray-700">
      <h3 class="text-lg font-semibold mb-4 flex items-center gap-2">
        <svg class="w-5 h-5 text-yellow-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" 
            d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
        </svg>
        Beta Limitations
      </h3>
      <ul class="space-y-3">
        <li class="flex items-start gap-3">
          <span class="text-yellow-500 font-bold">!</span>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            Some translations may be slower or less accurate while we optimize
          </span>
        </li>
        <li class="flex items-start gap-3">
          <span class="text-yellow-500 font-bold">!</span>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            Model downloads are required (75MB - 3GB depending on model)
          </span>
        </li>
        <li class="flex items-start gap-3">
          <span class="text-yellow-500 font-bold">!</span>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            System audio capture may require additional setup on some systems
          </span>
        </li>
        <li class="flex items-start gap-3">
          <span class="text-yellow-500 font-bold">!</span>
          <span class="text-gray-700 dark:text-gray-300 text-sm">
            Occasional crashes possible - please report them!
          </span>
        </li>
      </ul>
    </div>
  </div>

  <!-- Feedback -->
  <div class="bg-blue-50 dark:bg-blue-900/20 border border-blue-200 dark:border-blue-800 rounded-xl p-6">
    <h3 class="text-lg font-semibold mb-3 text-blue-900 dark:text-blue-100">
      Help Us Improve
    </h3>
    <p class="text-blue-800 dark:text-blue-200 mb-4">
      Found a bug? Have a feature request? We'd love to hear from you!
    </p>
    <div class="flex flex-wrap gap-3">
      <a 
        href="https://github.com/yourusername/blah-blah-blah/issues/new?template=bug_report.md" 
        target="_blank"
        class="inline-flex items-center gap-2 px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors"
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
          <path fill-rule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7 4a1 1 0 11-2 0 1 1 0 012 0zm-1-9a1 1 0 00-1 1v4a1 1 0 102 0V6a1 1 0 00-1-1z" clip-rule="evenodd" />
        </svg>
        Report a Bug
      </a>
      <a 
        href="https://github.com/yourusername/blah-blah-blah/issues/new?template=feature_request.md" 
        target="_blank"
        class="inline-flex items-center gap-2 px-4 py-2 bg-white dark:bg-gray-700 text-blue-600 dark:text-blue-300 border border-blue-200 dark:border-blue-600 rounded-lg hover:bg-blue-50 dark:hover:bg-gray-600 transition-colors"
      >
        <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" />
        </svg>
        Request Feature
      </a>
      <a 
        href="https://discord.gg/your-invite" 
        target="_blank"
        class="inline-flex items-center gap-2 px-4 py-2 bg-white dark:bg-gray-700 text-gray-700 dark:text-gray-300 border border-gray-200 dark:border-gray-600 rounded-lg hover:bg-gray-50 dark:hover:bg-gray-600 transition-colors"
      >
        <svg class="w-5 h-5" fill="currentColor" viewBox="0 0 24 24">
          <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028 14.09 14.09 0 0 0 1.226-1.994.076.076 0 0 0-.041-.106 13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.03z"/>
        </svg>
        Join Discord
      </a>
    </div>
  </div>

  <!-- Future Pricing (for reference) -->
  <div class="mt-8 pt-8 border-t border-gray-200 dark:border-gray-700">
    <p class="text-sm text-gray-500 dark:text-gray-400 text-center">
      After beta, we'll introduce paid tiers. Beta testers may receive special perks. 
      <br />
      We promise: local models will always be free. Your data never leaves your device unless you choose cloud APIs.
    </p>
  </div>
</div>
