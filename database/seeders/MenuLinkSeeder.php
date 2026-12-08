<?php

namespace Database\Seeders;

use App\Models\Page;
use App\Repositories\MenuLinkRepository;
use Illuminate\Database\Seeder;

class MenuLinkSeeder extends Seeder
{
    public function run(): void
    {
        /** @var MenuLinkRepository $links */
        $links = app(MenuLinkRepository::class);

        // View nav.menu вызывает getRelated('page')->first()->slug — без привязки меню упадёт.
        $map = [
            'О проекте' => 'o-proekte',
            'Лабораторные работы' => 'laboratornye',
            'Ученикам' => 'uchenikam',
        ];

        foreach ($map as $title => $slug) {
            /** @var Page|null $page */
            $page = Page::forSlug($slug)->first();

            if (! $page) {
                continue;
            }

            $link = $links->create([
                'title' => $title,
                'published' => true,
            ]);

            $link->saveRelated($page, 'page');
        }
    }
}
