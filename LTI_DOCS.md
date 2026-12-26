---
sidebar_position: 3
---

# LTI 1.3 (Moodle, Canvas, ILIAS, ...)

> ```toml
> auth.source = "tobira-session"
>
> [auth.lti]
> enabled = true
> public_url = "https://video.example.org"
> ```

Tobira can act as an **LTI 1.3 tool** (LTI Advantage). Learning platforms such as Moodle, Canvas, ILIAS, Blackboard or Open edX can then:

- **sign users in** to Tobira with one click (Single Sign-On from the course),
- let teachers **pick videos, series or playlists** from Tobira while building a course (Deep Linking 2.0), which creates real course activities,
- hand Tobira the **roles** of the user and the **course roster** (Names and Role Provisioning Services, NRPS), so content can be shared with "everybody in this course" without anyone maintaining groups by hand.

It does **not** replace your normal login. Users who open Tobira directly use whatever you configured under `auth.session`. LTI only adds a second way in.

:::caution
LTI creates Tobira sessions, so it requires `auth.source = "tobira-session"`.
Tobira refuses to start if LTI is enabled with another source.
:::


## How it works

```
 Teacher / student            Moodle                         Tobira
        |  click activity       |                               |
        |---------------------->|  GET /~lti/login (OIDC)       |
        |                       |------------------------------>|
        |                       |   redirect to /mod/lti/auth   |
        |<----------------------+-------------------------------|
        |  POST /~lti/launch (signed id_token, form_post)       |
        |------------------------------------------------------>|
        |   verify signature, nonce, deployment -> create session
        |<------------------ 303 to /!s/:<series> --------------|
```

Tobira verifies the signature of every launch (RS256 only, against the key set of the platform), the issuer, audience, expiry, `nonce`, deployment and LTI version.
The `state` and `nonce` of a login are stored in the database, used once and expire after ten minutes.

| Endpoint | Purpose |
| --- | --- |
| `/~lti/login` | OIDC login initiation (GET or POST) |
| `/~lti/launch` | Receives the signed launch (resource links and Deep Linking requests) |
| `/~lti/jwks` | Public key set of the tool |
| `/~lti/config` | Tool description as JSON (for platforms that import a tool configuration, e.g. Canvas) |
| `/~lti/register` | Dynamic registration (optional, see below) |
| `/~lti/deeplink` | The content picker used by Deep Linking |
| `/~lti/enter` | Used when a launch from an iframe continues in a new tab |

All of them are below `public_url`, so nothing besides your usual reverse proxy setup is needed.


## Setup in four steps

### 1. Generate a tool key

Tobira signs messages to the platform (Deep Linking responses, NRPS requests) with an RSA key.

```sh
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out /etc/tobira/lti-key.pem
chown tobira /etc/tobira/lti-key.pem && chmod 600 /etc/tobira/lti-key.pem
```

Without `tool_key`, Tobira creates a fresh key on every start and logs a warning. That is fine for a first test, but all Deep Linking pages that are open during a restart stop working, and platforms that cache the key set will complain.
Several Tobira instances behind a load balancer have to use the **same** key.

### 2. Enable LTI

```toml
[auth]
source = "tobira-session"

[auth.lti]
enabled = true
public_url = "https://video.example.org"
tool_key = "/etc/tobira/lti-key.pem"
```

Run `./tobira check` afterwards; it validates the LTI configuration as well.
The database tables are created by the normal migration (`./tobira db migrate`).

### 3. Register Tobira in your platform

