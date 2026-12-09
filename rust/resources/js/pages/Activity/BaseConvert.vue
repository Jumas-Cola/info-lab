<script setup lang="ts">
// Порт resources/views/base-convert.blade.php: Alpine-компоненты toDecBase и baseSwitch.
// В одной SFC с префиксами dec*/sw*, чтобы не плодить файлы на два независимых блока.
import { onMounted, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';

const divmod = (x: number, y: number) => [Math.floor(x / y), x % y] as const;

// --- Блок 1: перевод в десятичную систему (toDecBase) ---
const decNum = ref(1000);
const decBase = ref(2);
const decRes = ref('');
const decResArr = ref<unknown[]>([]);

function decChangeBase() {
    if (decBase.value <= 1) {
        return;
    }
    decRes.value = '';
    let num = `${decNum.value}`;
    let sum = 0;

    for (let i = 0; i < num.length; i++) {
        const item = num[num.length - 1 - i];

        if (i != 0) {
            decRes.value = `${item} &#8226; ${decBase.value}<sup>${i}</sup> + ` + decRes.value;
        } else {
            decRes.value = `${item} &#8226; ${decBase.value}<sup>${i}</sup>` + decRes.value;
        }

        sum += +item * decBase.value ** i;
    }

    decRes.value = decRes.value + ` = ${sum}`;
}

// --- Блок 2: перевод в другую систему (baseSwitch) ---
const swNum = ref(8);
const swBase = ref(2);
const swCurrentBase = ref(2);
const swRes = ref('');
const swResArr = ref<{ num: number; minus: number; ost: number }[]>([]);

const transNums: Record<number, string> = {
    10: 'A', 11: 'B', 12: 'C', 13: 'D', 14: 'E', 15: 'F', 16: 'G', 17: 'H', 19: 'J', 18: 'I',
    20: 'K', 21: 'L', 22: 'M', 23: 'N', 24: 'O', 25: 'P', 26: 'Q', 27: 'R', 28: 'S', 29: 'T',
    30: 'U', 31: 'V', 32: 'W', 33: 'X', 34: 'Y', 35: 'Z',
};

function numToChar(num: number): string | number {
    if (num < 10 || transNums[num] == undefined) {
        return num;
    }
    return transNums[num];
}

function swChangeBase() {
    if (swBase.value <= 1) {
        return;
    }
    swCurrentBase.value = swBase.value;
    swResArr.value = [];
    swRes.value = '';
    let num = +swNum.value;
    while (num > swBase.value) {
        const divmodArr = divmod(num, swBase.value);
        const ost = divmodArr[1];
        swResArr.value.push({
            num: num,
            minus: divmodArr[0] * swBase.value,
            ost: ost,
        });
        swRes.value = numToChar(ost) + swRes.value;
        num = divmodArr[0];
    }

    swResArr.value.push({
        num: num,
        minus: 0,
        ost: num % swBase.value,
    });
    swRes.value = numToChar(num % swBase.value) + swRes.value;
    if (num >= swBase.value) {
        swResArr.value.push({
            num: num,
            minus: 0,
            ost: 1,
        });
        swRes.value = '1' + swRes.value;
    }
}

onMounted(() => {
    // Alpine init() на обоих компонентах.
    decChangeBase();
    swChangeBase();
});
</script>

<template>
    <AppLayout title="Перевод системы счисления">
        <div class="container mt-3">
            <div class="card mt-2">
                <div class="card-body">
                    <h5 class="card-title">Перевод числа в десятичную систему счисления</h5>
                    <div class="container">
                        <div class="row">
                            <div class="col-3">
                                <div class="mb-3">
                                    <label for="inputNum" class="form-label">Введите число</label>
                                    <input type="number" class="form-control border-1" id="inputNum"
                                           v-model="decNum">
                                </div>
                                <div class="mb-3">
                                    <label for="inputBase" class="form-label">Введите начальное основание</label>
                                    <input type="number" class="form-control border-1" id="inputBase"
                                           v-model="decBase">
                                </div>
                                <button class="btn btn-primary btn-sm mt-2" type="button"
                                        @click="decChangeBase">Перевести
                                </button>
                                <div v-show="decResArr.length > 0" class="mt-3">
                                    <label for="inputRes" class="form-label">Ответ</label>
                                    <input type="number" class="form-control" id="inputRes"
                                           v-model="decRes">
                                    <div class="form-text">Остатки в обратном порядке</div>
                                </div>
                            </div>
                            <div class="offset-2 col">
                                <div id="resultBaseSwitch" class="fs-3" v-html="decRes">
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>

            <div class="card mt-2">
                <div class="card-body">
                    <h5 class="card-title">Перевод числа в другую систему счисления</h5>
                    <div class="container">
                        <div class="row">
                            <div class="col-3">
                                <div class="mb-3">
                                    <label for="inputNum" class="form-label">Введите число</label>
                                    <input type="number" class="form-control border-1" id="inputNum"
                                           v-model="swNum">
                                </div>
                                <div class="mb-3">
                                    <label for="inputBase" class="form-label">Введите основание</label>
                                    <input type="number" class="form-control border-1" id="inputBase"
                                           v-model="swBase">
                                </div>
                                <button class="btn btn-primary btn-sm mt-2" type="button"
                                        @click="swChangeBase">Перевести
                                </button>
                                <div v-show="swResArr.length > 0" class="mt-3">
                                    <label for="inputRes" class="form-label">Ответ</label>
                                    <input type="text" class="form-control" id="inputRes"
                                           v-model="swRes">
                                    <div class="form-text">Остатки в обратном порядке</div>
                                </div>
                            </div>
                            <div class="offset-2 col">
                                <div id="resultBaseSwitch" class="position-relative"
                                     :style="`display: block;height: ${swResArr.length*44}px;`">
                                    <template v-for="(step, n) in swResArr">
                                        <div>
                                            <div class="base-solution" :id="`step${n}`"
                                                 :style="`left:${50 + 50*n}px; top:${31*n}px;`">{{ step.num }}
                                            </div>
                                            <div class="base-solution"
                                                 :style="`left:${102 + 50*n}px; top:${31*n}px;border-left:1px solid black;border-bottom:1px solid black;`">
                                                {{ swCurrentBase }}
                                            </div>
                                            <div class="base-solution" :id="`minus${n}`"
                                                 :style="`left:${50 + 50*n}px; top:${31 + 31*n}px;`">{{ step.minus }}
                                            </div>
                                            <div class="base-solution"
                                                 :style="`left:${50 + 50*n}px; top:${62 + 31*n}px;color:green;font-weight:bold;font-size:26px;text-align:right; width:22px;text-align:center;`">
                                                <span class="ost">{{ step.ost }}</span>
                                            </div>
                                        </div>
                                    </template>
                                    <div v-show="swResArr.length > 0">
                                        <div class="base-solution" :id="`step${swResArr.length}`"
                                             :style="`left:${50 + 50*swResArr.length}px; top:${31*swResArr.length}px;`">
                                            0
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>

<style>
    .base-solution {
        position: absolute;
        padding: 2px 15px;
    }

    .ost {
        border: 1px solid green;
        padding: 0 5px 0 5px;
        margin-left: -5px;
        border-radius: 15px;
        -moz-border-radius: 15px;
        -webkit-border-radius: 15px;
        white-space: nowrap;
    }
</style>