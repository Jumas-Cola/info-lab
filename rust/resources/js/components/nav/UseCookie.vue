<script setup lang="ts">
import { ref } from 'vue';
import Cookies from 'js-cookie';

const useCookieShow = ref(Cookies.get('useCookieShow') !== 'false');

function setUseCookieShow(show: boolean) {
    Cookies.set('useCookieShow', String(show), { expires: 400 });
    useCookieShow.value = show;
}
</script>

<template>
    <div>
        <div
            v-show="useCookieShow"
            class="position-fixed bottom-0 end-0 p-3 w-100 bg-primary fs-5 text-white d-flex justify-content-center"
            style="z-index: 5"
        >
            <div class="d-flex align-items-center">
                Мы используем файлы cookie
                <div role="button" @click="setUseCookieShow(false)">
                    <i class="fas fa-close ms-2"></i>
                </div>
            </div>
        </div>
    </div>
</template>