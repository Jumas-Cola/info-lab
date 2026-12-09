import '../css/app.scss';
// Иконки: в scss-копии rust-приложения не инлайнятся через @import .css — подключаем в entry.
import 'bootstrap-icons/font/bootstrap-icons.css';
import { createInertiaApp, router } from '@inertiajs/vue3';

// Глобалы, на которые рассчитывают клиентские скрипты активностей: зеркало
// resources/js/bootstrap.js PHP-приложения (p5, hljs, markdown-it, cookies, toastify).
import * as bootstrap from 'bootstrap';
import Cookies from 'js-cookie';
import Toastify from 'toastify';
import hljs from 'highlight.js/lib/core';
import python from 'highlight.js/lib/languages/python';
import markdownit from 'markdown-it';
import { default as tm } from 'markdown-it-texmath';
import katex from 'katex';
import p5 from 'p5';

hljs.registerLanguage('python', python);

Object.assign(window, {
    bootstrap,
    Cookies,
    Toastify,
    hljs,
    markdownit,
    tm,
    katex,
    p5,
});

const pages = import.meta.glob('./pages/**/*.vue');

void createInertiaApp({
    progress: {
        color: '#F53003',
    },
    resolve: (name) => {
        const load = pages[`./pages/${name}.vue`];
        if (!load) {
            throw new Error(`Inertia page not found: ${name}`);
        }

        return load();
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}