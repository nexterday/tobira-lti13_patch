# Changes

## 26 December 2026

First version that was compiled and used with a real platform. Everybody who has the earlier patch needs this one.

- It compiles. Two mistakes stopped the build before.
- Tobira starts. The default of `cache_duration` had a unit that Tobira does not know, so it stopped at every start, also without LTI.
- The sign-in counts for the whole portal. The session cookie was limited to the addresses below `/~lti`, so people were not signed in after a launch.
- The course roster is fetched. The query failed at every launch.
- Tests for the default configuration and the path of the cookie.
- Test plan, and a note that Tobira 4.4 has its own LTI sign-in.

## 6 December 2026

- First version, not compiled.
