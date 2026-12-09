<script setup lang="ts">
defineProps<{
    status?: number;
    title?: string;
    description?: string;
}>();
</script>

<template>
    <div class="container mt-5">
        <div class="card mt-2">
            <div class="card-body text-center">
                <h1 class="card-title">{{ status ?? 500 }}</h1>
                <p class="text-muted">{{ title ?? 'Ошибка' }}</p>
                <p v-if="description">{{ description }}</p>
                <a href="/" class="btn btn-primary">На главную</a>
            </div>
        </div>
    </div>
</template>