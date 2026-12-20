<script setup lang="ts">
import placeholder from '../../../images/placeholder-02.jpg';
import type { PageCardData } from './types';

defineProps<{
    card: PageCardData;
}>();
</script>

<template>
    <div class="col">
        <a class="w-100" :href="card.url" type="button">
            <div class="card shadow-sm">
                <img class="card-img-top" width="100%" height="225" :src="card.image || placeholder" />
                <div class="card-body">
                    <p class="fs-4">{{ card.title }}</p>
                    <p class="card-text">{{ card.excerpt }}</p>
                    <div class="d-flex justify-content-between align-items-center">
                        <div class="btn-group"></div>
                        <small class="text-body-secondary">{{ card.date }}</small>
                    </div>
                </div>
            </div>
        </a>
    </div>
</template>
