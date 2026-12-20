<script setup lang="ts">
import { computed } from 'vue';
import type { TextBlockData } from '../types';

const props = defineProps<{
    block: TextBlockData;
}>();

function escapeHtml(value: string): string {
    return value
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#039;');
}

// Blade: <div class="prose"><h2>{{ title }}</h2>{!! text !!}</div>.
// v-html на корневом элементе не добавляет лишний wrapper вокруг текста блока.
const html = computed(() => `<h2>${escapeHtml(props.block.title)}</h2>${props.block.text}`);
</script>

<template>
    <div class="prose" v-html="html"></div>
</template>
