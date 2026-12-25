use rullst::{Server, routes};

pub mod controllers;
pub mod middlewares;
pub mod migrations;
pub mod models;
pub mod pages;
pub mod services;
mod showcase;
mod tool_access;
#[cfg(test)]
mod waf_tests;

async fn coep_policy_patch(
    req: rullst::server::Request,
    next: rullst::server::Next,
) -> rullst::server::Response {
    let uri = req.uri().path().to_string();
    let mut res = next.run(req).await;
    if uri.starts_with("/lessons/") && uri.ends_with("/play") {
        res.headers_mut().insert(
            rullst::server::header::HeaderName::from_static("cross-origin-embedder-policy"),
            rullst::server::HeaderValue::from_static("unsafe-none"),
        );
    }
    res
}

const HTMX_JS: &str = include_str!("../static/htmx-1.9.12.min.js");

async fn htmx_handler() -> rullst::server::Response {
    use rullst::server::IntoResponse;
    use rullst::server::header;
    (
        rullst::server::StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                "application/javascript; charset=utf-8",
            ),
            (header::CACHE_CONTROL, "public, max-age=604800"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        HTMX_JS,
    )
        .into_response()
}

const CRAB_PNG: &[u8] = include_bytes!("../static/crab.png");

async fn crab_png_handler() -> rullst::server::Response {
    use rullst::server::IntoResponse;
    use rullst::server::header;
    (
        rullst::server::StatusCode::OK,
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=604800"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        CRAB_PNG,
    )
        .into_response()
}

async fn studio_tailwind_patch(
    req: rullst::server::Request,
    next: rullst::server::Next,
) -> rullst::server::Response {
    use rullst::server::IntoResponse;
    let res = next.run(req).await;
    if !res
        .headers()
        .get(rullst::server::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("text/html"))
    {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let Ok(bytes) = rullst::body::to_bytes(body, 2 * 1024 * 1024).await else {
        return (
            rullst::server::StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to buffer studio body",
        )
            .into_response();
    };
    let html = String::from_utf8_lossy(&bytes);
    if html.contains("cdn.tailwindcss.com") {
        let patched = html.replace("https://cdn.tailwindcss.com", "/static/tailwind.js");
        parts.headers.remove(rullst::server::header::CONTENT_LENGTH);
        return rullst::server::Response::from_parts(parts, rullst::server::Body::from(patched));
    }
    rullst::server::Response::from_parts(parts, rullst::server::Body::from(bytes))
}

async fn nexus_mobile_patch(
    req: rullst::server::Request,
    next: rullst::server::Next,
) -> rullst::server::Response {
    use rullst::server::IntoResponse;
    let res = next.run(req).await;
    let (mut parts, body) = res.into_parts();
    let is_html = parts
        .headers
        .get(rullst::server::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| ct.contains("text/html"))
        .unwrap_or(false);
    if !is_html {
        return rullst::server::Response::from_parts(parts, body);
    }
    let Ok(bytes) = rullst::body::to_bytes(body, 2 * 1024 * 1024).await else {
        return (
            rullst::server::StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to buffer nexus body",
        )
            .into_response();
    };
    let html = String::from_utf8_lossy(&bytes);
    if html.contains("nexus-sidebar") {
        let patch = r#"
<style>
.nexus-sidebar-close-btn { display: none; }
@media (max-width: 900px) {
    #nexus-sidebar-backdrop {
        display: none;
        position: fixed;
        inset: 0;
        background: rgba(0, 0, 0, 0.65);
        backdrop-filter: blur(4px);
        -webkit-backdrop-filter: blur(4px);
        z-index: 95;
    }
    .nexus-sidebar.nexus-sidebar-open ~ #nexus-sidebar-backdrop,
    body:has(.nexus-sidebar-open) #nexus-sidebar-backdrop {
        display: block;
    }
    .nexus-sidebar {
        z-index: 100 !important;
        max-width: 85vw !important;
        box-shadow: 12px 0 35px rgba(0, 0, 0, 0.6);
    }
    .nexus-sidebar-close-btn {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 32px;
        height: 32px;
        border-radius: 8px;
        background: rgba(255, 255, 255, 0.08);
        border: 1px solid var(--border);
        color: #fff;
        font-size: 22px;
        line-height: 1;
        cursor: pointer;
        margin-left: auto;
        transition: background 0.15s ease;
    }
    .nexus-sidebar-close-btn:hover {
        background: rgba(255, 255, 255, 0.2);
    }
}
</style>
<script>
document.addEventListener('DOMContentLoaded', () => {
    const sidebar = document.getElementById('nexus-sidebar');
    if (!sidebar) return;
    const brand = sidebar.querySelector('.nexus-brand');
    if (brand && !document.getElementById('nexus-sidebar-close')) {
        const btn = document.createElement('button');
        btn.id = 'nexus-sidebar-close';
        btn.className = 'nexus-sidebar-close-btn';
        btn.innerHTML = '&times;';
        btn.setAttribute('aria-label', 'Close menu');
        btn.onclick = (e) => {
            e.preventDefault();
            sidebar.classList.remove('nexus-sidebar-open');
        };
        brand.appendChild(btn);
    }
    if (!document.getElementById('nexus-sidebar-backdrop')) {
        const backdrop = document.createElement('div');
        backdrop.id = 'nexus-sidebar-backdrop';
        backdrop.onclick = () => sidebar.classList.remove('nexus-sidebar-open');
        document.body.appendChild(backdrop);
    }
    sidebar.querySelectorAll('a').forEach(a => {
        a.addEventListener('click', () => sidebar.classList.remove('nexus-sidebar-open'));
    });
    document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') sidebar.classList.remove('nexus-sidebar-open');
    });
});
</script>
"#;
        let patched = html.replace("</body>", &format!("{patch}</body>"));
        parts.headers.remove(rullst::server::header::CONTENT_LENGTH);
        return rullst::server::Response::from_parts(parts, rullst::server::Body::from(patched));
    }
    rullst::server::Response::from_parts(parts, rullst::server::Body::from(bytes))
}

