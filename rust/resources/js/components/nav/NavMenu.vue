<script setup lang="ts">
import { computed } from 'vue';
import { usePage } from '@inertiajs/vue3';
import NavSearch from './NavSearch.vue';
import ThemeSwitch from './ThemeSwitch.vue';

const page = usePage();

const logo = computed(() => (page.props.logo as string) ?? '');
const links = computed(
    () => (page.props.links as { title: string; url: string }[]) ?? [],
);

const current = computed(() => {
    try {
        return new URL(page.url, window.location.origin).pathname;
    } catch {
        return page.url;
    }
});

const isHome = computed(() => current.value === '/');
const isLabs = computed(() => current.value === '/pages/laboratornye');
const isActivity = computed(() => current.value.startsWith('/activity/'));
const isArticles = computed(() => current.value === '/pages');
</script>

<template>
    <nav class="main-nav navbar navbar-expand-lg">
        <div class="container-fluid">
            <!-- ***** Logo Start ***** -->
            <a class="navbar-brand" href="/">
                <span class="text-white fs-1 fw-bold">{{ logo }}</span>
            </a>
            <!-- ***** Logo End ***** -->
            <!-- ***** Serach Start ***** -->
            <div class="search-input">
                <NavSearch />
            </div>
            <!-- ***** Serach Start ***** -->
            <button
                class="navbar-toggler collapsed"
                type="button"
                data-bs-toggle="collapse"
                data-bs-target="#navbarSupportedContent"
                aria-controls="navbarSupportedContent"
                aria-expanded="false"
                aria-label="Toggle navigation"
            >
                <span class="navbar-toggler-icon"></span>
            </button>
            <div class="navbar-collapse collapse ms-auto" id="navbarSupportedContent">
                <ul class="navbar-nav ms-auto mb-2 mb-lg-0">
                    <li class="nav-item">
                        <a
                            href="/"
                            class="text-white nav-link"
                            :class="{ active: isHome }"
                            >Главная</a
                        >
                    </li>
                    <li class="nav-item">
                        <a class="text-white nav-link" href="/pages/laboratornye"
                            >Лабораторные работы</a
                        >
                    </li>
                    <li class="nav-item dropdown">
                        <a
                            class="text-white nav-link dropdown-toggle"
                            :class="{ active: isActivity }"
                            href="#"
                            role="button"
                            data-bs-toggle="dropdown"
                            aria-expanded="false"
                        >
                            Активности
                        </a>
                        <ul class="dropdown-menu">
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/base-convert"
                                    >Перевод системы счисления</a
                                >
                            </li>
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/turing-machine"
                                    >Машина Тьюринга</a
                                >
                            </li>
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/normal-algo"
                                    >Нормальные алгоритмы</a
                                >
                            </li>
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/game-of-life"
                                    >Игра "Жизнь"</a
                                >
                            </li>
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/brython-interpreter"
                                    >Интерпретатор Python</a
                                >
                            </li>
                            <li class="dropdown-item">
                                <a
                                    class="d-block w-100 h-100 text-dark"
                                    href="/activity/logic-circuit"
                                    >Логические схемы</a
                                >
                            </li>
                        </ul>
                    </li>
                    <li class="nav-item">
                        <a
                            href="/pages"
                            class="text-white nav-link"
                            :class="{ active: isArticles }"
                            >Статьи</a
                        >
                    </li>
                    <li v-for="link in links" :key="link.url" class="nav-item">
                        <a class="text-white nav-link" :href="link.url">{{
                            link.title
                        }}</a>
                    </li>
                    <ThemeSwitch />
                </ul>
            </div>
        </div>
    </nav>
</template>