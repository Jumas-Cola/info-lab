<?php

use App\Http\Controllers\AiTeacherController;
use Illuminate\Support\Facades\Route;

Route::prefix('activity')->name('activity.')->group(function () {
    Route::post('ai-teacher/chat', [AiTeacherController::class, 'send'])
        ->middleware('throttle:20,1')
        ->name('ai-teacher.chat');
});
