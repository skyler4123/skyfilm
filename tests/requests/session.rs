use axum::http::{HeaderName, HeaderValue};
use loco_rs::testing::prelude::*;
use serial_test::serial;
use skyfilm::app::App;
use skyfilm::models::{organizations, users};

use crate::factories::prelude::*;

fn token_for(ctx: &loco_rs::app::AppContext, user: &users::Model) -> String {
    let jwt = ctx
        .config
        .get_jwt_config()
        .expect("JWT config should exist");
    user.generate_jwt(&jwt.secret, jwt.expiration)
        .expect("test token should be generated")
}

fn auth_header(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).expect("auth header should be valid"),
    )
}

#[tokio::test]
#[serial]
async fn can_get_login_page() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/login").await;

        assert_eq!(res.status_code(), 200);
        let text = res.text();
        assert!(text.contains(r#"data-controller="auth--login""#));
        assert!(text.contains(r#"data-auth--login-return-to-value="/projects""#));
        assert!(text.contains(r#"data-testid="login-email""#));
        assert!(text.contains(r#"data-testid="login-password""#));
        assert!(text.contains(r#"data-testid="login-submit""#));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_sets_http_only_cookie() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("cookie@example.com")
            .password("password123")
            .create(&ctx.db)
            .await
            .expect("user should be created");

        let res = request
            .post("/api/auth/login")
            .json(&serde_json::json!({
                "email": user.email,
                "password": "password123",
            }))
            .await;

        assert_eq!(res.status_code(), 200);
        let cookie = res
            .headers()
            .get("set-cookie")
            .expect("login should set a cookie")
            .to_str()
            .expect("cookie header should be text");
        assert!(cookie.contains("skyfilm_token="));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("SameSite=Lax"));
        assert!(cookie.contains("Path=/"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn logout_clears_cookie() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.post("/logout").await;

        assert_eq!(res.status_code(), 200);
        let cookie = res
            .headers()
            .get("set-cookie")
            .expect("logout should clear the cookie")
            .to_str()
            .expect("cookie header should be text");
        assert!(cookie.contains("skyfilm_token="));
        assert!(cookie.contains("Max-Age=0"));
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_cookie_does_not_replace_the_local_user() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .email("cookie-shell@example.com")
            .password("password123")
            .create(&ctx.db)
            .await
            .expect("user should be created");
        let user_organization = organization()
            .name("Cookie Studio")
            .create(&ctx.db)
            .await
            .expect("user organization should be created");
        organization_membership()
            .for_organization(&user_organization)
            .for_user(&user)
            .create(&ctx.db)
            .await
            .expect("user membership should be created");
        project()
            .for_organization(&user_organization)
            .name("Cookie Apollo")
            .create(&ctx.db)
            .await
            .expect("project in the logged-in user's organization");

        let default_organization =
            organizations::Model::find_by_slug(&ctx.db, organizations::DEFAULT_SLUG)
                .await
                .expect("Init should create the default organization");
        project()
            .for_organization(&default_organization)
            .name("Local Apollo")
            .create(&ctx.db)
            .await
            .expect("project in the default organization");

        let login = request
            .post("/api/auth/login")
            .json(&serde_json::json!({
                "email": user.email,
                "password": "password123",
            }))
            .await;
        assert_eq!(login.status_code(), 200);
        let set_cookie = login
            .headers()
            .get("set-cookie")
            .expect("login should set a cookie")
            .to_str()
            .expect("cookie should be text");
        let cookie = set_cookie
            .split(';')
            .next()
            .expect("cookie pair should exist")
            .to_string();

        let res = request
            .get("/projects")
            .add_header(
                HeaderName::from_static("cookie"),
                HeaderValue::from_str(&cookie).expect("cookie header should be valid"),
            )
            .content_type("text/html")
            .await;

        assert_eq!(res.status_code(), 200);
        assert!(res.text().contains(r#"data-controller="projects--index""#));

        let res = request
            .get("/projects.json")
            .add_header(
                HeaderName::from_static("cookie"),
                HeaderValue::from_str(&cookie).expect("cookie header should be valid"),
            )
            .await;
        assert_eq!(res.status_code(), 200);
        let body = res.text();
        assert!(
            body.contains("Local Apollo"),
            "app routes should use the default user: {body}"
        );
        assert!(
            !body.contains("Cookie Apollo"),
            "a login cookie must not switch the app's active user: {body}"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_page_redirects_when_authenticated() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user()
            .create(&ctx.db)
            .await
            .expect("user should be created");
        let (key, value) = auth_header(&token_for(&ctx, &user));

        let res = request.get("/login").add_header(key, value).await;

        assert!(
            res.status_code().is_redirection(),
            "expected a redirect, got {:?}",
            res.status_code()
        );
        assert_eq!(
            res.headers()
                .get("location")
                .expect("redirect should have a location")
                .to_str()
                .expect("location should be text"),
            "/projects"
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn login_page_rejects_external_return_to() {
    request::<App, _, _>(|request, _ctx| async move {
        for return_to in ["//evil.example", "/\\evil.example"] {
            let res = request.get(&format!("/login?return_to={return_to}")).await;

            assert_eq!(res.status_code(), 200);
            let text = res.text();
            assert!(text.contains(r#"data-auth--login-return-to-value="/projects""#));
            assert!(!text.contains("evil.example"));
        }
    })
    .await;
}
