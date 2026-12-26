# Rullst framework findings

Investigated on 2026-09-16 against the published **12.0.0** crate sources.
This report separates framework findings from defects in this examples
repository. No framework crate or Cargo registry source was modified.

## RULLST-001 — Nexus stays offline when only Groq is configured

**Classification:** missing provider integration / configuration mismatch.
**Affected packages:** `rullst-nexus` and `rullst-ai` 12.0.0.
**Impact:** a blueprint's public assistant can use Groq successfully while the
native Nexus assistant reports offline mode in the same application.
**Evidence status:** confirmed by inspection of the published crate sources;
this report does not claim a completed authenticated reproduction on Azure.

### Cause and evidence

In `rullst-nexus/src/nexus/ai_chat.rs`, `detect_ai_provider()` checks these
environment variables:

- `GEMINI_API_KEY`
- `OPENAI_API_KEY`
- `ANTHROPIC_API_KEY`
- `OLLAMA_HOST`
- `OPENAI_BASE_URL`

It does not check `GROQ_API_KEY`. When none of the listed variables is present,
it returns `(false, "Offline Embedded Intelligence")`.

In the same file, `nexus_chat_query()` uses that boolean to decide whether to
call `rullst_ai::AiClient::auto()` or return the offline response. Consequently,
a valid Groq key alone never reaches the provider selection step.

There is a second integration gap:
`rullst-ai/src/ai/client.rs::AiClient::auto()` does not select a Groq provider
from `GROQ_API_KEY` either. Adding Groq only to Nexus's detection function
would therefore be insufficient.

The examples' public assistants were constructing
`OpenAiCompatibleProvider::try_cloud()` explicitly with the Groq endpoint,
key and model. That different configuration path explains why the public
chat worked while Nexus did not. This is not evidence of invalid credentials
or a Groq outage.

### Reproduction

1. Run a v12.0.0 application that mounts the native Nexus chat.
2. Configure a valid server-side `GROQ_API_KEY`, with `GROQ_MODEL` set to the
   intended Groq model. Leave the five variables listed above unset.
3. Confirm that an explicitly configured Groq-compatible client can answer a
   question in the application.
4. Sign in to Nexus and open `/nexus/chat`.
5. Submit a normal question through `/nexus/chat/query`.

**Actual result, as determined by the implementation:** Nexus selects its
offline response branch despite the application's configured Groq integration.

**Expected integration behavior:** Nexus should accept the application's
explicitly configured AI client, or use the same supported provider resolver
as the public assistant. Merely detecting an environment variable should not
be described as proof that the provider is reachable.

### Suggested framework correction

Prefer an explicit Nexus builder hook for an application-supplied `AiClient`,
so provider configuration is not independently inferred by each panel.
Alternatively, centralize provider selection and implement Groq consistently
in both configuration detection and `AiClient::auto()`.

Keep administrator authentication and authorization in front of inference.
Preserve guardrails, bounded input/output, timeouts, usage limits, sanitized
rendering and generic provider-error responses. Never send credentials or
private database records to the model as part of automatic panel context.

Suggested regression coverage:

- Groq-only configuration selects the intended compatible provider.
- Missing credentials produce an explicitly offline/unconfigured state.
- A configured but unreachable provider produces a generic unavailable state.
- Unauthenticated and cross-origin requests cannot trigger inference.
- Provider output containing Markdown and hostile HTML renders safely.

### Application workaround implemented here

`crates/blueprint-ai` explicitly creates the Groq-compatible client and shares
that configuration between the public chats and the application-owned Nexus
and Studio assistants. The panel routes are protected by
`NexusAuthPolicy::protect_router()`. This avoids changing a published framework
package and does not imply that RULLST-001 has been fixed upstream.

## Related observation — Studio intentionally has no connected AI client

`rullst-studio/src/ai_playground.rs::render_ai_playground_html()` deliberately
renders an informational integration page in 12.0.0. Its text says that no AI
client is connected and asks applications to expose their own authenticated,
authorized and rate-limited endpoint. The corresponding handler is
`src/data_browser/handlers/ai.rs::handle_studio_tools_ai()`.

This is an explicit framework limitation, **not a failed inference request or
an accidental provider regression**. The examples needed an application-level
integration. The new assistant supplies it at the existing `/studio/ai` URL.

## Not framework defects

