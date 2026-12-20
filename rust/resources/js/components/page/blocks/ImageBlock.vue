<script setup lang="ts">
import type { ImageBlockData } from '../types';

defineProps<{
    block: ImageBlockData;
}>();
</script>

<template>
    <div class="pt-6 m-auto d-flex align-items-center justify-content-center">
        <figure>
            <img :src="block.src" :alt="block.alt" />
            <figcaption>{{ block.caption }}</figcaption>
        </figure>
    </div>
</template>
