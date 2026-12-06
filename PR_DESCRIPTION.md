# Add LTI 1.3 tool provider (Deep Linking, SSO, NRPS, dynamic registration)

Closes #1697.

> **Heads-up for reviewers:** this was written without being able to run `cargo` (no access to crates.io in the authoring environment). The std-only modules (`encoding`, `roles`, `urls`, `pages`, `claims`, `content`) were compiled and unit tested in isolation (44 tests). The code that touches Tobira types (`mod.rs`, `platform.rs`, `deeplink.rs`, `nrps.rs`, `register.rs`, `keys.rs`, `config.rs`) has **not** been compiled or run. Expect to fix compile errors and to test against a real Moodle before merging. See "Known gaps" below.

## What this adds

Tobira can now be used as an LTI 1.3 / LTI Advantage tool by Moodle, Canvas, ILIAS, Blackboard and others.

- **Launch + SSO**: OIDC third-party-initiated login (`/~lti/login`), signed `id_token` launch (`/~lti/launch`), session creation, redirect to the linked video/series/playlist.
- **Deep Linking 2.0**: a server-rendered picker (search, kind filter, multi-select) that answers with a signed `LtiDeepLinkingResponse` containing `ltiResourceLink` items (or `link` items if that is all the platform accepts).
- **NRPS 2.0**: roster fetch with client-credentials + JWT assertion, `Link` header paging, stored in `lti_members`.
- **Roles**: LTI roles are mapped to Tobira roles (`ROLE_LTI_INSTRUCTOR`, ..., plus per-course `ROLE_LTI_COURSE_<id>`), with configurable extras.
- **Dynamic registration** (`/~lti/register`) and tool JSON (`/~lti/config`, for Canvas).
- **Iframe hand-off**: when cookies cannot be stored in an iframe, a one-time token continues the session in a new tab.

Docs: `docs/docs/setup/auth/user/lti.md`; config template updated.

## Design decisions

- **No new crates.** JWT handling is small and RS256-only (`none`/HMAC are rejected before anything else), built on `aws-lc-rs` that Tobira already uses; base64url/DER code is std-only and tested.
- **Picker is server-rendered HTML**, not React/Relay. It has to work in an LMS iframe without cookies, so Deep Linking state lives in a ticket signed with the tool key rather than in a session.
- **State and nonce are stored in the DB** (migration 52), single use, 10 minutes.
- **The redirect target after a launch is restricted to Tobira's own origin** (`urls::safe_target`).
- **User mapping**: `lti` (default; user built from the launch) or `opencast` (looks the user up via `/info/me.json` with `X-RUN-AS-USER`; this relies on Opencast allowing impersonation for the sync user and is the least verified part).
- LTI requires `auth.source = "tobira-session"` and is validated at startup.

## Files

- `backend/src/auth/lti/` (new): `mod.rs`, `config.rs`, `keys.rs`, `platform.rs`, `claims.rs`, `content.rs`, `deeplink.rs`, `nrps.rs`, `register.rs`, `roles.rs`, `urls.rs`, `encoding.rs`, `pages.rs`
- `backend/src/db/migrations/52-lti.sql`, `migrations.rs` (also enables the already present migration 51 entry)
- wiring: `auth/mod.rs`, `auth/config.rs`, `http/mod.rs`, `http/handlers.rs`
- docs: `docs/docs/setup/auth/user/lti.md`, `.../user/index.md`, `docs/docs/setup/config.toml`

## Known gaps

- Never compiled as a whole. Likely trouble spots: `aws-lc-rs` API details (`KeyPair::public_key().as_ref()` is assumed to be DER and handled for both RSAPublicKey and SPKI), `confique` defaults for the new nested structs, `Context` construction order.
- Not tested against a real Moodle/Canvas.
- `config.toml` was extended by hand following the generated format; please regenerate with `tobira write-config` and diff.
- No frontend changes: Tobira's UI does not show anything LTI specific. A "this series is linked in N courses" view is a possible follow-up.
- No Assignment and Grade Services (not applicable to Tobira).
- Some overlap with ongoing auth work (#1834, #1706) is possible; both touch `auth/`.
- Needs Rust tests for the glue code once it compiles (the pure parts are covered).

## Testing

```
# isolated (works without the Tobira dependencies)
cd backend/src/auth/lti && rustc --edition 2021 --test <harness including encoding, roles, urls, pages, claims, content>
```

Manual plan with Moodle 4.x: register via dynamic registration, add the tool to a course, pick a series, open it as a student, check roles in the DB (`user_sessions`), enable NRPS and inspect `lti_members`.