- The bilingual English/Portuguese administrative copy and floating Nexus/Studio
  AI launcher were added by `crates/blueprint-ai`; they are not rendered by the
  published framework. The examples now use English-only panel chrome, inject no
  floating launcher, and instruct the model to reply only in the question's
  language (any language), without a second-language duplicate.
- The admin assistant's browser-visible `Access denied` response came from the
  examples' application-owned request boundary and error mapping, not from the
  native v12 AI implementation. Its strict Origin/Host comparison was unsuitable
  behind the deployed proxy. The integration now uses Rullst's double-submit CSRF
  middleware plus Fetch Metadata and a custom header, and deployment verification
  exercises the real JavaScript flow in headless Chromium.
- Missing `blueprint-ai` during the container dependency-cooking stage: all
  three GitHub image builds for commit `0ef2434` failed on 2026-09-16 with
  `failed to read /app/crates/blueprint-ai/Cargo.toml`. Tests passed, but Azure
  deployment never ran. This is an examples-level packaging regression, not
  a framework defect; the standalone path dependency must be copied before
  `cargo chef cook`. This explains why the online sites still showed old UI.
- Literal `**bold**` and `### headings` in public chat: the examples escaped
  model output and replaced newlines with `<br/>`, without parsing Markdown.
- Public display of upstream provider error details: implemented by the
  examples' chat handlers.
- Hand-written Studio authentication and fallback administrator passwords:
  implemented by the examples, not by the Nexus policy now used for the panels.
- Unescaped database fields in offline LMS/Portfolio chat templates: an
  examples-level HTML-injection risk. All offline fragments now pass through
  the shared sanitizer; the LMS controller also escapes catalog text.

Deployment and verification status are reported separately; this document
records source findings and must not be read as proof that Azure is updated.

## RULLST-003 — Shield blocks legitimate machine clients by default

**Classification:** default WAF false positive / operational availability.
**Affected package:** `rullst-core` 12.0.0.
**Evidence status:** confirmed from the published source and an HTTPS
reproduction against the deployed SaaS staging application on 2026-09-17.

### Cause and evidence

`rullst-core/src/config.rs::default_user_agent_blocklist()` includes generic
HTTP clients such as `curl`, `wget`, `python-requests` and `go-http-client`.
`rullst-core/src/security/waf.rs::waf_middleware()` applies substring matching
to the `User-Agent` header before routing the request. A match returns HTTP 403
with `Access Denied: Suspicious User-Agent blocked by Rullst Shield WAF.`

The production-mode SaaS application exposes `GET /healthz` for deployment and
database-readiness verification. Its GitHub Actions deployment used `curl` and
received this framework-generated 403 even though the Azure revision was
provisioned, healthy and running. The WAF therefore caused the deployment to
be reported as unavailable after a successful application start.

Blocking a generic client identifier is also not a reliable bot boundary: an
abusive client can send a different `User-Agent`, while legitimate probes,
API consumers and command-line diagnostics are denied by default.

### Reproduction

1. Start a v12.0.0 server with the default security configuration and a public
   `GET /healthz` route.
2. Send `curl https://application.example/healthz`.
3. Observe HTTP 403 and the Rullst Shield suspicious-agent response.
4. Repeat the same request with a non-blocklisted `User-Agent` and observe that
   the request reaches the route.

**Expected behavior:** default security policy should not classify standard
HTTP libraries as malicious solely from a forgeable header. Applications must
be able to expose narrowly scoped health and API routes to authenticated or
rate-limited machine clients without disabling unrelated WAF protections.

### Suggested framework correction

Remove generic HTTP libraries from the default blocklist. Keep known crawler
policy configurable, and use route-aware authentication, authorization, rate
limits, request validation and behavioral controls for machine traffic. If a
route exemption mechanism is introduced, require exact paths and methods and
do not exempt request-body or signature validation for sensitive endpoints.

Suggested regression coverage:

- default `curl`, `wget`, Python and Go clients can reach a benign GET route;
- configured crawler entries are still rejected case-insensitively;
- health-route access does not weaken CSRF, webhook-signature or body checks;
- an application override can add and remove exact blocklist entries.

### Application workaround implemented here

The SaaS deployment probe now sends the explicit
`Rullst-SaaS-Deployment-Healthcheck/1.0` identifier. This restores deployment
verification without disabling Shield, but it does not fix the overly broad
framework default or turn `User-Agent` matching into an authentication control.

## RULLST-004 — No CSRF exception contract for authenticated machine endpoints

