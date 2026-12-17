import adapter from '@sveltejs/adapter-static';
import { defineConfig } from 'vite';
import { sveltekit } from '@sveltejs/kit/vite';
import { functionsMixins } from 'vite-plugin-functions-mixins';

export default defineConfig({
  build: {
    cssTarget: 'esnext'
  },
  plugins: [
    sveltekit({
      adapter: adapter({ fallback: 'index.html' })
    }),
    functionsMixins({ deps: ['m3-svelte'] })
  ],
  server: {
    fs: {
      allow: ['..']
    }
  }
});
