use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    auth, classrooms, dashboard, gradebook_exports, grades, grading_system, report_cards, students, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/classes", classrooms::store);
        route.post("/classes/{classroom}/students", students::store);
        route.put("/classes/{classroom}/students/{student}/grade", grades::update);
        route.put("/classes/{classroom}/grading-system", grading_system::update);
        route.get("/classes/{classroom}/gradebook/export", gradebook_exports::show);
        route.get("/report-cards", report_cards::index);
        route.get("/report-cards/{student}/pdf", report_cards::pdf);
        route.put("/report-cards/{student}", report_cards::update);
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