**Classification:** security API gap / machine-to-machine availability.
**Affected package:** `rullst-core` 12.0.0.
**Evidence status:** confirmed by source integration and an HTTPS reproduction
against the deployed SaaS production application on 2026-09-18.

### Cause and evidence

Rullst v12 exposes `security.csrf_signed_webhook_paths` as the application
configuration mechanism for exact POST paths that cannot present a browser
double-submit CSRF token. It does not expose a semantically general exception
for non-cookie machine-to-machine routes that authenticate with another strong
request-bound credential, such as an authorization Bearer token or an mTLS
identity.

The SaaS production reconciliation route accepts no cookie-based authority and
requires an independent 32-200 character random Bearer token using a
constant-time comparison. A scheduled GitHub Actions POST with the exact token
was nevertheless rejected by the framework with HTTP 403 before the route
handler ran. The signed Stripe webhook path, which was listed in
`csrf_signed_webhook_paths`, reached its handler and returned the expected HTTP
401 when tested without a signature. Adding same-origin `Origin` and
`Sec-Fetch-Site` headers did not allow the reconciliation request through.

### Reproduction

1. Create a POST route protected exclusively by an exact Bearer token and do
   not grant it any cookie-authenticated capability.
2. Call it from a scheduled server-side client with the correct token.
3. Observe HTTP 403 before the route handler executes.
4. Add the route to `csrf_signed_webhook_paths` and observe that the request can
   reach its own authentication boundary.

**Expected behavior:** applications should be able to declare an exact path and
HTTP method as a non-browser, non-cookie endpoint while retaining all other WAF,
body-limit, authorization and rate-limit controls. The API should describe the
required compensating authentication instead of misclassifying every exception
as a signed webhook.

### Suggested framework correction

Add a typed, exact-method CSRF policy for machine endpoints, for example an
explicit router layer or configuration entries that distinguish signed
webhooks, Bearer-authenticated jobs and mTLS callbacks. Reject wildcard paths,
require applications to attach their authentication middleware, and keep the
current fail-closed default for ordinary form and cookie-authenticated routes.

Suggested regression coverage:

- an unlisted machine POST remains blocked without a valid CSRF token;
- an exact Bearer-authenticated POST can reach its handler when explicitly
  declared and still rejects missing or incorrect credentials;
- an exception for one method or path does not exempt siblings;
- signed webhooks continue to require their provider signature; and
- browser form routes retain double-submit and Fetch Metadata enforcement.

### Application workaround implemented here

The SaaS blueprint lists the exact `/billing/reconcile` path alongside the
Stripe webhook in `csrf_signed_webhook_paths`. The reconciliation handler does
not use cookies and still requires the independent high-entropy Bearer token in
constant time. This is a narrowly scoped v12 workaround, not a claim that the
framework API gap is fixed.

## RULLST-005 — Mail sanitizer corrupts password-reset action URLs

**Classification:** functional security defect / account-recovery blocker.
**Affected package:** `rullst-mail` 12.0.0.
**Evidence status:** confirmed by source inspection and pipeline reproduction.

### Cause and evidence

`rullst-mail/src/pipeline.rs::DeliveryPipeline::prepare()` passes every message
through `Message::sanitize_secrets()`. The redactor in
`rullst-mail/src/security.rs` replaces text following markers that include
`token=`. This runs on the subject, HTML body and text body, so an intentional
password-reset link such as `/reset?token=abc123` becomes
`/reset?token=[REDACTED]` before the provider receives it.

The package's own `MailFactory::fake_password_reset()` test uses
`https://app.com/reset?token=123`, but verifies only factory output and never
runs that output through the mandatory delivery pipeline. The two individually
passing behaviors are therefore incompatible in a real delivery.

### Reproduction

1. Build a message with `MailFactory::fake_password_reset()` and a URL that
   contains `?token=abc123`.
2. Pass the message to `DeliveryPipeline::prepare()`.
3. Inspect the prepared HTML or text body.
4. Observe that the action URL now contains `token=[REDACTED]` and cannot be
   used to recover the account.

**Expected behavior:** an explicitly typed password-reset action URL must reach
the recipient intact, while accidental credentials in arbitrary content and
provider errors remain redacted.

### Suggested framework correction

Use a typed action-link field or context-aware structured sanitizer instead of
matching every `token=` substring in the complete rendered body. Keep the
fail-closed secret scanner for untrusted free-form fields. Add a regression test
that routes `MailFactory::fake_password_reset()` through
`DeliveryPipeline::prepare()`, verifies the exact usable link and separately
proves that unrelated API keys and passwords are still redacted.

