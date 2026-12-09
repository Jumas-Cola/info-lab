<script setup lang="ts">
import { ref } from 'vue';
import AiChat from '../page/AiChat.vue';

const formAiShow = ref(false);
</script>

<template>
    <div>
        <button
            @click="formAiShow = !formAiShow"
            type="button"
            class="btn btn-primary rounded-circle btn-lg"
            id="btnAiChat"
        >
            <i class="fas fa-comment"></i>
        </button>

        <div v-show="formAiShow" class="chat-popup bg-body-tertiary p-3 rounded shadow">
            <AiChat />
        </div>
    </div>
</template>