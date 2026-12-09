<script setup lang="ts">
import { onMounted, ref } from 'vue';
import Cookies from 'js-cookie';

const theme = ref(Cookies.get('theme') ?? 'light');

onMounted(() => {
    document.body.setAttribute('data-bs-theme', theme.value);
});

function setTheme(next: string) {
    theme.value = next;
    Cookies.set('theme', next);
    document.body.setAttribute('data-bs-theme', theme.value);
}
</script>

<template>
    <ul class="navbar-nav flex-row flex-wrap ms-md-auto">
        <li class="nav-item dropdown">
            <button
                class="btn btn-link nav-link py-2 px-0 px-lg-2 dropdown-toggle d-flex align-items-center text-white"
                id="bd-theme"
                type="button"
                aria-expanded="false"
                data-bs-toggle="dropdown"
                data-bs-display="static"
                aria-label="Toggle theme (dark)"
            >
                <i v-show="theme === 'light'" class="bi bi-brightness-high-fill"></i>
                <i v-show="theme === 'dark'" class="bi bi-moon-stars"></i>

                <span class="d-lg-none ms-2" id="bd-theme-text">Toggle theme</span>
            </button>
            <ul class="dropdown-menu dropdown-menu-end" aria-labelledby="bd-theme-text">
                <li>
                    <button
                        type="button"
                        class="dropdown-item d-flex align-items-center"
                        :class="{ active: theme === 'light' }"
                        @click="setTheme('light')"
                    >
                        <i class="bi bi-brightness-high-fill"></i>
                        Light
                        <svg class="bi ms-auto d-none">
                            <use href="#check2"></use>
                        </svg>
                    </button>
                </li>
                <li>
                    <button
                        type="button"
                        class="dropdown-item d-flex align-items-center"
                        :class="{ active: theme === 'dark' }"
                        @click="setTheme('dark')"
                    >
                        <i class="bi bi-moon-stars"></i>
                        Dark
                        <svg class="bi ms-auto d-none">
                            <use href="#check2"></use>
                        </svg>
                    </button>
                </li>
            </ul>
        </li>
    </ul>
</template>