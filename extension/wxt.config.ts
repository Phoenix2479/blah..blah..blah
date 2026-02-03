import { defineConfig } from 'wxt';

export default defineConfig({
  srcDir: 'entrypoints',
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
      'background',
    ],
    host_permissions: [
      '<all_urls>',
    ],
    action: {
      default_popup: 'popup.html',
      default_icon: {
        '16': 'icon/16.png',
        '32': 'icon/32.png',
        '48': 'icon/48.png',
        '128': 'icon/128.png',
      },
    },
    icons: {
      '16': 'icon/16.png',
      '32': 'icon/32.png',
      '48': 'icon/48.png',
      '128': 'icon/128.png',
    },
    web_accessible_resources: [
      {
        resources: ['*.js', '*.css', '*.png'],
        matches: ['<all_urls>'],
      },
    ],
  },
});