Either use [dynamic registration](#dynamic-registration) (recommended, fewest steps) or [configure it by hand](#manual-configuration-moodle).

### 4. Make sure users have a usable name

Tobira needs a username for every launch. With `username_source = "custom"` (the default), the platform has to send a custom parameter named `username`.
Dynamic registration sets that up for Moodle (`username=$User.username`); when configuring by hand you add it yourself.
Other platforms usually send `preferred_username`; set `username_source = "preferred-username"` for those.


## Dynamic registration

With dynamic registration the administrator of the platform pastes **one URL** and everything else (client ID, deployment, URLs, keys) is exchanged automatically.

```toml
[auth.lti.dynamic_registration]
mode = "token"
token = "a-long-random-secret"   # at least 16 characters
```

Registration URL:

```
https://video.example.org/~lti/register?token=a-long-random-secret
```

In **Moodle** (4.1+): _Site administration > Plugins > Activity modules > External tool > Manage tools_ (German: _Website-Administration > Plugins > Aktivitäten > Externes Tool > Tools verwalten_). Paste the URL into the field **Tool URL** and click **Add LTI Advantage**. Review the tool, activate it, done.

In **Canvas**: _Admin > Developer Keys > + Developer Key > LTI Registration_, then paste the URL. (Alternatively use `/~lti/config` with "Paste JSON".)

Remove the `token` or set `mode = "off"` once everything is registered. Registered platforms are stored in the database table `lti_platforms`; manually configured ones are read from the config file.

:::note
Tobira only accepts a registration if the issuer lives on the same origin as the configuration URL, and all URLs in it use HTTPS.
:::


## Manual configuration (Moodle)

If dynamic registration is not an option, create the tool in Moodle by hand and then tell Tobira about Moodle.

**In Moodle** (_Manage tools > configure a tool manually_):

| Moodle field | Value |
| --- | --- |
| Tool name | `Videoportal` |
| Tool URL | `https://video.example.org/` |
| LTI version | LTI 1.3 |
| Public key type | Keyset URL |
| Public keyset | `https://video.example.org/~lti/jwks` |
| Initiate login URL | `https://video.example.org/~lti/login` |
| Redirection URI(s) | `https://video.example.org/~lti/launch` |
| Custom parameters | `username=$User.username` |
| Tool configuration usage | Show in activity chooser and as a preconfigured tool |
| Default launch container | New window (recommended) or Embed |
| Supports Deep Linking | yes |
| Content Selection URL | `https://video.example.org/` |
| IMS LTI Names and Role Provisioning | _Use this service to retrieve members' information_ (only needed for rosters) |
| Share launcher's name / email | Always |

Save. Moodle now shows a **Tool configuration details** dialog with the values Tobira needs:

```toml
[[auth.lti.platforms]]
name           = "Moodle (Universität Beispielstadt)"
issuer         = "https://moodle.uni-beispielstadt.de"   # "Platform ID"
client_id      = "xE1abCdEfGh2iJk"                       # "Client ID"
deployment_id  = "2"                                     # "Deployment ID"
auth_login_url = "https://moodle.uni-beispielstadt.de/mod/lti/auth.php"
keyset_url     = "https://moodle.uni-beispielstadt.de/mod/lti/certs.php"
token_url      = "https://moodle.uni-beispielstadt.de/mod/lti/token.php"   # for NRPS
```

Restart Tobira, then add an _External tool_ activity to a course, or use the tool in the editor (see below).

:::tip
`issuer` is compared **verbatim**. No trailing slash unless Moodle sends one. If launches fail with "`iss` does not match", compare with the `Platform ID` shown by Moodle character by character.
:::


## Deep Linking: picking content

When a teacher adds the tool in Moodle (_Add an activity or resource > Videoportal_, or via the editor's tool button), Moodle opens Tobira's **content picker**:

- search by title, filter by videos / series / playlists,
- tick one or many items (or exactly one if the platform wants a single item),
- confirm, and Moodle creates one activity per item.

The picker only ever lists what the teacher may read: the search applies the same read ACLs as the rest of Tobira, based on the roles Tobira derived from the launch. Items ticked on one search result page are kept when the teacher searches again.

Each created activity is a normal LTI resource link carrying a custom parameter `tobira=series:<opencast-id>` (or `video:` / `playlist:`). When a student opens the activity, Tobira logs them in and lands directly on `/!s/:<opencast-id>`, `/!v/:<id>` or `/!p/:<id>`.

If a platform only accepts plain links (`accept_types = ["link"]`), Tobira answers with a link instead.

```toml
[auth.lti.deep_linking]
max_items = 50        # per selection
presentation = "window"   # or "iframe", used if the platform allows both
iframe_height = 600
```

:::info Who may pick content?
Only users with a teaching role (Instructor, Teaching Assistant, Content Developer) or a platform administrator can start a Deep Linking selection. A learner who somehow triggers one is turned away.
:::


## Users and roles

### Username

`username_source` decides which claim becomes the Tobira username:

| Value | Claim | Typical platform |
| --- | --- | --- |
| `"custom"` (default) | custom parameter named by `username_custom_param` (default `username`) | Moodle |
| `"preferred-username"` | `preferred_username` | Canvas, Blackboard, ILIAS |
| `"email"` | `email` | – |
| `"sub"` | `sub` (opaque, platform-internal) | last resort |

It can be overridden per platform with `username_source` inside `[[auth.lti.platforms]]`.
If the platform sends a custom parameter that was not substituted (still starts with `$`), the launch is rejected with a hint in the log.

### User mapping

```toml
[auth.lti]
user_mapping = "lti"       # default
# user_mapping = "opencast"
```

- **`lti`**: the user is built from the launch alone. The user role becomes `ROLE_USER_<USERNAME>`, plus the roles listed below. Simple and does not need Opencast to know the user.
- **`opencast`**: Tobira asks Opencast for the user (`/info/me.json`, acting as that user with the credentials from `[opencast]`, via `X-RUN-AS-USER`) and combines Opencast's roles with the LTI roles. Use this if teachers already have Opencast roles (uploading, Studio). The user must exist in Opencast, otherwise the launch is rejected. This requires an Opencast that allows impersonation by the sync user.

### LTI roles become Tobira roles

For every LTI role in the launch, Tobira adds a role. The LTI role URNs are normalised, so `…membership#Instructor`, `…membership/Instructor#Instructor` and the institution/system variants all map to the same name.

| LTI role | Tobira role | Extra roles from |
| --- | --- | --- |
| Instructor, Teaching Assistant, Content Developer | `ROLE_LTI_INSTRUCTOR`, `ROLE_LTI_TEACHING_ASSISTANT`, `ROLE_LTI_CONTENT_DEVELOPER` | `instructor_extra` |
| Learner | `ROLE_LTI_LEARNER` | `learner_extra` |
| Mentor | `ROLE_LTI_MENTOR` | – |
| Administrator (incl. system and institution administrator) | `ROLE_LTI_ADMINISTRATOR` | `administrator_extra` |

With `course_roles = true` (default), roles for the launching course are added as well. For a Moodle course with ID `4711` a student gets:

```
ROLE_LTI_LEARNER
ROLE_LTI_COURSE_4711_LEARNER
ROLE_LTI_COURSE_4711
```

Put `ROLE_LTI_COURSE_4711` in the read ACL of a series or event in Opencast, and exactly the people who open Tobira from that course can see it. No group maintenance needed.

```toml
[auth.lti.roles]
prefix = "ROLE_LTI_"
instructor_extra = ["ROLE_UPLOAD"]    # let teachers upload (see auth.roles)
learner_extra = []
administrator_extra = []
course_roles = true
```

Characters in course IDs that are not `A-Z a-z 0-9 - _` are replaced by `_`.

:::caution
Anything in `*_extra` is granted to everybody the platform labels that way. Be conservative with `administrator_extra`; platform administrators are not necessarily Tobira administrators.
:::


## Course rosters (NRPS)

If the platform offers Names and Role Provisioning Services and a `token_url` is known (always the case for dynamic registration), Tobira fetches the roster of a course when someone launches from it and the stored one is older than `cache_duration`.

```toml
[auth.lti.nrps]
enabled = true
cache_duration = "10min"
max_pages = 20
```

How it works: Tobira requests an access token with the `client_credentials` grant and a signed JWT assertion (RFC 7523), asks for the scope `…/lti-nrps/scope/contextmembership.readonly`, follows `rel="next"` links, and stores members in `lti_members` (user ID, name, email, normalised roles, status). Courses seen in launches are listed in `lti_contexts`.
A failing or slow roster fetch never blocks a launch (it is limited to 8 seconds and only logged).

In Moodle, enable _IMS LTI Names and Role Provisioning_ for the tool, otherwise the platform will not send the endpoint.


## Launching from inside an iframe

If an LMS embeds Tobira in an iframe, browsers usually refuse to store the Tobira session cookie (it is a third-party cookie there). With `iframe_handoff = true` (default), Tobira detects the iframe and shows a short page with a button **"In neuem Tab öffnen" / "Open in new tab"**. The button carries a one-time token (valid two minutes) that logs the user in at top level.

Prefer **New window** as launch container if you can; it avoids this step entirely.

Because the launch itself is a cross-site `POST`, the state cookie of the login is sent with `SameSite=None; Secure`. Some privacy-focused browsers block that. If launches in such browsers fail with "state cookie missing", the only workaround is `require_state_cookie = false` (the one-time `state` in the database still protects against replays, but you lose the login-CSRF protection). Think twice.


## Security notes

- Only **RS256** is accepted for platform tokens. `none` and HMAC algorithms are rejected before anything else is looked at.
- The `state` is single use and expires after 10 minutes. The `nonce` has to match.
- The redirect target after a launch is restricted to your own origin (`public_url`). Absolute URLs to other hosts, `//host`, backslash tricks and `javascript:` are dropped.
- Platform key sets are cached for one hour; an unknown `kid` triggers at most one refetch every 30 seconds, so nobody can use random `kid`s to make Tobira hammer your LMS.
- Deep Linking tickets are signed with the tool key and expire after one hour. They carry the roles of the teacher, but are signed by Tobira, so they cannot be edited in the browser.
- Dynamic registration is protected by a shared token (compared in constant time) and is off by default.
- All platform URLs must use HTTPS (`http://localhost` is allowed for development).


## Troubleshooting

Set `log.filter` to include `tobira::auth::lti=debug` for details. The page users see is deliberately vague; the reason is always in the log.

| Message in the log | What to check |
| --- | --- |
| `login from unknown platform` | `issuer`/`client_id` in the config or database differ from what the platform sends. |
| `unknown or already used 'state'` | The user took more than 10 minutes, used the back button, or Tobira has several instances with different databases. |
| `state cookie missing or wrong` | Third-party cookie blocking. Use "New window" as launch container. |
| `'iss' does not match the registered platform` | Trailing slash or `http` vs `https` in `issuer`. |
| `'aud' does not contain our client_id` | Wrong `client_id`. |
| `'deployment_id' is not registered` | Set the correct `deployment_id(s)` or remove them to accept any. |
| `launch carries no username` | Add the custom parameter `username=$User.username` to the tool in Moodle, or change `username_source`. |
| `token verification: UnknownKey` | `keyset_url` is wrong, or the platform's key set does not contain RSA signing keys. |
| `deep linking request without settings` | The platform sent a normal launch to the Content Selection URL. Check the Moodle setting _Supports Deep Linking_. |
| Moodle shows "Invalid deep linking response" | `tool_key` changed between picking and confirming, or the clock difference between servers is above a few minutes. |
| `roster refresh ... failed` | `token_url` missing, or the tool in the platform has no NRPS permission. |


## Database tables

`lti_platforms` (registered via dynamic registration), `lti_login_state` and `lti_handoff` (short-lived, cleaned up hourly), `lti_contexts` (courses seen) and `lti_members` (rosters).
Nothing in them is needed for Tobira to function without LTI; they stay empty if LTI is disabled.


## Limitations

- Grade passback (Assignment and Grade Services) is not implemented. Tobira does not grade anything.
- Tobira does not provide LTI Platform (consumer) functionality; it is only a tool.
- The content picker is a server-rendered page, not part of Tobira's React frontend. It is available in German and English, chosen from the browser's `Accept-Language`.
