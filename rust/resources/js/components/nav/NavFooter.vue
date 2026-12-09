<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

const page = usePage();
const footerText = computed(() => (page.props.footerText as string) ?? '');
</script>

<template>
    <footer class="pt-5">
        <div class="container">
            <div class="col-lg-12" v-html="footerText"></div>
        </div>

        <p class="text-center">© {{ new Date().getFullYear() }}</p>
    </footer>
</template>