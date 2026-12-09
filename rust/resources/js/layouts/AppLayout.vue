<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import NavHeader from '../components/nav/NavHeader.vue';
import NavFooter from '../components/nav/NavFooter.vue';
import ScrollTopBtn from '../components/nav/ScrollTopBtn.vue';
import AiChatBtn from '../components/nav/AiChatBtn.vue';
import UseCookieBanner from '../components/nav/UseCookie.vue';

defineProps<{
    title?: string;
    description?: string;
}>();
</script>

<template>
    <Head :title="title">
        <meta name="description" :content="description ?? title ?? ''" />
        <meta name="viewport" content="width=device-width, initial-scale=1, shrink-to-fit=no" />
        <link rel="apple-touch-icon" sizes="180x180" href="/apple-touch-icon.png" />
        <link rel="icon" type="image/png" sizes="120x120" href="/favicon-120x120.png" />
        <link rel="icon" type="image/png" sizes="32x32" href="/favicon-32x32.png" />
        <link rel="icon" type="image/png" sizes="16x16" href="/favicon-16x16.png" />
        <link rel="icon" type="image/x-icon" href="/favicon.ico" />
        <link rel="manifest" href="/site.webmanifest" />
    </Head>

    <NavHeader />

    <div class="page-main-content">
        <slot />
    </div>

    <ScrollTopBtn />
    <AiChatBtn />
    <UseCookieBanner />
    <NavFooter />
</template>