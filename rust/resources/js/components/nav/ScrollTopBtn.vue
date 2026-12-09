<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';

const visible = ref(false);

function checkScrollPosition() {
    visible.value = document.documentElement.scrollTop >= 992;
}

onMounted(() => window.addEventListener('scroll', checkScrollPosition));
onUnmounted(() => window.removeEventListener('scroll', checkScrollPosition));
</script>

<template>
    <button
        v-show="visible"
        @click="window.scrollTo({ top: 0, behavior: 'smooth' })"
        type="button"
        class="btn btn-primary rounded-circle btn-lg"
        id="btnScrollToTop"
    >
        <i class="fas fa-arrow-up"></i>
    </button>
</template>