<script setup lang="ts">
import type { PageTag } from './types';

defineProps<{
    tags: PageTag[];
    selected: string[];
}>();

const emit = defineEmits<{
    select: [tag: string];
    remove: [tag: string];
    removeAll: [];
}>();
</script>

<template>
    <div class="mt-5">
        <div class="card">
            <div class="card-body">
                <div v-show="tags.length > 0">
                    <div class="fs-5">Облако тегов</div>
                    <div class="mb-2">
                        <span
                            v-for="tag in tags"
                            :key="tag.id"
                            role="button"
                            class="badge rounded-pill text-bg-primary m-1 p-2"
                            @click="emit('select', tag.name)"
                        >
                            {{ tag.name }}
                        </span>
                    </div>
                </div>
                <div v-show="selected.length > 0" class="mt-2">
                    <div class="fs-5">
                        Выбранные теги
                        <i role="button" class="close white-text fas fa-times" @click="emit('removeAll')"></i>
                    </div>
                    <span
                        v-for="tag in selected"
                        :key="tag"
                        role="button"
                        class="badge rounded-pill text-bg-primary me-1 p-2"
                        @click="emit('remove', tag)"
                    >
                        {{ tag }}
                        <i role="button" class="close white-text fas fa-times"></i>
                    </span>
                </div>
            </div>
        </div>
    </div>
</template>