### Application workaround planned here

The SaaS recovery flow will use a high-entropy `#code=...` URL fragment, remove
it from browser history immediately and submit it only in the protected reset
form. This avoids the broken marker and keeps the code out of ordinary HTTP URL
logs. It does not repair the framework and must be removed or reevaluated once
the upstream pipeline has a typed action-link contract.

The complete Rullst Mail improvement proposal and acceptance criteria are in
[`saas-improvements-needed.md`](saas-improvements-needed.md), section
**Rullst Mail and account-lifecycle improvements**.

## RULLST-002 — SaaS/Capital live-payment contract defects

The v12.0.0 SaaS generator and Capital adapters have confirmed payment defects
that should not be collapsed into a broad claim of "11 supported gateways."
They include a hard-coded Lemon Squeezy store ID, stale Paddle and Polar
checkout contracts, insufficient Stripe checkout-to-local-user binding, an
HTTP 307 checkout handoff, a generated live portal route backed only by an
unsupported operation, an invalid Wise transfer flow, missing checkout
idempotency, provider-less generated billing records and non-atomic generated
webhook persistence. The generated Windows Cargo configuration also forces the
now-unsupported `/DEBUG:FASTLINK` option and triggers linker warning LNK4315.
The deployable binary scaffold also ignores `Cargo.lock` and builds its
container without `--locked`, so dependency resolution is not reproducible.

The complete evidence, capability boundaries, low-value test constraints and
acceptance criteria are maintained in
[`saas-improvements-needed.md`](saas-improvements-needed.md), findings
**SAAS-001** through **SAAS-015**. This now also records that the v12
`strict-postgres` feature graph still activates the default ORM backend set,
including SQLite and MySQL, instead of remaining backend-exclusive, and that
the hosted Stripe checkout API has no one-time purchase mode. It also records
that the Stripe signature verifier checks only the last `v1` value, which can
reject a valid event while endpoint secrets overlap during rotation. The
hardened example under `blueprints/saas` contains application workarounds and
does not mean the published framework defects have been fixed upstream.

## Rullst 13.1.0-rc.1 — 17/12/2026

Found while upgrading `blueprints/saas` and `blueprints/portfolio` (from
13.0.0-rc.2), `crates/blueprint-ai` (from 13.0.0-rc.2) and `blueprints/lms`
(from 12.3.0) with the published `cargo-rullst` 13.1.0-rc.1 binary. Each app
was checked with `cargo check`, `cargo clippy --all-targets -- -D warnings` and
`cargo test`, then served locally with the default behavior and with
`[app] behavior = "13.1"`. The root Showcase was then rebuilt from 12.3.0
on 13.1.0-rc.1 (findings under "Showcase rebuild" below).

