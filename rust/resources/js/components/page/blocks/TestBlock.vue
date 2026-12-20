<script setup lang="ts">
import { computed, ref } from 'vue';
import axios from 'axios';
import type { TestBlockData } from '../types';

const props = defineProps<{
    block: TestBlockData;
}>();

interface TestStats {
    correct: number;
    incorrect: number;
    correctPercentage: number;
    incorrectPercentage: number;
}

const answers = ref<Record<number, number[]>>({});
const errors = ref<Record<number, string | undefined>>({});
const results = ref<Record<number, boolean>>({});
const stats = ref<TestStats | null>(null);

for (const question of props.block.questions) {
    answers.value[question.id] = [];
}

const allAnswered = computed(
    () =>
        props.block.questions.length > 0 &&
        props.block.questions.every((question) => (answers.value[question.id]?.length ?? 0) > 0),
);

function setAnswer(questionId: number, answerId: number, type: 'radio' | 'checkbox'): void {
    errors.value[questionId] = undefined;
    const current = answers.value[questionId] ?? [];

    if (type === 'radio') {
        answers.value[questionId] = [answerId];
    } else if (current.includes(answerId)) {
        answers.value[questionId] = current.filter((id) => id !== answerId);
    } else {
        answers.value[questionId] = [...current, answerId];
    }
}

async function checkAnswers(): Promise<void> {
    errors.value = {};
    for (const question of props.block.questions) {
        if ((answers.value[question.id]?.length ?? 0) === 0) {
            errors.value[question.id] = 'Вы не выбрали ни одного ответа';
            return;
        }
    }

    const response = await axios.post('/test-check', {
        test_id: props.block.id,
        answers: answers.value,
    });
    results.value = response.data.results;
    stats.value = response.data.stats;
}
</script>

<template>
    <div class="prose">
        <div class="fs-3">{{ block.title }}</div>
        <ul class="list-group list-group-numbered">
            <li v-for="question in block.questions" :key="question.id" class="list-group-item">
                <div class="w-75 d-inline-flex align-items-center justify-content-between mb-2">
                    <div>
                        <div v-if="question.question !== null" v-html="question.question"></div>
                        <img
                            v-if="question.question_image !== null"
                            :src="question.question_image"
                            alt=""
                            class="border border-1"
                            style="max-width: 350px"
                        />
                    </div>
                    <div>
                        <div
                            v-show="results[question.id] === false"
                            class="d-flex bg-danger text-white rounded-pill p-2"
                        >
                            <i class="bi bi-x-octagon me-1"></i> Неправильно
                        </div>
                        <div
                            v-show="results[question.id] === true"
                            class="d-flex bg-success text-white rounded-pill p-2"
                        >
                            <i class="bi bi-check-circle me-1"></i> Правильно
                        </div>
                    </div>
                </div>
                <div v-show="errors[question.id] !== undefined" class="alert alert-danger mt-2" role="alert">
                    {{ errors[question.id] }}
                </div>
                <div v-for="answer in question.answers" :key="answer.id" class="form-check">
                    <input
                        v-if="!question.multiple_choice"
                        class="form-check-input border border-1 border-primary"
                        type="radio"
                        :value="answer.id"
                        :name="`answer-${block.id}-${question.id}`"
                        :id="`check-${answer.id}`"
                        @input="setAnswer(question.id, answer.id, 'radio')"
                    />
                    <input
                        v-else
                        class="form-check-input border border-1 border-primary"
                        type="checkbox"
                        :value="answer.id"
                        :name="`answer-${block.id}-${question.id}`"
                        :id="`check-${answer.id}`"
                        @input="setAnswer(question.id, answer.id, 'checkbox')"
                    />
                    <label class="form-check-label" :for="`check-${answer.id}`">{{ answer.answer }}</label>
                    <img
                        v-if="answer.answer_image !== null"
                        :src="answer.answer_image"
                        alt=""
                        class="border border-1"
                        style="max-width: 350px"
                    />
                </div>
            </li>
        </ul>
        <div v-show="allAnswered" class="form-group">
            <button class="btn btn-lg btn-primary" type="button" @click="checkAnswers">Проверить</button>
            <div v-show="stats" class="fs-4">
                <span class="text-success"> <span>{{ stats?.correctPercentage }}</span>% правильно </span>
                /
                <span class="text-danger"> <span>{{ stats?.incorrectPercentage }}</span>% неправильно </span>
            </div>
        </div>
    </div>
</template>
