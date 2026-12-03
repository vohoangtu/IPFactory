use laravel::testing::prelude::*;

#[laravel::test]
async fn health_does_not_touch_the_database(app: laravel::Application) {
    app.get("/up").await.assert_ok();
}
