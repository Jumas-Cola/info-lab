<?php

namespace Database\Seeders;

use App\Models\Page;
use App\Repositories\PageRepository;
use Illuminate\Database\Seeder;

class PageSeeder extends Seeder
{
    public function run(): void
    {
        // SeedCommand оборачивает сид в Model::unguarded(), из-за чего не-fillable
        // поля (tags, slug, parent_id) попадали бы в INSERT как колонки.
        // Возвращаем защиту mass assignment — репозиторий будет работать как в админке.
        Page::reguard();

        /** @var PageRepository $pages */
        $pages = app(PageRepository::class);

        $create = function (array $fields) use ($pages): Page {
            return $pages->create(array_merge([
                'published' => true,
                'hidden' => false,
                'tags' => [],
                'blocks' => [],
            ], $fields));
        };

        // Родительская страница лабораторных — на неё ссылается HomeController (slug 'laboratornye').
        $labs = $create([
            'title' => 'Лабораторные работы',
            'description' => 'Материалы лабораторных работ по алгоритмизации и информатике.',
            'slug' => ['ru' => 'laboratornye'],
            'tags' => ['лабораторные'],
            'blocks' => [
                [
                    'type' => 'a17-block-text',
                        'id' => 101,
                    'editor_name' => 'default',
                    'content' => [
                        'title' => 'О лабораторных работах',
                        'text' => '<p>Здесь собраны лабораторные работы курса: от вычислительных алгоритмов '
                            . 'и систем счисления до машин Тьюринга и игры «Жизнь».</p>'
                            . '<p>Каждая работа содержит теорию, пример решения и задание для самостоятельной проверки.</p>',
                    ],
                ],
            ],
        ]);

        $labPages = [
            [
                'title' => 'Лабораторная работа 1. Знакомство с PascalABC.NET',
                'slug' => 'laboratornaya-1',
                'description' => 'Первая программа на Pascal: переменные, ввод и вывод данных.',
                'tags' => ['pascal'],
                'body' => '<p>В этой работе мы познакомимся со средой PascalABC.NET и напишем первую программу.</p>'
                    . '<p>Темы: переменные, типы данных, ввод и вывод, арифметические операторы.</p>',
            ],
            [
                'title' => 'Лабораторная работа 2. Линейные алгоритмы',
                'slug' => 'laboratornaya-2',
                'description' => 'Вычисление значений выражений и решение линейных задач.',
                'tags' => ['pascal', 'алгоритмы'],
                'body' => '<p>Разбираем линейные алгоритмы: следование, ветвление и вычисление.</p>'
                    . '<p>Примеры задач на вычисление площади и периметра, сложность и перемещение по осям.</p>',
            ],
            [
                'title' => 'Лабораторная работа 3. Ветвление и циклы',
                'slug' => 'laboratornaya-3',
                'description' => 'Условные операторы и циклы: for, while, repeat.',
                'tags' => ['pascal', 'алгоритмы'],
                'body' => '<p>Условные операторы if/else и циклы с параметрическим и условным управлением.</p>'
                    . '<p>Типовые задачи: таблица умножения, проверка простоты числа, сорровка списком.</p>',
            ],
        ];

        foreach ($labPages as $index => $lab) {
            $page = $create([
                'title' => $lab['title'],
                'description' => $lab['description'],
                'slug' => ['ru' => $lab['slug']],
                'tags' => $lab['tags'],
                'blocks' => [
                    [
                        'type' => 'a17-block-text',
                        'id' => 200 + $index,
                        'editor_name' => 'default',
                        'content' => [
                            'title' => $lab['title'],
                            'text' => $lab['body'],
                        ],
                    ],
                ],
            ]);

            $page->parent()->associate($labs);
            $page->save();
        }

        // Страницы верхнего уровня (блог / разделы сайта).
        $topPages = [
            [
                'title' => 'О проекте',
                'slug' => 'o-proekte',
                'description' => 'Информационная лаборатория — учебный проект по алгоритмике.',
                'tags' => ['о сайте'],
                'body' => '<p>Информационная лаборатория — это учебный проект для школьников и студентов.</p>'
                    . '<p>Мы разбираем алгоритмы, пишем программы и готовимся к олимпиадам по информатике.</p>',
            ],
            [
                'title' => 'Преподавателям',
                'slug' => 'prepodavatelyam',
                'description' => 'Материалы для преподавателей: планы уроков и лабораторные работы.',
                'tags' => ['преподавателям'],
                'body' => '<p>Здесь собраны готовые материалы для проведения занятий:</p>'
                    . '<p>тематическое планирование, лабораторные работы с проверочными заданиями и методические рекомендации.</p>',
            ],
            [
                'title' => 'Ученикам',
                'slug' => 'uchenikam',
                'description' => 'Интерактивные активности и лабораторные работы для самостоятельного изучения.',
                'tags' => ['ученикам'],
                'body' => '<p>Попробуйте интерактивные активности: перевод систем счисления, машина Тьюринга,</p>'
                    . '<p>игра «Жизнь» и логические схемы — всё прямо в браузере, без установки программ.</p>',
            ],
        ];

        foreach ($topPages as $i => $pageData) {
            $create([
                'title' => $pageData['title'],
                'description' => $pageData['description'],
                'slug' => ['ru' => $pageData['slug']],
                'tags' => $pageData['tags'],
                'blocks' => [
                    [
                        'type' => 'a17-block-text',
                        'id' => 300 + $i,
                        'editor_name' => 'default',
                        'content' => [
                            'title' => $pageData['title'],
                            'text' => $pageData['body'],
                        ],
                    ],
                ],
            ]);
        }
    }
}
