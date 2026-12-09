<script setup lang="ts">
// Порт resources/views/brython-interpreter.blade.php + components/coderunner/code-editor.
// $block — анонимный класс из BrythonController (id brython_interpreter, default_input,
// default_code, children пуст => кнопка тестов не рендерится, как и в Blade @if).
// Brython (python в браузере) грузится скриптами из /build/assets и вызывается вручную
// в onMounted: в Vue-монтировании DOMContentLoaded уже прошёл, автостарт brython не срабатывает.
import { onMounted, ref } from 'vue';
import { EditorView, basicSetup } from 'codemirror';
import { python } from '@codemirror/lang-python';
import { tokyoNight } from '@uiw/codemirror-theme-tokyo-night';
import AppLayout from '../../layouts/AppLayout.vue';

const BLOCK_ID = 'brython_interpreter';

const DEFAULT_INPUT = '1000';

const DEFAULT_CODE = `import sys


def sieve_of_eratosthenes(max_number):
    primes = [i for i in range(max_number + 1)]

    primes[1] = 0

    for i in range(2, max_number + 1):
        if primes[i] != 0:
            for j in range(i * 2, max_number + 1, i):
                primes[j] = 0

    primes = [i for i in primes if i != 0]

    return primes

max_number = int(sys.stdin.read())
primes = sieve_of_eratosthenes(max_number)
print(primes)
            `;

// Python-код brython из Blade-компонента: читает ввод/код из скрытых textarea,
// пишет вывод и результаты тестов в DOM-элементы с теми же id.
const BRYTHON_SOURCE = `
from browser import document, alert
from io import StringIO
import sys
import json

def run(event):
    sys.stdin = StringIO(document["input_${BLOCK_ID}"].value)
    stdout_buffer = StringIO()
    sys.stdout = stdout_buffer

    code = document["codeToRun_${BLOCK_ID}"].value
    output = document["output_${BLOCK_ID}"]
    try:
        exec(code)
        output.value = stdout_buffer.getvalue()
    except Exception as e:
        output.value = f"Error: {e}"
    finally:
        sys.stdout = sys.__stdout__


def run_tests(event):
    tests = json.loads(document["tests_${BLOCK_ID}"].value)
    output = document["output_${BLOCK_ID}"]
    test_result = document["testResult_${BLOCK_ID}"]

    i = 1
    for test in tests:
        print('In:', test["input"], 'Out:', test["output"])

        sys.stdin = StringIO(test["input"])
        stdout_buffer = StringIO()
        sys.stdout = stdout_buffer

        code = document["codeToRun_${BLOCK_ID}"].value

        try:
            exec(code)
        except Exception as e:
            output.value = f"Error: {e}"
        finally:
            sys.stdout = sys.__stdout__

        real = stdout_buffer.getvalue().strip()
        expected = test["output"].strip()

        if real != expected:
            test_result.setAttribute("class", "mt-3 fs-5 text-danger")
            test_result.innerHTML = f"Тест {i} провален.<br> Ввод: '{test['input']}'<br> Ожидаемый вывод: '{expected}', имеется '{real}'"
            break
        i += 1
    else:
        test_result.setAttribute("class", "mt-3 fs-4 text-success")
        test_result.innerHTML = "Все тесты пройдены!"

document["runButton_${BLOCK_ID}"].bind("click", run)
document["runTestsButton_${BLOCK_ID}"].bind("click", run_tests)
`;

function loadScript(src: string): Promise<void> {
    return new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = src;
        script.onload = () => resolve();
        script.onerror = () => reject(new Error('failed to load ' + src));
        document.head.appendChild(script);
    });
}

const editorEl = ref<HTMLDivElement | null>(null);
const inputEl = ref<HTMLTextAreaElement | null>(null);

let editor: EditorView | null = null;

onMounted(async () => {
    editor = new EditorView({
        extensions: [basicSetup, tokyoNight, python()],
        parent: editorEl.value as HTMLDivElement,
    });

    (inputEl.value as HTMLTextAreaElement).value = DEFAULT_INPUT;

    editor.dispatch({
        changes: {
            from: 0,
            to: editor.state.doc.length,
            insert: DEFAULT_CODE,
        },
    });

    await loadScript('/brython/brython.min.js');
    await loadScript('/brython/brython_stdlib.js');

    // Порядок важен: brython() отключает startup-observer и ставит inject-observer —
    // python-скрипты, добавленные ПОСЛЕ вызова, исполняются сразу; добавленные до —
    // остаются в очереди startup-observer и не исполняются.
    (window as unknown as { brython: () => void }).brython();

    // Скрипт type="text/python" создаём сами: в SFC-шаблоне его быть не должно.
    const pyScript = document.createElement('script');
    pyScript.type = 'text/python';
    pyScript.textContent = BRYTHON_SOURCE;
    document.getElementById('brython-host')?.appendChild(pyScript);
});

function run() {
    if (!editor) {
        return;
    }
    let code = editor.state.doc.toString();
    (document.getElementById('codeToRun_' + BLOCK_ID) as HTMLTextAreaElement).value = code;
    document.getElementById('runButton_' + BLOCK_ID)?.click();
}
</script>

<template>
    <AppLayout title="Интерпретатор Python">
        <div class="container mt-3">
            <div class="card mt-2">
                <div class="card-body">
                    <h5 class="card-title">Интерпретатор Python</h5>
                    <div class="container">
                        <div>
                            <div class="mt-3">
                                <div id="editor_brython_interpreter" ref="editorEl">
                                </div>

                                <div class="row mt-3">
                                    <div class="col">
                                        <label class="fs-5" for="input_brython_interpreter">Ввод:</label>
                                        <textarea class="form-control border border-1 border-primary"
                                                  id="input_brython_interpreter" rows="5" ref="inputEl"></textarea>
                                    </div>
                                    <div class="col">
                                        <label class="fs-5" for="output_brython_interpreter">Вывод:</label>
                                        <textarea class="form-control border border-1 border-primary"
                                                  id="output_brython_interpreter" rows="5"></textarea>
                                    </div>
                                </div>

                                <button class="btn btn-primary mt-3" type="button" @click="run()">
                                    Запустить
                                </button>

                                <div class="mt-3 fs-5" id="testResult_brython_interpreter">
                                </div>
                            </div>

                            <div id="brython-host" class="d-none">
                                <textarea id="codeToRun_brython_interpreter" rows="0" cols="0">
                                </textarea>
                                <textarea id="tests_brython_interpreter" rows="0" cols="0">
                                </textarea>
                                <button id="runButton_brython_interpreter"></button>
                                <button id="runTestsButton_brython_interpreter"></button>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </AppLayout>
</template>