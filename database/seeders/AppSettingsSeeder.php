<?php

namespace Database\Seeders;

use A17\Twill\Facades\TwillAppSettings;
use A17\Twill\Models\AppSetting;
use A17\Twill\Repositories\AppSettingsRepository;
use Illuminate\Database\Seeder;

class AppSettingsSeeder extends Seeder
{
    /**
     * Заполняет настройки группы «homepage» (логотип, подвал, повторители).
     * Без записи $siteSettings в Controller::share фронтенд не рендерится.
     */
    public function run(): void
    {
        $group = TwillAppSettings::getGroupForName('homepage');

        // Создаёт запись AppSetting и корневые блоки секций, если их ещё нет.
        $group->boot();

        /** @var AppSetting $settings */
        $settings = AppSetting::where('name', 'homepage')->firstOrFail();
        $settings->registerSettingBlocks();

        /** @var AppSettingsRepository $repository */
        $repository = app(AppSettingsRepository::class);

        $repository->update($settings->id, [
            'blocks' => [
                [
                    // В CMS-массиве блоков type — это component блока, а не его имя.
                    'type' => 'a17-block-appSettings-homepage-homepage',
                        'id' => 10,
                    'editor_name' => 'homepage',
                    'content' => [
                        'logo' => 'Информационная лаборатория',
                        'footerText' => '<p>Учебный проект «Информационная лаборатория». Алгоритмы, программы и олимпиадная информатика.</p>',
                    ],
                    'blocks' => [
                        'homepage_question' => [
                            [
                                'type' => 'a17-block-homepage_question',
                        'id' => 11,
                                'content' => [
                                    'question' => 'Что такое алгоритм?',
                                    'answer' => '<p>Алгоритм — это конечная последовательность точных исполнителей, '
                                        . 'определяющая порядок действий для решения задачи или достижения цели.</p>',
                                ],
                            ],
                            [
                                'type' => 'a17-block-homepage_question',
                        'id' => 12,
                                'content' => [
                                    'question' => 'Чем отличается программа от алгоритма?',
                                    'answer' => '<p>Алгоритм — идеальная последовательность шагов, а программа — '
                                        . 'его реализация на конкретном языке программирования.</p>',
                                ],
                            ],
                        ],
                        'fun_facts' => [
                            [
                                'type' => 'a17-block-fun_facts',
                        'id' => 13,
                                'content' => ['fact' => 'Первый компьютерный алгоритм придумал Чарльз Бэббжеще в 1812 году.'],
                            ],
                            [
                                'type' => 'a17-block-fun_facts',
                        'id' => 14,
                                'content' => ['fact' => 'Слово «пascal» в честь Блеза Паскаля, а ABC — «язык для всех» (Anyone Can Begin).'],
                            ],
                            [
                                'type' => 'a17-block-fun_facts',
                        'id' => 15,
                                'content' => ['fact' => 'Игра «Жизнь» Конвея — всего три правила, а бесконечные узоры.'],
                            ],
                        ],
                        'site_faces' => [
                            [
                                'type' => 'a17-block-site_faces',
                        'id' => 16,
                                'content' => [
                                    'job_title' => 'Преподаватель информатики',
                                    'name' => 'Иван Петров',
                                ],
                            ],
                            [
                                'type' => 'a17-block-site_faces',
                        'id' => 17,
                                'content' => [
                                    'job_title' => 'Методист',
                                    'name' => 'Мария Сидорова',
                                ],
                            ],
                        ],
                    ],
                ],
            ],
        ]);
    }
}
