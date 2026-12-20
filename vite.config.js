import { defineConfig } from 'vite';
import laravel from 'laravel-vite-plugin';
import { viteStaticCopy } from 'vite-plugin-static-copy';

export default defineConfig({
  plugins: [
    laravel({
      input: ['resources/js/codemirror.js'],
      refresh: true,
    }),
    viteStaticCopy({
      targets: [
        {
          src: 'resources/js/brython.min.js',
          dest: 'assets',
        },
        {
          src: 'resources/js/brython_stdlib.js',
          dest: 'assets',
        },
      ],
    }),
  ],
});
