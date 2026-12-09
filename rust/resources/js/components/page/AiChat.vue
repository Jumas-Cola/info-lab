<script setup lang="ts">
import { onMounted, ref } from 'vue';
import markdownit from 'markdown-it';
import { default as tm } from 'markdown-it-texmath';
import katex from 'katex';
import Toastify from 'toastify';
// @ts-expect-error — JS-модуль без типов (порт resources/js/api/ai-teacher.js).
import AiTeacherApi from '../../api/ai-teacher.js';
import teacherAvatar from '../../../images/service-03.png';
import userAvatar from '../../../images/placeholder.jpg';

const AI_CHAT_URL = '/activity/ai-teacher/chat';

interface ChatMessage {
    text: string;
    date: string;
    isTeacher: boolean;
}

const INIT_CHAT_MESSAGES: ChatMessage[] = [
    {
        text: 'Привет, ты можешь задать мне любой вопрос по информатике, и я постараюсь на него ответить.',
        date: '2022-01-01 12:00:00',
        isTeacher: true,
    },
];

const message = ref('');
const loading = ref(false);
const chatMessages = ref<ChatMessage[]>([]);
const renderedChatMessages = ref<ChatMessage[]>([]);
const scrollArea = ref<HTMLElement | null>(null);
const textArea = ref<HTMLTextAreaElement | null>(null);

let aiClient: { send: (messages: ChatMessage[]) => Promise<{ data: { text: string } }> } | null =
    null;

function stripTags(html: string) {
    const div = document.createElement('div');
    div.innerHTML = html;
    return div.textContent || div.innerText || '';
}

function resetContext() {
    chatMessages.value = [...INIT_CHAT_MESSAGES];
    renderedChatMessages.value = [...INIT_CHAT_MESSAGES];
}

function markdown() {
    return markdownit({
        html: true,
        highlight(str: string, lang: string) {
            if (lang && window.hljs?.getLanguage(lang)) {
                try {
                    return (
                        '<pre><code class="hljs">' +
                        window.hljs
                            .highlight(str, { language: lang, ignoreIllegals: true })
                            .value +
                        '</code></pre>'
                    );
                } catch {
                    // как в исходном Alpine-коде: падаем в экранированный вывод ниже
                }
            }

            return (
                '<pre><code class="hljs">' +
                window.markdownit.utils.escapeHtml(str) +
                '</code></pre>'
            );
        },
    }).use(tm, {
        engine: katex,
        delimiters: 'dollars',
        katexOptions: {
            macros: {
                '\\RR': '\\mathbb{R}',
            },
        },
    });
}

function send() {
    message.value = `${message.value}`.trim();
    const md = markdown();

    if (!loading.value && (message.value?.length ?? 0) > 0) {
        const messageObj: ChatMessage = {
            text: stripTags(message.value),
            date: new Date().toLocaleString(),
            isTeacher: false,
        };
        chatMessages.value.push(messageObj);
        messageObj.text = messageObj.text.replaceAll('\n', '<br>');
        renderedChatMessages.value.push(messageObj);
        scrollArea.value?.scrollTo(0, scrollArea.value.scrollHeight);

        loading.value = true;
        aiClient
            ?.send(chatMessages.value)
            .then((res) => {
                chatMessages.value.push({
                    text: res?.data.text,
                    date: new Date().toLocaleString(),
                    isTeacher: true,
                });
                renderedChatMessages.value.push({
                    text: md.render(res?.data.text).replaceAll('\n', '<br>'),
                    date: new Date().toLocaleString(),
                    isTeacher: true,
                });
            })
            .catch((err: { response?: { status?: number } }) => {
                if (err?.response?.status === 429) {
                    Toastify.error(
                        'Слишком много запросов',
                        'Пожалуйста, попробуйте через минуту',
                    );
                }
            })
            .finally(() => {
                scrollArea.value?.scrollTo(0, scrollArea.value.scrollHeight);
                loading.value = false;
                setTimeout(() => {
                    textArea.value?.focus({ focusVisible: true });
                }, 100);
            });

        message.value = '';
    }
}

onMounted(() => {
    aiClient = new AiTeacherApi(AI_CHAT_URL);
    resetContext();
});
</script>

<template>
    <div>
        <div>
            <div class="card-body">
                <div ref="scrollArea" id="scrollArea" class="overflow-auto" style="height: 400px">
                    <div v-for="(msg, index) in renderedChatMessages" :key="index">
                        <div v-if="msg.isTeacher" class="d-flex flex-row justify-content-start mb-4">
                            <img
                                class="bg-primary rounded-circle h-100 p-1"
                                :src="teacherAvatar"
                                alt="avatar 1"
                                style="width: 45px"
                            />
                            <div
                                class="p-3 ms-3"
                                style="
                                    border-radius: 15px;
                                    max-width: 75%;
                                    background-color: rgba(57, 192, 237, 0.2);
                                "
                            >
                                <p class="small mb-0" v-html="msg.text"></p>
                            </div>
                        </div>

                        <div v-else class="d-flex flex-row justify-content-end mb-4">
                            <div
                                class="p-3 me-3 border bg-body-tertiary"
                                style="border-radius: 15px; max-width: 75%"
                            >
                                <p class="small mb-0" style="white-space: pre" v-html="msg.text"></p>
                            </div>
                            <img
                                class="rounded-circle h-100"
                                :src="userAvatar"
                                alt="avatar 1"
                                style="width: 45px"
                            />
                        </div>
                    </div>
                </div>

                <div class="d-flex justify-content-center align-items-center mt-3">
                    <div v-show="loading" class="spinner-border text-primary" role="status">
                        <span class="visually-hidden">Loading...</span>
                    </div>
                </div>

                <div class="form-outline d-flex mt-3">
                    <textarea
                        ref="textArea"
                        v-model="message"
                        autofocus
                        maxlength="1000"
                        @keyup.shift.enter="send"
                        class="form-control bg-body-tertiary border-1"
                        id="promptTextArea"
                        rows="4"
                        :disabled="loading"
                    ></textarea>
                    <div class="d-flex justify-content-center align-items-center">
                        <div>
                            <div>
                                <button
                                    title="Отправить сообщение"
                                    class="btn btn-primary rounded-circle ms-2"
                                    type="button"
                                    @click="send"
                                    :disabled="loading"
                                >
                                    <i class="bi bi-send"></i>
                                </button>
                            </div>
                            <div class="mt-1">
                                <button
                                    title="Сбросить контекст"
                                    class="btn btn-secondary rounded-circle ms-2"
                                    type="button"
                                    @click="resetContext"
                                    :disabled="loading"
                                >
                                    <i class="bi bi-arrow-clockwise"></i>
                                </button>
                            </div>
                        </div>
                    </div>
                </div>

                <label class="mt-1 text-muted" for="promptTextArea">
                    Отправить Shift + Enter
                </label>
            </div>
        </div>
    </div>
</template>