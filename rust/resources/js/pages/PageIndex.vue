<script setup lang="ts">
import { computed } from 'vue';
import { router, usePage } from '@inertiajs/vue3';
import AppLayout from '../layouts/AppLayout.vue';
import PageCard from '../components/page/PageCard.vue';
import TagsCloud from '../components/page/TagsCloud.vue';
import type { PageCardData, PageTag } from '../components/page/types';

interface Pagination {
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
}

interface PageIndexProps {
    pages: PageCardData[];
    tagsCloud: PageTag[];
    selectedTags: string[];
    pagination: Pagination;
}

const props = usePage<PageIndexProps>().props;

function currentUrl(): URL {
    return new URL(window.location.href);
}

function tagsUrl(tags: string[]): string {
    const url = currentUrl();
    url.searchParams.delete('tags[]');
    for (const tag of tags) {
        url.searchParams.append('tags[]', tag);
    }
    return `${url.pathname}${url.search}`;
}

function pageUrl(page: number): string {
    const url = currentUrl();
    url.searchParams.set('page', String(page));
    return `${url.pathname}${url.search}`;
}

function selectTag(tag: string): void {
    const selected = [...new Set([...props.selectedTags, tag])];
    router.visit(tagsUrl(selected));
}

function removeTag(tag: string): void {
    router.visit(tagsUrl(props.selectedTags.filter((selected) => selected !== tag)));
}

function removeAllTags(): void {
    router.visit(tagsUrl([]));
}

interface PageLink {
    label: string;
    href?: string;
    active: boolean;
    disabled: boolean;
}

const links = computed<PageLink[]>(() => {
    const { current_page: current, last_page: last } = props.pagination;
    const result: PageLink[] = [];
    result.push({
        label: '&laquo; Previous',
        href: current > 1 ? pageUrl(current - 1) : undefined,
        active: false,
        disabled: current <= 1,
    });
    for (let page = 1; page <= last; page += 1) {
        result.push({
            label: String(page),
            href: page === current ? undefined : pageUrl(page),
            active: page === current,
            disabled: false,
        });
    }
    result.push({
        label: 'Next &raquo;',
        href: current < last ? pageUrl(current + 1) : undefined,
        active: false,
        disabled: current >= last,
    });
    return result;
});
</script>

<template>
    <AppLayout title="Блог" description="Блог сайта ИНФОЛАБ">
        <div class="container mt-5">
            <TagsCloud
                :tags="props.tagsCloud"
                :selected="props.selectedTags"
                @select="selectTag"
                @remove="removeTag"
                @remove-all="removeAllTags"
            />

            <div class="row row-cols-1 row-cols-sm-2 row-cols-md-3 g-3 mb-3">
                <PageCard v-for="page in props.pages" :key="page.url" :card="page" />
            </div>

            <nav v-if="props.pagination.last_page > 1" aria-label="Page navigation">
                <ul class="pagination">
                    <li
                        v-for="(link, index) in links"
                        :key="index"
                        class="page-item"
                        :class="{ active: link.active, disabled: link.disabled }"
                    >
                        <a v-if="link.href" class="page-link" :href="link.href" v-html="link.label"></a>
                        <span v-else class="page-link" v-html="link.label"></span>
                    </li>
                </ul>
            </nav>
        </div>
    </AppLayout>
</template>
