//! Страницы активностей, перенесённые с Blade на Inertia + Vue.
//
// Каждая страница — статический шаблон (состояние живёт в браузере), поэтому хендлер
// только рендерит Vue-компонент без серверных данных; PHP-маршруты остаются как rollback.
use laravel::inertia::{self, Page, props};

/// GET /activity/game-of-life — порт resources/views/game-of-life.blade.php.
pub async fn game_of_life() -> Page {
    inertia::render("Activity/GameOfLife", props! {})
}

/// GET /activity/base-convert — порт resources/views/base-convert.blade.php.
pub async fn base_convert() -> Page {
    inertia::render("Activity/BaseConvert", props! {})
}

/// GET /activity/turing-machine — порт resources/views/turing-machine.blade.php.
pub async fn turing_machine() -> Page {
    inertia::render("Activity/TuringMachine", props! {})
}

/// GET /activity/normal-algo — порт resources/views/normal-algo.blade.php.
pub async fn normal_algo() -> Page {
    inertia::render("Activity/NormalAlgo", props! {})
}

/// GET /activity/brython-interpreter — порт resources/views/brython-interpreter.blade.php.
pub async fn brython_interpreter() -> Page {
    inertia::render("Activity/BrythonInterpreter", props! {})
}

/// GET /activity/logic-circuit — порт resources/views/logic-circuit.blade.php.
pub async fn logic_circuit() -> Page {
    inertia::render("Activity/LogicCircuit", props! {})
}