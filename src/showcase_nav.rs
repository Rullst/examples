//! Shared navigation, footer and floating assistant of every showcase page.

use rullst::html;
use rullst::html::Markup;

/// The Rullst release this showcase is built with.
pub const RULLST_VERSION: &str = "13.1.0-rc.1";

const DISCORD_URL: &str = "https://discord.gg/2ntKFtsSjw";
const SHOWCASES: &[(&str, &str)] = &[
    ("Rullst Showcase", "https://showcase.rullst.win"),
    ("LMS Academy", "https://lms.rullst.win"),
    ("Portfolio", "https://portfolio.rullst.win"),
    ("SaaS", "https://saas.rullst.win"),
];
const PUBLIC_DEMO_USERNAME: &str = "rullst_demo";
const PUBLIC_DEMO_PASSWORD: &str = "RullstDemoAccess2026!";

/// One page of the showcase: route, menu label, one-line summary and group.
pub struct DemoPage {
    pub path: &'static str,
    pub label: &'static str,
    pub summary: &'static str,
    pub group: Group,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Web,
    Platform,
}

/// Every demo page, in menu order. The home page and the smoke tests use it too.
pub const DEMO_PAGES: &[DemoPage] = &[
    DemoPage {
        path: "/",
        label: "📝 Stories (Active Record)",
        summary: "A CSRF-protected form saves posts with the ORM's Active Record API.",
        group: Group::Web,
    },
    DemoPage {
        path: "/ui",
        label: "⚡ html! + htmx",
        summary: "Server-rendered fragments with @if, @for and @match, swapped in by htmx.",
        group: Group::Web,
    },
    DemoPage {
        path: "/posts/repository",
        label: "🔀 Repository queries",
        summary: "Parameterized SQL aggregation behind a repository, mapped to domain types.",
        group: Group::Web,
    },
    DemoPage {
        path: "/security-demo",
        label: "🛡️ Security",
        summary: "WAF, CSRF and secure headers, plus RASP, DLP, login jail and a honeypot.",
        group: Group::Platform,
    },
    DemoPage {
        path: "/ai-assistant",
        label: "🤖 AI guardrail",
        summary: "rullst-ai's prompt-injection filter and PII masking, with the offline mock provider.",
        group: Group::Platform,
    },
    DemoPage {
        path: "/pricing",
        label: "💳 Capital checkout",
        summary: "One-off checkouts with the Stripe and InfinitePay adapters in offline mock mode.",
        group: Group::Platform,
    },
];

fn external_links(links: &[(&'static str, &'static str)]) -> Markup {
    html! {
        @for (label, url) in links {
            <li><a href={*url} target="_blank" rel="noopener noreferrer">{*label}</a></li>
        }
    }
}

fn demo_links(group: Group, active_route: &str) -> Markup {
    html! {
        @for page in DEMO_PAGES.iter().filter(|page| page.group == group) {
            <li>
                <a href={page.path} class="showcase-demo-link" aria-current?={(page.path == active_route).then_some("page")} title={page.summary}>
                    <span class="showcase-demo-title">{page.label}</span>
                </a>
            </li>
        }
    }
}

fn brand() -> Markup {
    html! {
        <a href="/" class="showcase-brand" aria-label="Rullst Showcase home">
            <img src="/static/rullst.png" alt="" class="showcase-brand-img" />
            <span class="showcase-logo">RULLST</span>
            <span class="showcase-badge">"v13.1"</span>
        </a>
    }
}

/// Renders the header, the feature sidebar, the sandbox banner and the assistant.
pub fn render_showcase_nav(active_route: &str) -> Markup {
    let tenant_id =
        rullst::multitenant::current_tenant_id().unwrap_or_else(|| "community".to_string());

    html! {
        <header class="showcase-banner">
            <div class="showcase-banner-inner">
                {brand()}
                <button type="button" id="showcase-nav-toggle" class="showcase-nav-toggle" aria-controls="showcase-sidebar" aria-expanded="false">
                    <span aria-hidden="true">"☰"</span> All features
                </button>
                <span class="showcase-header-label">Explore the Rullst framework</span>
                <a href={DISCORD_URL} class="showcase-discord-btn" target="_blank" rel="noopener noreferrer">
                    Join the Rullst community on Discord <span aria-hidden="true">"↗"</span>
                </a>
            </div>
        </header>
        <aside id="showcase-sidebar" class="showcase-sidebar" aria-label="Rullst features">
            <div class="showcase-sidebar-header">
                {brand()}
                <button type="button" id="showcase-nav-close" aria-label="Close feature navigation">"×"</button>
            </div>
            <nav class="showcase-navigation" aria-label="All framework features">
                <div class="showcase-sidebar-group"><h2 class="showcase-menu-heading">Web and data</h2><ul class="showcase-link-list">{demo_links(Group::Web, active_route)}</ul></div>
                <div class="showcase-sidebar-group"><h2 class="showcase-menu-heading">Security, AI and billing</h2><ul class="showcase-link-list">{demo_links(Group::Platform, active_route)}</ul></div>
                <div class="showcase-sidebar-group"><h2 class="showcase-menu-heading">Developer tools</h2><ul class="showcase-link-list">
                    <li><a href="/studio" target="_blank" rel="noopener noreferrer">"🚀 Studio ↗"</a></li>
                    <li><a href="/nexus" target="_blank" rel="noopener noreferrer">"🛡️ Nexus admin ↗"</a></li>
                </ul></div>
                <div class="showcase-sidebar-group"><h2 class="showcase-menu-heading">Explore the showcases</h2><ul class="showcase-link-list">{external_links(SHOWCASES)}</ul></div>
                <p class="showcase-tenant">"Active tenant: "<strong>{tenant_id}</strong></p>
            </nav>
        </aside>
        <button type="button" id="showcase-nav-backdrop" class="showcase-nav-backdrop" aria-label="Close feature navigation" tabindex="-1" hidden></button>
        <script>{Markup::from_trusted(include_str!("../static/showcase-nav.js"))}</script>

        <div class="showcase-framework-banner">
            <span>"Rullst Showcase — built with " <strong>"Rullst " {RULLST_VERSION}</strong></span>
            <a href="https://rullst.github.io" target="_blank" rel="noopener noreferrer">"Discover the framework →"</a>
        </div>

        <div id="sandbox-notice-banner" class="sandbox-sub-banner">
            <div class="sandbox-sub-banner-content">
                <strong class="sandbox-badge">Sandbox access</strong>
                <div class="sandbox-credentials" role="group" aria-label="Public Nexus and Studio credentials">
                    <span class="sandbox-credential"><span class="sandbox-credential-label">"Username"</span><code>{PUBLIC_DEMO_USERNAME}</code></span>
                    <span class="sandbox-credential"><span class="sandbox-credential-label">"Password"</span><code>{PUBLIC_DEMO_PASSWORD}</code></span>
                </div>
            </div>
            <button type="button" class="sandbox-dismiss-btn" onclick="document.getElementById('sandbox-notice-banner').hidden=true" aria-label="Dismiss sandbox notice">"×"</button>
        </div>

        {render_floating_ai_copilot()}
    }
}

