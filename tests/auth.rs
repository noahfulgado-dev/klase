use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn find_user(email: &str) -> laravel::Result<User> {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("expected user to exist"))
}

#[laravel::test]
async fn new_teachers_can_register_and_land_on_their_dashboard(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .from("/register")
        .form([
            ("name", "Rosa Torres"),
            ("email", "ROSA@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    response
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&find_user("rosa@example.com").await?);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("auth.user.name", "Rosa Torres")
        .equals("auth.user.email", "rosa@example.com")
        .equals("status", "Welcome to Klase. Your workspace is ready.")
        .equals("stats.students", 0)
        .has_count("classrooms", 0)
        .equals("selectedClass", serde_json::Value::Null);

    Ok(())
}

#[laravel::test]
async fn registration_requires_valid_details(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"])
        .assert_guest();

    create!(User {
        name: "Existing Teacher",
        email: "taken@example.com",
        password: "password123",
    })
    .await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Another Teacher"),
            ("email", "taken@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registered_teachers_can_sign_out(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .from("/register")
        .form([
            ("name", "Rosa Torres"),
            ("email", "rosa@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    app.post("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn teachers_can_sign_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Rosa Torres",
        email: "rosa@example.com",
        password: "password123",
    })
    .await?;

    app.post("/login")
        .form([
            ("email", "ROSA@example.com"),
            ("password", "password123"),
            ("remember", "1"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn sign_in_rejects_wrong_credentials(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Rosa Torres",
        email: "rosa@example.com",
        password: "password123",
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form([("email", "rosa@example.com"), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    app.post("/login")
        .from("/login")
        .form([("email", "nobody@example.com"), ("password", "password123")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn signing_in_returns_teachers_to_the_page_they_wanted(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Rosa Torres",
        email: "rosa@example.com",
        password: "password123",
    })
    .await?;

    let blocked = app.get("/dashboard?quarter=1").await;
    blocked.assert_redirect_to("/login");

    let signed_in = app
        .post("/login")
        .with_cookies_from(&blocked)
        .form([("email", "rosa@example.com"), ("password", "password123")])
        .await;

    signed_in
        .assert_redirect_contains("/dashboard")
        .assert_authenticated_as(&user);

    app.get("/dashboard?quarter=1")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("quarter", 1)
        .equals("auth.user.name", "Rosa Torres");

    Ok(())
}

#[laravel::test]
async fn signed_in_teachers_are_redirected_away_from_auth_pages(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Rosa Torres",
        email: "rosa@example.com",
        password: "password123",
    })
    .await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");
    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn repeated_failed_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Rosa Torres",
        email: "rosa@example.com",
        password: "password123",
    })
    .await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", "rosa@example.com"), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", "rosa@example.com"), ("password", "password123")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}
