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

        // Статические пункты (Главная, Лабораторные работы, Активности, Статьи)
        // строятся в навигации Rust; здесь только дополнительные ссылки.
        $map = [
            'О проекте' => 'o-proekte',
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