/// Shared footer for every public showcase page.
pub fn render_showcase_footer() -> Markup {
    let framework = external_links(&[
        ("Website", "https://rullst.github.io"),
        ("GitHub", "https://github.com/Rullst"),
    ]);
    let reading = external_links(&[
        ("Blogspot", "https://rullst.blogspot.com"),
        ("Daily.dev", "https://daily.dev/squads/rullst"),
        ("Dev.to", "https://dev.to/venelouis"),
        ("Hashnode", "https://rullst.hashnode.dev"),
        ("Substack", "https://substack.com/@rullst"),
    ]);
    let community = external_links(&[
        ("Discord", DISCORD_URL),
        ("Bluesky", "https://bsky.app/profile/rullst.bsky.social"),
        ("BiliBili", "https://www.bilibili.tv/en/space/1436672033"),
        ("Instagram", "https://instagram.com/rullst_official"),
        ("LinkedIn", "https://www.linkedin.com/company/rullst"),
        ("Reddit", "https://www.reddit.com/r/rullst"),
        ("Telegram", "https://t.me/rullst"),
        ("TikTok", "https://tiktok.com/@venelouis"),
        ("YouTube", "https://youtube.com/@Rullst_Official"),
        ("X", "https://x.com/venelouis"),
    ]);

    html! {
        <footer class="showcase-footer" aria-label="Rullst links and community">
            <div class="showcase-footer-inner">
                <div class="showcase-footer-intro">
                    <div>
                        <a href="https://rullst.github.io" class="showcase-footer-brand" target="_blank" rel="noopener noreferrer">RULLST</a>
                        <p>"Rullst Showcase — built with " <strong>"Rullst " {RULLST_VERSION}</strong></p>
                        <p class="showcase-footer-invite">Build with Rust. Share what you create. Meet the community.</p>
                    </div>
                    <a href={DISCORD_URL} class="showcase-discord-btn" target="_blank" rel="noopener noreferrer">
                        Join the Discord community <span aria-hidden="true">"↗"</span>
                    </a>
                </div>
                <nav class="showcase-footer-grid" aria-label="Explore Rullst">
                    <div><h2>Live showcases</h2><ul class="showcase-link-list">{external_links(SHOWCASES)}</ul></div>
                    <div><h2>Framework</h2><ul class="showcase-link-list">{framework}</ul></div>
                    <div><h2>"Read & learn"</h2><ul class="showcase-link-list">{reading}</ul></div>
                    <div class="showcase-footer-community"><h2>Connect</h2><ul class="showcase-link-list">{community}</ul></div>
                </nav>
                <p class="showcase-footer-note">Open source. Built with the Rullst framework.</p>
                <div class="showcase-footer-legal">
                    <a href="/privacy">Privacy notice</a>
                    <a href="/cookies">"Cookies & browser storage"</a>
                    <a href="mailto:officialrullst@gmail.com?subject=Privacy%20request">Privacy requests</a>
                </div>
            </div>
        </footer>
    }
}

/// The floating assistant (`/api/showcase-chat`); its markup is a static template.
fn render_floating_ai_copilot() -> Markup {
    let markup = include_str!("../static/showcase-copilot.html")
        .replace(
            "<!-- SHOWCASE_AI_PRIVACY -->",
            &crate::privacy::render_ai_choice("showcase-drawer-form").into_string(),
        )
        .replace("<!-- COPILOT_EXPAND -->", blueprint_ai::COPILOT_EXPAND)
        .replace("<!-- COPILOT_NOTICE -->", blueprint_ai::COPILOT_NOTICE)
        + "<script>"
        + blueprint_ai::COPILOT_SCRIPT
        + "</script>";
    // Only compile-time templates and `html!` output are joined above.
    Markup::from_trusted(markup)
}

/// The stylesheet served at `/static/showcase.css`.
pub fn shared_styles() -> String {
    [
        include_str!("../static/showcase-theme.css"),
        include_str!("../static/showcase-shell.css"),
        blueprint_ai::STYLES,
        blueprint_ai::COPILOT_STYLES,
    ]
    .concat()
}
