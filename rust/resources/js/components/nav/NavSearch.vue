<script setup lang="ts">
import { ref, watch } from 'vue';

const query = ref('');
const results = ref<{ title: string; url: string }[]>([]);

// x-model.throttle.500ms из Alpine: debouncing ввода.
let timer: ReturnType<typeof setTimeout> | undefined;
watch(query, (value) => {
    clearTimeout(timer);
    timer = setTimeout(() => handle(value), 500);
});

async function handle(value: string) {
    if (value.length >= 3) {
        const response = await fetch(`/search?query=${encodeURIComponent(value)}`);
        const data: { title: string; url: string }[] = await response.json();
        results.value =
            data.length > 0 ? data : [{ title: 'Ничего не найдено', url: '#' }];
    } else {
        results.value = [];
    }
}
</script>

<template>
    <form id="search" action="#">
        <input v-model="query" type="text" placeholder="Поиск" id="searchText" />
        <i class="fa fa-search"></i>
        <div v-show="results.length > 0" class="dropdown">
            <ul id="searchResults" class="dropdown-menu show">
                <li v-for="result in results" :key="result.title">
                    <a class="dropdown-item" :href="result.url">{{
                        result.title
                    }}</a>
                </li>
            </ul>
        </div>
    </form>
</template>