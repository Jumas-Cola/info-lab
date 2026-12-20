<?php

namespace Tests\Feature;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class ExampleTest extends TestCase
{
    use RefreshDatabase;

    public function test_admin_login_page_returns_a_successful_response(): void
    {
        $this->seed();

        $response = $this->get('/admin/login');

        $response->assertOk();
    }

    public function test_php_does_not_serve_public_home_anymore(): void
    {
        $response = $this->get('/');

        $response->assertNotFound();
    }
}