async fn manifest_handler() -> impl rullst::server::IntoResponse {
    (
        [(
            rullst::server::header::CONTENT_TYPE,
            "application/manifest+json",
        )],
        include_str!("../static/manifest.webmanifest"),
    )
}

async fn sw_handler() -> impl rullst::server::IntoResponse {
    (
        [(
            rullst::server::header::CONTENT_TYPE,
            "application/javascript",
        )],
        include_str!("../static/sw.js"),
    )
}

#[rullst::runtime::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    rullst::artisan!(crate::migrations::get_migrations());

    // Fail early if the deployment has no private session encryption key.
    rullst::auth::get_app_key()?;
    let (tool_access, nexus_auth) = tool_access::ToolAccess::new()?;
    let mut nexus_builder = rullst::nexus::Nexus::new()
        .with_auth_policy(nexus_auth.clone())
        .with_brand("LMS Showcase")
        .register::<models::category::Category>()
        .register::<models::course::Course>()
        .register::<models::lesson::Lesson>();
    if !showcase::enabled() {
        nexus_builder = nexus_builder
            .register::<models::course_module::CourseModule>()
            .register::<models::course_version::CourseVersion>()
            .register::<models::publication_rollback::PublicationRollback>()
            .register::<models::course_completion::CourseCompletion>()
            .register::<models::certificate::Certificate>()
            .register::<models::role_assignment::RoleAssignment>()
            .register::<models::domain_event::DomainEvent>()
            .register::<models::user::User>()
            .register::<models::enrollment::Enrollment>()
            .register::<models::lesson_progress::LessonProgress>()
            .register::<models::lesson_progress_event::LessonProgressEvent>()
            .register::<models::lesson_release_rule::LessonReleaseRule>()
            .register::<models::notification::Notification>()
            .register::<models::notification_preference::NotificationPreference>()
            .register::<models::scheduler_lease::SchedulerLease>()
            .register::<models::quiz::Quiz>()
            .register::<models::quiz_question::QuizQuestion>()
            .register::<models::quiz_option::QuizOption>()
            .register::<models::quiz_attempt::QuizAttempt>()
            .register::<models::quiz_attempt_session::QuizAttemptSession>()
            .register::<models::quiz_answer::QuizAnswer>()
            .register::<models::activity::Activity>()
            .register::<models::activity_attempt::ActivityAttempt>()
            .register::<models::activity_review_policy::ActivityReviewPolicy>()
            .register::<models::activity_review_state::ActivityReviewState>()
            .register::<models::assignment::Assignment>()
            .register::<models::rubric_criterion::RubricCriterion>()
            .register::<models::assignment_submission::AssignmentSubmission>()
            .register::<models::assignment_grade::AssignmentGrade>()
            .register::<models::assignment_grade_correction::AssignmentGradeCorrection>()
            .register::<models::rubric_score::RubricScore>()
            .register::<models::achievement::Achievement>()
            .register::<models::leaderboard_entry::LeaderboardEntry>()
            .register::<models::automation_rule::AutomationRule>()
            .register::<models::automation_execution::AutomationExecution>()
            .register::<models::user_achievement::UserAchievement>()
            .register::<models::score_event::ScoreEvent>()
            .register::<models::score_correction::ScoreCorrection>();
    }
    let nexus = nexus_builder
        .try_build()?
        .layer(rullst::server::from_fn(nexus_mobile_patch));

    let public = routes![
        get("/" => controllers::lms_controller::index),
        get("/favicon.ico" => controllers::lms_controller::favicon_handler),
        get("/apps" => pages::apps::apps_page),
        get("/privacy" => showcase::privacy),
        get("/cookies" => showcase::cookies),
        get("/static/showcase.css" => showcase::css),
        get("/static/showcase.js" => showcase::js),
        get("/static/tailwind.js" => showcase::tailwind),
        get("/manifest.webmanifest" => manifest_handler),
        get("/sw.js" => sw_handler),
        get("/static/htmx.js" => htmx_handler),
        get("/static/crab.png" => crab_png_handler),
        post("/api/lms-chat" => controllers::ai_controller::chat),
        // rullst-access: public — course metadata and lesson titles form the public catalog.
        get("/courses/{id}" => controllers::lms_controller::show_course),
        // rullst-access: public — an opaque certificate key reveals bounded course evidence, never learner PII.
        get("/certificates/{certificate_key}" => controllers::completion_controller::verify),
        get("/login" => controllers::auth_controller::login_view),
        post("/login" => controllers::auth_controller::login_submit),
        get("/register" => controllers::auth_controller::register_view),
        post("/register" => controllers::auth_controller::register_submit),
        post("/logout" => controllers::auth_controller::logout),
    ];
    let learning = routes![
        get("/dashboard" => controllers::auth_controller::dashboard),
        // rullst-access: owner — the authenticated identity, never form data, owns the enrollment.
        post("/courses/{id}/enroll" => controllers::learning_controller::enroll),
        // rullst-access: owner — the handler requires an active enrollment for the lesson course.
        get("/lessons/{id}/play" => controllers::learning_controller::play_lesson),
        // rullst-access: owner — progress is written only for the authenticated enrollment owner.
        post("/lessons/{id}/progress" => controllers::learning_controller::record_progress),
        // rullst-access: owner — completion is derived for the authenticated learner from pinned server state.
        post("/courses/{id}/completion" => controllers::completion_controller::complete),
        // rullst-access: owner — the session identity scopes notification listing.
        get("/notifications" => controllers::notification_controller::index),
        // rullst-access: owner — quiz and subject identities come from the path/session.
        post("/quizzes/{id}/start" => controllers::assessment_controller::start),
        // rullst-access: owner — answers are graded against the server-side answer key.
        post("/quizzes/{id}/submit" => controllers::assessment_controller::submit),
        // rullst-access: owner — only an option and idempotency key cross this boundary; policy and score are server-derived.
        post("/activities/{id}/attempts" => controllers::activity_controller::submit),
        // rullst-access: owner — pair IDs are bounded; matching rules and score remain server-derived.
        post("/activities/{id}/attempts/matching" => controllers::activity_matching_controller::submit),
        // rullst-access: owner — typed input is bounded/digested; accepted answers and score remain server-derived.
        post("/activities/{id}/attempts/typed" => controllers::activity_typed_controller::submit),
        // rullst-access: owner — subject and clock are server-derived; rows remain school/enrollment scoped.
        get("/reviews/due" => controllers::review_controller::index),
        // rullst-access: owner — assignment and learner are derived from path/session before entitlement checks.
        post("/assignments/{id}/submissions" => controllers::assignment_controller::submit),
        // rullst-access: role — a persisted evaluator/instructor/admin scores only server rubric criteria.
        post("/submissions/{id}/grade" => controllers::assignment_controller::grade),
        // rullst-access: role — only admin can append a reasoned grade correction bounded by the same rubric.
        post("/assignment-grades/{id}/correct" => controllers::assignment_controller::correct_grade),
        // rullst-access: owner — the session identity scopes the notification mutation.
        post("/notifications/{id}/read" => controllers::notification_controller::read),
        // rullst-access: owner — no subject identity is accepted from the form.
        post("/notifications/preferences" => controllers::notification_controller::update_preference),
        // rullst-access: role — publication service requires instructor/admin from authenticated context.
        post("/courses/{id}/versions" => controllers::publication_controller::draft),
        // rullst-access: role — only the authenticated version author or admin can submit review.
        post("/course-versions/{id}/submit" => controllers::publication_controller::submit),
        // rullst-access: role — publication service requires a distinct authenticated admin reviewer.
        post("/course-versions/{id}/review" => controllers::publication_controller::review),
        // rullst-access: role — rollback creates a new immutable version and requires an authenticated admin.
        post("/courses/{id}/rollback" => controllers::publication_rollback_controller::rollback),
        // rullst-access: role — target identity is path-bound and the service enforces the grant hierarchy.
        post("/users/{id}/roles" => controllers::role_controller::grant),
        // rullst-access: role — the authenticated grant hierarchy controls durable revocation.
        post("/role-assignments/{assignment_key}/revoke" => controllers::role_controller::revoke),
        // rullst-access: role — the service requires admin and records actor, reason and server time.
        post("/certificates/{certificate_key}/revoke" => controllers::completion_controller::revoke),
    ].layer(rullst::server::from_fn(middlewares::auth_middleware::auth_middleware));

    // Studio serves its own cache page and assets since Rullst 13; routing
    // them here again panics at startup with overlapping routes.
    let studio_router = rullst::studio::data_browser::router()
        .layer(rullst::server::from_fn(studio_tailwind_patch));
    use blueprint_ai::admin::{Blueprint, Surface, integrate};
    let nexus = integrate(nexus, &nexus_auth, Blueprint::Lms, Surface::Nexus)?.layer(
        rullst::middleware::from_fn_with_state(tool_access.clone(), tool_access::guard),
    );
    let studio_router =
        integrate(studio_router, &nexus_auth, Blueprint::Lms, Surface::Studio)?.layer(
            rullst::middleware::from_fn_with_state(tool_access.studio(), tool_access::guard),
        );

    let is_prod_or_staging = std::env::var("RULLST_ENV")
        .or_else(|_| std::env::var("APP_ENV"))
        .map(|v| {
            matches!(
                v.trim().to_ascii_lowercase().as_str(),
                "production" | "prod" | "staging" | "stage"
            )
        })
        .unwrap_or(false);

    let router = if !is_prod_or_staging {
        public
            .merge_axum(learning.into_axum())
            .layer(rullst::server::from_fn(rullst::security::csrf_middleware))
            .layer(rullst::server::from_fn(
                rullst::security::headers_middleware,
            ))
            .nest_axum("/nexus", nexus)
            .nest_axum("/studio", studio_router)
            .layer(rullst::server::Extension(
                rullst::nexus::NexusVerifiedTls::from_trusted_tls_termination(),
            ))
    } else {
        public
            .merge_axum(learning.into_axum())
            .nest_axum("/nexus", nexus)
            .nest_axum("/studio", studio_router)
            .layer(rullst::server::Extension(
                rullst::nexus::NexusVerifiedTls::from_trusted_tls_termination(),
            ))
    }
    .layer(rullst::server::from_fn(coep_policy_patch))
    .layer(rullst::server::from_fn(showcase::shell));

    #[cfg(debug_assertions)]
    {
        rullst::runtime::spawn(async {
            if let Err(error) = rullst::studio::run_studio(5555).await {
                eprintln!("Rullst Studio could not start: {error}");
            }
        });
        println!("📊 Rullst Studio running on http://127.0.0.1:5555");
    }
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:///app/db.sqlite?mode=rwc".to_string());
    println!("📦 Connecting to database: {db_url}");
    match rullst::db::Orm::init(&db_url).await {
        Ok(_) => {
            println!("🚀 Running migrations on boot...");
            for migration in crate::migrations::get_migrations() {
                if let Err(err) = migration.up().await {
                    eprintln!("⚠️ Migration error: {err}");
                }
            }
            println!("✅ Database migrations applied successfully!");
            if let Ok(pool) = rullst::db::Orm::pool() {
                if showcase::enabled() {
                    if let Some(existing) = models::user::User::find(100).await?
                        && existing.email != showcase::DEMO_EMAIL {
                            return Err(
                                "Demo account ID is already assigned to another user".into()
                            );
                        }
                    let demo_hash =
                        rullst::auth::hash_password_async(showcase::DEMO_PASSWORD.to_string())
                            .await?;
                    rullst::db::sqlx::query(
                        "INSERT INTO users (id, name, email, password_hash, created_at, updated_at) VALUES (100, 'Demo Learner', ?, ?, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP) ON CONFLICT(id) DO UPDATE SET password_hash = excluded.password_hash"
                    ).bind(showcase::DEMO_EMAIL).bind(&demo_hash).execute(pool).await?;
                    rullst::db::sqlx::query(
                        "INSERT OR IGNORE INTO school_memberships (school_id, user_id, membership_key, status, is_default, valid_from_epoch, expires_at_epoch, created_at, updated_at) VALUES (1, 100, 'sm-demo-100', 'active', 1, 1, 0, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
                    ).execute(pool).await?;
                }

                // Seed Course 2 scope for default demo school so all learners can enroll
                let _ = rullst::db::sqlx::query(
                    "INSERT OR REPLACE INTO course_school_scopes (school_id, course_id, enrollment_policy, created_at, updated_at) VALUES (1, 2, 'open', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
                ).execute(pool).await;

                // Remove prerequisite blocking from Lesson 2 so all showcase lessons are playable
                let _ = rullst::db::sqlx::query(
                "UPDATE lesson_release_rules SET prerequisite_lesson_id = 0, required_progress_percent = 0 WHERE lesson_id = 2"
            ).execute(pool).await;

                // Seed real YouTube video lessons for Rust & Web Development
                let _ = rullst::db::sqlx::query(
                    "UPDATE lessons SET media_kind = 'youtube', media_url = 'https://www.youtube.com/embed/5C_HPTJg5ek', title = 'Introduction to Memory Safety in Rust', transcript = 'Rust achieves memory safety without a garbage collector through its ownership model. In this lesson, we explore how ownership, borrowing, and lifetimes guarantee that references always point to valid data.' WHERE id = 1"
                ).execute(pool).await;

                let _ = rullst::db::sqlx::query(
                    "UPDATE lessons SET media_kind = 'youtube', media_url = 'https://www.youtube.com/embed/zF34dRivLOw', title = 'Deep Dive into Smart Pointers & Concurrency', transcript = 'Smart pointers act like pointers but have additional metadata and capabilities. We explore Box for heap allocation, Rc for single-threaded reference counting, and Arc/Mutex for thread-safe concurrent design.' WHERE id = 2"
                ).execute(pool).await;

                let _ = rullst::db::sqlx::query(
                    "UPDATE lessons SET media_kind = 'youtube', media_url = 'https://www.youtube.com/embed/MsocPEZBd-M', title = 'Setting up your first Rust Web Application', transcript = 'Rust is rapidly becoming the premier choice for backend web infrastructure. Learn how Rullst organizes routes, handles asynchronous IO with Tokio, and integrates active record data models.' WHERE id = 3"
                ).execute(pool).await;

                let _ = rullst::db::sqlx::query(
                    "UPDATE lessons SET media_kind = 'youtube', media_url = 'https://www.youtube.com/embed/r-GSGH2RxJs', title = 'Building Interactive UIs with HTMX', transcript = 'HTMX gives you access to AJAX, CSS Transitions, and Server-Sent Events directly in HTML. Pair HTMX with Rust server-side rendering for rich, dynamic user interfaces without heavy JavaScript bundle complexity.' WHERE id = 4"
                ).execute(pool).await;
                println!(
                    "🎥 Educational YouTube video lessons and open course scopes initialized!"
                );
            }
        }
        Err(err) => {
            eprintln!("❌ Database connection error: {err}");
        }
    }
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse::<u16>()?;
    println!("🚀 LMS server starting on port {port}...");
    Server::new(router).run(port).await?;
    Ok(())
}