**Status in 13.1.0-rc.2 (25/12/2026):** #1006, #1007, #1012, RULLST-006
(#1010), RULLST-007 and RULLST-008 (#1015) are fixed, and from #1011 the hidden
findings are listed by rule and a library gets no `[app] behavior` advice.
Showcase, Portfolio and LMS now set `behavior = "13.1"` and exempt their chat
and free-text fields with `[security] waf_body_exempt_fields`. The direct
`axum` dependency is gone: `rullst::body`, `rullst::middleware::map_response`
and `rullst::routing::AxumRouter` replace it. The upgrade itself found no new
framework error.

**Status in 13.1.0 (26/12/2026):** the four applications use the published
packages. `cargo rullst upgrade --dry-run --from 13.1.0-rc.2` reports no required
change in any of them and found no new framework error.

Already reported upstream and only referenced here:

- Rullst #1006: the upgrade report links the 12.1.0 section of the v13
  migration guide for a 13.0 project. The SaaS report has the same link
  ("findings link to rows of the v13 migration guide").
- Rullst #1007: the WAF body rules refuse code-like free text, and the only
  remedy is a per-path exemption. With `behavior = "13.1"`, a question such as
  `What does window.onload = init do?` or one quoting an inline `<svg>` sent to
  the Portfolio `/api/chat` assistant or the LMS `/api/lms-chat` tutor is
  logged by `rullst::security::waf` as refused in staging and production
  (`rule="body-signature"`). Portfolio and LMS therefore stay on behavior 13.0;
  SaaS opts in. The rebuilt Showcase hits the same refusals on its assistant
  (`/api/showcase-chat`), AI guardrail (`/ai-assistant/inspect`) and story
  (`/posts`) forms, so it also stays on 13.0; `src/tests.rs` asserts both
  behaviors so the setting can change once the issue is fixed.

### RULLST-006 — The upgrade checklist for a 13.0.0-rc.2 project is the rc.1 one

Issue: https://github.com/Rullst/Rullst/issues/1010

**Classification:** wrong documentation link in the upgrade tool.
**Affected package:** `cargo-rullst` 13.1.0-rc.1
(`src/generators/build/upgrade/report.rs`, `checklist()`).
**Impact:** the checklist an rc.2 project is sent to describes the changes it
already has, and neither the rc.2 → 13.0.0 nor the 13.0 → 13.1 section (the
one that explains `[app] behavior = "13.1"`) is linked.

#### Cause and evidence

`checklist()` maps every `13.0.0-rc.N` with `N >= 1` to `RC1_CHECKLIST`
(`upgrading-an-rc1-application-to-rc2`). There is no constant for the guide's
"Upgrading an rc.2 application to 13.0.0" or "Upgrading a 13.0 application to
13.1" sections. This is a separate path from #1006, which covers a 13.0.0
project (no prerelease) falling back to the 12.1.0 table.

#### Reproduction

1. Use a project pinned to `=13.0.0-rc.2` (here `blueprints/saas`).
2. Run `cargo rullst upgrade --dry-run` with the 13.1.0-rc.1 CLI.
3. The plan ends with
   `Migration guide: https://rullst.github.io/Rullst/book/migration-v13.html#upgrading-an-rc1-application-to-rc2`,
   and `report.md` says "Checklist for this project's Rullst version:" with
   the same rc.1 → rc.2 link.

**Expected behavior:** an rc.2 project links the rc.2 → 13.0.0 section, and,
when the target is 13.1 or later, the 13.0 → 13.1 section as well.

#### Suggested framework correction

Add a constant for each later section, map `rc.2` (and any later 13.0
prerelease) to the rc.2 → 13.0.0 checklist, and append the 13.0 → 13.1
section whenever the target is 13.1 or newer. Fix it together with #1006, in
the same function, and add a test per prerelease (`rc.1`, `rc.2`, `13.0.0`).

### Related observations (improvements, not defects)

Issues: https://github.com/Rullst/Rullst/issues/1011 (the upgrade report) and
https://github.com/Rullst/Rullst/issues/1012 (the WAF documentation).

- **Hidden earlier findings concealed a real break.** For an rc.2 project the
  tool applies only rules introduced after rc.2 and prints `findings hidden: 29`.
  One hidden finding, `V13-TEXT-TIMESTAMPS`, is real for the SaaS example: on a
  fresh PostgreSQL database (where `timestamps()` creates `TIMESTAMPTZ` since
  13.0.0-alpha.3) registration fails with `column "created_at" is of type
  timestamp with time zone but expression is of type text`. The deployed
  database still has the `TEXT` columns that v12 created, so production is not
  affected; local smoke tests ran on a copy with those `TEXT` columns. Suggest
  listing the rule IDs of hidden findings (or at least hidden must-change and
  model/schema findings) so a maintainer can decide whether to rerun with
  `--all-rules`.
- **Behavior advice for a library crate.** `cargo rullst upgrade` in
  `crates/blueprint-ai`, a library without `Rullst.toml`, prints the
  `[app] behavior` section and asks to set `behavior = "13.1"` in
  `Rullst.toml`. That setting belongs to the application that runs the server;
  suggest omitting it when the crate has no `Rullst.toml` and no binary target.
- **Studio's layout helper is still `String`-typed.**
  `rullst::studio::data_browser::studio_layout(content: String, …) -> String`
  does not take the `Markup` that `html!` returns, so the LMS needed
  `content.into_string()`. `V13-HTML-MARKUP-RETURN` flagged the page helpers
  but not this call site; the compiler did. Suggest an overload that accepts
  `Markup`.
- **13.1 WAF note is imprecise for bodies.** The behavior summary lists
  numeric character references and a second percent-decoding pass among rules
  that "also refuse ordinary content such as ... an already-encoded URL". The
  WAF decodes them and then inspects the result (`waf/entities.rs`,
  `waf/text.rs`), so form bodies containing `Tom &#38; Jerry` or
  `already%2520encoded` produced no warning in development, while
  `window.onload = init` and `<svg` did. Suggest naming examples that actually
  trigger.

### Showcase rebuild

`cargo rullst upgrade --dry-run --all-rules` on the rebuilt Showcase reports 0
must-change and 6 review findings. Two of them are false positives of the
upgrade rules; the others are expected (no `nexus-ai` feature because
`crates/blueprint-ai` provides the assistants, SQLite WAL not enabled, and
the `Referrer-Policy: no-referrer` notes).

### RULLST-007 — Upgrade rule flags any argument-less `.build()` in a file that mentions Nexus

Issue: https://github.com/Rullst/Rullst/issues/1015

**Classification:** false positive in the upgrade tool (review level).
**Affected package:** `cargo-rullst` 13.1.0-rc.1
(`src/generators/build/upgrade/rules/alpha6_deprecated.rs`, `method_rule`).
**Impact:** a correct file is reported as
`V13-NEXUS-INFALLIBLE-BUILD-REMOVED` ("on a Nexus builder this call no longer
compiles"), which sends the maintainer looking for a Nexus builder that is not
there. Low: review findings do not block the upgrade.

#### Cause and evidence

`method_rule` returns the rule for a method named `build` or `into_router`
with no arguments whenever the file's text contains `Nexus`. Any other
builder in the same file matches, such as Tokio's
`tokio::runtime::Builder::new_multi_thread().enable_all().build()`.

#### Reproduction

1. In a project on 13.1.0-rc.1, create `src/lib.rs` containing
   `use rullst::nexus::NexusAuthPolicy;` and
   `fn rt() -> std::io::Result<tokio::runtime::Runtime> { tokio::runtime::Builder::new_current_thread().build() }`.
2. Run `cargo rullst upgrade --dry-run --all-rules`.
3. The plan lists `REVIEW src/lib.rs:… [V13-NEXUS-INFALLIBLE-BUILD-REMOVED]`
   for the Tokio call.
   Observed on the Showcase's `src/tests.rs:16`, a Tokio runtime builder in
   a test file that names `rullst::nexus::NexusAuthPolicy`.

**Expected behavior:** no finding, because the receiver is not a Nexus
builder.

#### Suggested framework correction

Report the call only when the receiver chain starts at `Nexus::new`/
`Nexus::builder` (or a binding initialized from one), using the method
call's receiver expression; at minimum, skip chains whose root path is not
`Nexus`.
Add a negative test with a Tokio runtime builder in a file that imports
Nexus.

### RULLST-008 — Upgrade rule ignores a `.gitignore` negation of `Cargo.lock`

Issue: https://github.com/Rullst/Rullst/issues/1015

**Classification:** false positive in the upgrade tool (review level).
**Affected package:** `cargo-rullst` 13.1.0-rc.1
(`src/generators/build/upgrade/rules/files.rs`, the `CARGO_LOCK_IGNORED`
check).
**Impact:** a repository that ignores nested lock files but re-includes the
application's own (`!/Cargo.lock`) is told that builds "may resolve untested
versions", although `git check-ignore Cargo.lock` reports the file as
tracked. Low: review level.

#### Cause and evidence

The rule reports every line equal to `Cargo.lock`, `/Cargo.lock` or
`**/Cargo.lock` and never looks at later lines, so a following `!/Cargo.lock`
(or `!Cargo.lock`) does not clear it.

#### Reproduction

1. Write a `.gitignore` with `Cargo.lock` on one line and `!/Cargo.lock`
   on a later line, and commit `Cargo.lock`.
2. Run `cargo rullst upgrade --dry-run --all-rules`.
3. The plan lists `REVIEW .gitignore:… [V13-CARGO-LOCK-IGNORED]`.

**Expected behavior:** no finding when the root `Cargo.lock` is re-included.

#### Suggested framework correction

Evaluate the patterns in order, as Git does, and report only when the last
matching pattern for the root `Cargo.lock` ignores it (or ask
`git check-ignore -q Cargo.lock` when the project is a Git work tree). Add a
test with the negation.

### Not framework defects

- The LMS panicked at startup with `Overlapping method route. Handler for
  GET /cache already exists`: the app routed `/cache` and Studio assets on top
  of `rullst::studio::data_browser::router()`, which already nests `/cache`
  (also in the published 12.3.0 source). The same collision was removed from
  Portfolio earlier; the LMS now lets Studio serve these routes.
- LMS Clippy findings (`collapsible_if`, `useless_format`,
  `too_many_arguments`, `items_after_test_module`) are application code.
