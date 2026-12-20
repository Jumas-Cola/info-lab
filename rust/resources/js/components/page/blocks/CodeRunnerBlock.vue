<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { EditorView, basicSetup } from 'codemirror';
import { python } from '@codemirror/lang-python';
import { tokyoNight } from '@uiw/codemirror-theme-tokyo-night';
import type { CodeRunnerBlockData } from '../types';

const props = defineProps<{
    block: CodeRunnerBlockData;
}>();

const editorEl = ref<HTMLDivElement | null>(null);
const inputEl = ref<HTMLTextAreaElement | null>(null);
const hostEl = ref<HTMLDivElement | null>(null);
let editor: EditorView | null = null;

function loadScript(src: string): Promise<void> {
    return new Promise((resolve, reject) => {
        const existing = document.querySelector<HTMLScriptElement>(`script[src="${src}"]`);
        if (existing) {
            resolve();
            return;
        }
        const script = document.createElement('script');
        script.src = src;
        script.onload = () => resolve();
        script.onerror = () => reject(new Error('failed to load ' + src));
        document.head.appendChild(script);
    });
}

// Несколько runner-блоков на одной странице используют общую загрузку Brython.
let brythonLoader: Promise<void> | null = null;
function ensureBrython(): Promise<void> {
    if (!brythonLoader) {
        brythonLoader = (async () => {
            const brythonWindow = window as unknown as { brython?: () => void };
            if (!brythonWindow.brython) {
                await loadScript('/brython/brython.min.js');
                await loadScript('/brython/brython_stdlib.js');
            }
            brythonWindow.brython?.();
        })().catch((error) => {
            brythonLoader = null;
            throw error;
        });
    }
    return brythonLoader;
}

function pythonSource(blockId: number): string {
    return `
from browser import document, alert
from io import StringIO
import sys
import json

def run(event):
    sys.stdin = StringIO(document["input_${blockId}"].value)
    stdout_buffer = StringIO()
    sys.stdout = stdout_buffer

    code = document["codeToRun_${blockId}"].value
    output = document["output_${blockId}"]
    try:
        exec(code)
        output.value = stdout_buffer.getvalue()
    except Exception as e:
        output.value = f"Error: {e}"
    finally:
        sys.stdout = sys.__stdout__


def run_tests(event):
    tests = json.loads(document["tests_${blockId}"].value)
    output = document["output_${blockId}"]
    test_result = document["testResult_${blockId}"]

    i = 1
    for test in tests:
        print('In:', test["input"], 'Out:', test["output"])

        sys.stdin = StringIO(test["input"])
        stdout_buffer = StringIO()
        sys.stdout = stdout_buffer

        code = document["codeToRun_${blockId}"].value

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

document["runButton_${blockId}"].bind("click", run)
document["runTestsButton_${blockId}"].bind("click", run_tests)
`;
}

onMounted(async () => {
    editor = new EditorView({
        extensions: [basicSetup, tokyoNight, python()],
        parent: editorEl.value as HTMLDivElement,
    });

    if (inputEl.value) {
        inputEl.value.value = props.block.default_input;
    }
    editor.dispatch({
        changes: {
            from: 0,
            to: editor.state.doc.length,
            insert: props.block.default_code,
        },
    });

    await ensureBrython();
    if (!hostEl.value) {
        return;
    }
    // Python-скрипт добавляем ПОСЛЕ brython(): так Brython выполнит его сразу.
    const pyScript = document.createElement('script');
    pyScript.type = 'text/python';
    pyScript.textContent = pythonSource(props.block.id);
    hostEl.value.appendChild(pyScript);
});

function run(): void {
    if (!editor) {
        return;
    }
    const code = editor.state.doc.toString();
    const target = document.getElementById(`codeToRun_${props.block.id}`) as HTMLTextAreaElement | null;
    if (target) {
        target.value = code;
    }
    document.getElementById(`runButton_${props.block.id}`)?.click();
}

function runTests(): void {
    if (!editor) {
        return;
    }
    const code = editor.state.doc.toString();
    const codeTarget = document.getElementById(`codeToRun_${props.block.id}`) as HTMLTextAreaElement | null;
    const testsTarget = document.getElementById(`tests_${props.block.id}`) as HTMLTextAreaElement | null;
    if (codeTarget) {
        codeTarget.value = code;
    }
    if (testsTarget) {
        testsTarget.value = JSON.stringify(props.block.tests);
    }
    document.getElementById(`runTestsButton_${props.block.id}`)?.click();
}
</script>

<template>
    <div>
        <div class="mt-3">
            <div :id="`editor_${block.id}`" ref="editorEl"></div>
            <div class="row mt-3">
                <div class="col">
                    <label class="fs-5" :for="`input_${block.id}`">Ввод:</label>
                    <textarea
                        class="form-control border border-1 border-primary"
                        :id="`input_${block.id}`"
                        rows="5"
                        ref="inputEl"
                    ></textarea>
                </div>
                <div class="col">
                    <label class="fs-5" :for="`output_${block.id}`">Вывод:</label>
                    <textarea
                        class="form-control border border-1 border-primary"
                        :id="`output_${block.id}`"
                        rows="5"
                    ></textarea>
                </div>
            </div>
            <button class="btn btn-primary mt-3" type="button" @click="run">Запустить</button>
            <button v-if="block.tests.length > 0" class="btn btn-success mt-3" type="button" @click="runTests">
                Запустить тесты
            </button>
            <div class="mt-3 fs-5" :id="`testResult_${block.id}`"></div>
        </div>
        <div ref="hostEl" class="d-none">
            <textarea :id="`codeToRun_${block.id}`" rows="0" cols="0"></textarea>
            <textarea :id="`tests_${block.id}`" rows="0" cols="0"></textarea>
            <button :id="`runButton_${block.id}`"></button>
            <button :id="`runTestsButton_${block.id}`"></button>
        </div>
    </div>
</template>
