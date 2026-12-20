<script setup lang="ts">
import { nextTick, onMounted, type Component } from 'vue';
import { usePage } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';
import PageCard from '../components/page/PageCard.vue';
import TextBlock from '../components/page/blocks/TextBlock.vue';
import ImageBlock from '../components/page/blocks/ImageBlock.vue';
import TestBlock from '../components/page/blocks/TestBlock.vue';
import CodeRunnerBlock from '../components/page/blocks/CodeRunnerBlock.vue';
import UnknownBlock from '../components/page/blocks/UnknownBlock.vue';
import type { PageBlock, PageCardData, PageTag } from '../components/page/types';

interface PageShowProps {
    page: {
        title: string | null;
        description: string | null;
        cover: string | null;
        tags: PageTag[];
        blocks: PageBlock[];
        children: PageCardData[];
    };
}

const props = usePage<PageShowProps>().props;

const blockComponents: Record<string, Component> = {
    text: TextBlock,
    image: ImageBlock,
    test: TestBlock,
    coderunner: CodeRunnerBlock,
};

function blockComponent(type: string): Component {
    return blockComponents[type] ?? UnknownBlock;
}

onMounted(async () => {
    await nextTick();
    // PHP show.blade.php оборачивает каждый code в pre > code.language-python
    // и запускает hljs.highlightAll() после загрузки страницы.
    const codes = Array.from(document.querySelectorAll('code'));
    for (const code of codes) {
        const codeNew = document.createElement('code');
        codeNew.className = 'language-python';
        codeNew.textContent = code.textContent;
        const pre = document.createElement('pre');
        pre.appendChild(codeNew);
        code.parentNode?.replaceChild(pre, code);
    }
    (window as unknown as { hljs?: { highlightAll: () => void } }).hljs?.highlightAll();
});
</script>

<template>
    <AppLayout :title="props.page.title ?? 'Блог'" :description="props.page.description ?? ''">
        <div v-if="props.page.cover" class="cover d-flex" :style="{ backgroundImage: `url(${props.page.cover})` }">
            <div class="overlay d-flex">
                <div class="container d-flex align-items-end">
                    <h1 class="text-white fw-bold mb-2 mb-md-5">{{ props.page.title }}</h1>
                </div>
            </div>
        </div>

        <div class="container mt-4">
            <div class="w-100 me-5">
                <span v-for="tag in props.page.tags" :key="tag.id" class="badge text-bg-primary">
                    {{ tag.name }}
                </span>
                <div class="mt-3 mt-md-5">
                    <component
                        :is="blockComponent(block.type)"
                        v-for="block in props.page.blocks"
                        :key="block.id"
                        :block="block"
                    />
                </div>
            </div>
        </div>

        <div class="container mt-5">
            <div class="row row-cols-1 row-cols-sm-2 row-cols-md-3 g-3 mb-3">
                <PageCard v-for="child in props.page.children" :key="child.url" :card="child" />
            </div>
        </div>
    </AppLayout>
</template>
