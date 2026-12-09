<script setup lang="ts">
// Порт resources/views/normal-algo.blade.php: класс NA один-в-один,
// глобальные DOM-переменные output/result/timeInterval заменены на внедряемые элементы.
import { onMounted, ref } from 'vue';
import AppLayout from '../../layouts/AppLayout.vue';

class NA {
    output: HTMLTextAreaElement;
    result: HTMLHeadingElement;
    counter: number;
    tape: string;
    stop: boolean;
    timeout: number;
    programList: string[][];

    constructor(output: HTMLTextAreaElement, result: HTMLHeadingElement, timeout: number) {
        this.output = output;
        this.result = result;
        this.counter = 1;
        this.tape = '';
        this.stop = true;
        this.timeout = timeout;
        this.programList = [];
    }

    stopSwitch() {
        this.stop = !this.stop;
    }

    printState() {
        this.output.value += this.counter + '. ' + this.tape + '\n';
        this.counter++;
        this.output.scrollTop = this.output.scrollHeight;
    }

    printToOutput(outStr: string) {
        this.output.value += outStr + '\n';
        this.output.scrollTop = this.output.scrollHeight;
    }

    runProgram() {
        if (this.stop) {
            return;
        }
        if (this.tape.length == 0) {
            this.result.innerText = 'Tape is empty';
            this.stop = true;
            return;
        }
        this.printState();
        let match_instr = false;
        for (var instr of this.programList) {
            let [from_instr, to_instr] = instr;
            if (this.tape.includes(from_instr)) {
                this.printToOutput(' '.repeat(('' + this.counter).length) + '  ' +
                    from_instr + ' -> ' + to_instr);
                if (from_instr == '') {
                    this.tape = to_instr.replace('.', '') + this.tape;
                } else {
                    this.tape = this.tape.replace(from_instr, to_instr.replace('.', ''));
                }
                if (to_instr[0] == '.') {
                    this.printState();
                    this.result.innerText = this.tape;
                    this.stop = true;
                    return;
                }
                match_instr = true;
                break
            }
        }
        if (!match_instr) {
            this.result.innerText = 'Infinite loop';
            this.stop = true;
            return;
        }
        setTimeout(this.runProgram.bind(this), this.timeout);
    }

    execute(tape: string, program: string) {
        this.counter = 1;
        this.tape = '';
        this.stop = false;

        this.output.value = '';
        this.result.innerText = '';
        this.tape = tape.replace(/^0+|0+$/g, '');
        var programList: string[][] = [];
        for (var l of program.split('\n')) {
            if (l.length > 0) {
                programList.push(l.replace(/\s/g, '').split('->'));
            }
        }
        this.programList = programList;
        console.log(programList);
        this.runProgram();
    }
}

const tape = ref('111*1111');
const program = ref(`
1*1 -> *
*1  -> b
*   -> .1
b1  -> b
b   -> .1
        `);
const timeInterval = ref('400');
const outputEl = ref<HTMLTextAreaElement | null>(null);
const resultEl = ref<HTMLHeadingElement | null>(null);

let na: NA | null = null;

onMounted(() => {
    na = new NA(
        outputEl.value as HTMLTextAreaElement,
        resultEl.value as HTMLHeadingElement,
        parseInt(timeInterval.value),
    );
});

function run() {
    if (na?.stop) {
        na.execute(tape.value, program.value);
    }
}

function stop() {
    na?.stopSwitch();
}

function onIntervalChange() {
    if (na) {
        na.timeout = parseInt(timeInterval.value);
    }
}
</script>

<template>
    <AppLayout title="Нормальные алгоритмы">
        <div class="container mt-3">
            <div class="card mt-2">
                <div class="card-body">
                    <h5 class="card-title text-center">Нормальные алгоритмы</h5>

                    <p>
                        <span class="fw-bold">Нормальные алгоритмы Маркова</span> — это математическая модель вычислений,
                        разработанная советским математиком Андреем Андреевичем Марковым в 1950-х годах. Они представляют
                        собой один из формальных методов для определения алгоритмов. Основная идея заключается в применении
                        последовательности подстановочных правил для преобразования строк символов.
                        Принципы работы нормального алгоритма Маркова:
                    </p>

                    <ul>
                        <li>
                            <span class="fw-bold">Строка данных</span> — это последовательность символов из некоторого
                            алфавита.
                        </li>
                        <li>
                            <span class="fw-bold">Правила подстановки</span> задают, как изменять строку. Они состоят из двух
                            частей: слева — подстрока,
                            которую
                            нужно найти, справа — подстрока, на которую нужно заменить найденную.
                        </li>
                        <li>
                            <span class="fw-bold">Последовательное применение правил</span>: алгоритм идет по строке слева
                            направо и проверяет, можно ли
                            применить одно из правил. Если можно — применяется первое подходящее правило.
                        </li>
                        <li>
                            <span class="fw-bold">Конечное условие</span>: некоторые правила могут быть помечены как
                            конечные, и
                            если такое правило
                            применяется,
                            алгоритм завершает работу.
                        </li>
                        <li>
                            <span class="fw-bold">Однозначность и детерминированность</span>: правила применяются в строгом
                            порядке, и как только одно
                            правило
                            успешно применяется, остальные правила на текущем шаге игнорируются.
                        </li>
                    </ul>

                    <div class="row justify-content-center mt-2">
                        <label class="col-8" for="tape">Tape:</label>
                        <input class="col-8" type="text" id="tape" v-model="tape">
                        <label class="col-8 mt-2" for="program">Program:</label>
                        <textarea class="col-8" id="program" name="program" cols="30" rows="10"
                                  v-model="program"></textarea>

                        <div class="col-8 d-flex mt-2">
                            <button class="btn btn-success w-25" id="runBtn" type="button" @click="run">Пуск</button>
                            <button class="btn btn-danger w-25 ms-1" id="stopBtn" type="button"
                                    @click="stop">Стоп
                            </button>
                            <div class="d-flex ms-1">
                                <label for="timeInterval">Скорость:</label>
                                <select class="form-select form-select-sm ms-1" name="timeInterval" id="timeInterval"
                                        aria-label="Скорость" v-model="timeInterval" @change="onIntervalChange">
                                    <option value="0">0s</option>
                                    <option value="400" selected>0.4s</option>
                                    <option value="600">0.6s</option>
                                    <option value="800">0.8s</option>
                                    <option value="1000">1s</option>
                                </select>
                            </div>
                        </div>

                        <label class="col-8 mt-3" for="output">Output:</label>
                        <textarea class="col-8" id="output" name="output" cols="30" rows="10" ref="outputEl"></textarea>
                        <label class="col-8 mt-2" for="result">Result:</label>
                        <h4 class="col-8" id="result" ref="resultEl"></h4>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>