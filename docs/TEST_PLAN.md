# Test plan

Tester: ______  Date: ______  Patch of: ______  Platform and version: ______  Browser: ______

## Setup

- Tobira at the commit named in the [README](../README.md) with the patch, built with its frontend, with PostgreSQL and Meilisearch
- A learning platform, for example Moodle 5.x. Both need https and must reach each other. Moodle refuses internal addresses until they
  are taken off the list under **Security > HTTP security**.

Add to the configuration of Tobira:

```toml
[auth]
source = "tobira-session"

[auth.lti]
enabled = true
public_url = "https://video.example.org"
tool_key = "/etc/tobira/lti-key.pem"

[auth.lti.dynamic_registration]
mode = "token"
token = "a-long-random-secret"
```

| Test data | |
| --- | --- |
| Course A | one teacher, 20 students. Its number is in the address of the course page, for example 2 |
| Course B | another student |
| Video "Open" | readable for everybody |
| Video "Course A only" | readable for `ROLE_LTI_COURSE_2` |
| Video with "&" and "<b>" in its title | |
| 60 more videos and two series | for the search |

## Automatic tests

```bash
cd tobira/backend
cargo test lti
cargo test session_id
```

## Short round

- [ ] TP-01 Start Tobira without the section `auth.lti`, then with it. It starts both times.
- [ ] TP-02 Paste `https://video.example.org/~lti/register?token=<secret>` into Moodle under **Manage tools** and choose
  **Add LTI Advantage**. The tool is there and waits for activation.
- [ ] TP-03 As a teacher, add the activity, choose **Select content** and pick one video and one series. Two activities appear.
- [ ] TP-04 As a student, open the video in the course. Behind the button of the page, Tobira opens in a new tab at this video.
- [ ] TP-05 The menu of Tobira shows the name of the student. Open another page of the portal: still signed in.
- [ ] TP-06 "Course A only" plays for the student of course A. The student of course B and a visitor get no access.
- [ ] TP-07 The table `lti_members` has all members of the course after the first launch.

## Picking content

- [ ] TP-10 Tick a series, search for something else and tick a video. "1 more selected" is shown, and both arrive.
- [ ] TP-11 The teacher finds no video that the teacher may not see.
- [ ] TP-12 The title with "&" and "<b>" is shown as typed.
- [ ] TP-13 Leave the page open for longer than an hour, then insert. A message asks to open it again.
- [ ] TP-14 The browser is set to German: the pages are German.

## Refusals

Each of these ends with "That did not work", and the log of Tobira names the reason.

- [ ] TP-20 Send the launch request a second time from the developer tools of the browser.
- [ ] TP-21 Change the roles inside of the `id_token` and keep the signature.
- [ ] TP-22 Set its algorithm to `none` and remove the signature.
- [ ] TP-23 Send a fresh launch from another browser.
- [ ] TP-24 Call `/~lti/login` with an unknown `iss`.
- [ ] TP-25 Call `/~lti/register` with a wrong token.
- [ ] TP-26 Open the address of the new tab (`/~lti/enter?token=...`) again.
- [ ] TP-27 Use a `target_link_uri` of another site. After the launch, the browser stays on Tobira.

## Administration

- [ ] TP-30 Without `tool_key`, the log warns at the start. After a restart, picked content still opens.
- [ ] TP-31 Change the key of the platform. The next launch works.
- [ ] TP-32 Stop the platform's roster service. Launches still work, with a warning in the log.
- [ ] TP-33 A course with 500 members: the roster is complete.
- [ ] TP-34 Remove a student from the course. After `cache_duration` and a new launch, the student is no longer in the roster.

## Real test

One course for two weeks with a series that gets a new recording every few days. The teacher adds the series once. Compare the people who
can open it with the participants of the course. Pass: nobody has to sign in a second time, and nobody outside of the course gets in.

## Figures

| Patch of | Trial | Result |
| --- | --- | --- |
| 26 December 2026 | Moodle 5.3, PostgreSQL 17, one teacher and 24 students, a series and two videos | all signed in at the right page, 66 people in the roster |

## Tracing a problem

- `filters.tobira = "debug"` in the section `log` shows each step. The page for the user leaves out the reason on purpose.
- "state cookie missing": the browser blocks cookies in frames, or both sites do not use https.
- Signed in, but no access: compare the roles in the table `user_sessions` with those of the video.
- "Your browser blocks cookies" is shown for each launch in a frame, also if the browser allows them. This is on purpose.
