import inertia from '@inertiajs/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        // Vue SFC не проходят type-aware lint (vue-tsc в стеке нет) — см. task-activities-rust-vue.
        options: { denyWarnings: true, typeAware: false, typeCheck: false },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    css: {
        // В scholar/flex-slider.css остались IE-хаки вида `*height: 0` — lightningcss их отвергает,
        // для современных браузеров они мёртвы, поэтому recover вместо правки копии css.
        lightningcss: { errorRecovery: true },
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue(),
    ]),
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});