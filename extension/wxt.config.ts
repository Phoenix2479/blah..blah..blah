import { defineConfig } from 'wxt';

// See https://wxt.dev/api/config.html
export default defineConfig({
  outDir: 'dist',
  manifest: {
    name: 'blah..blah..blah - Voice Translation',
    description: 'Real-time voice translation for any video or audio on the web',
    version: '0.1.0',
    permissions: [
      'activeTab',
      'storage',
      'tabCapture',
      'offscreen',
      'nativeMessaging',
      'scripting',
    ],
    host_permissions: [
      '<all_urls>',
    ],
  },
});
