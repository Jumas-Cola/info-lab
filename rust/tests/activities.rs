use laravel::testing::prelude::*;

// Feature-тесты шести маршрутов активностей, перенесённых на Rust:
// статус 200 и Inertia-разметка с Vue-компонентом страницы.
// В тестовой БД нет таблиц Twill, поэтому shared-props shell-навигации
// приходят пустыми (см. or_empty в handle_inertia_requests.rs).

#[laravel::test]
async fn game_of_life_renders_vue_component(app: Application) {
    app.get("/activity/game-of-life")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/GameOfLife"#);
}

#[laravel::test]
async fn base_convert_renders_vue_component(app: Application) {
    app.get("/activity/base-convert")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/BaseConvert"#);
}

#[laravel::test]
async fn turing_machine_renders_vue_component(app: Application) {
    app.get("/activity/turing-machine")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/TuringMachine"#);
}

#[laravel::test]
async fn normal_algo_renders_vue_component(app: Application) {
    app.get("/activity/normal-algo")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/NormalAlgo"#);
}

#[laravel::test]
async fn brython_interpreter_renders_vue_component(app: Application) {
    app.get("/activity/brython-interpreter")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/BrythonInterpreter"#);
}

#[laravel::test]
async fn logic_circuit_renders_vue_component(app: Application) {
    app.get("/activity/logic-circuit")
        .await
        .assert_ok()
        .assert_see(r#"Activity\/LogicCircuit"#);
}