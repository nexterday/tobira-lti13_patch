# LTI 1.3 for Tobira: a patch

Lets teachers add videos from the portal Tobira to a course, and signs students in.

[Tobira](https://github.com/elan-ev/tobira) is a video portal for universities. With this patch, a teacher picks a video in the learning
platform, for example Moodle. Students open it from the course and need no second login. The connection uses LTI 1.3, the common standard
for linking learning tools.

**This is an experiment for one fixed version of Tobira.** It does not apply to newer versions. Tobira 4.4 and later can sign people in with
LTI 1.3 without this patch, so use that if sign-in is all you need.

![Figure 1. Lines added by the patch, to scale: 4,071 in a new folder, 494 of documentation, 78 for the database and 48 in existing code.](docs/images/figure-1.svg)

*Figure 1. Almost all of the patch is new code in a folder of its own. It adds only 48 lines to existing source files.*

## Functions

| Function | In this patch | In Tobira 4.4 |
|:--|:--|:--|
| Sign-in from the course | yes | yes |
| Pick videos, series and playlists as a teacher | yes | no |
| Read the list of course members | yes | no |
| Connect a platform with one address | yes | no |

## Design

| Decision | Reason | Cost |
|:--|:--|:--|
| No additional libraries | Less to check and update | Only one signature method, RS256 |
| Simple pages for picking videos | They work inside a course page without cookies | More pages to maintain beside the portal |
| Each login attempt is valid once, for ten minutes | A copied login is useless | It needs a table in the database |

## Evidence

The patch of 26 December 2026 passes 46 unit tests. It was also tried with Moodle 5.3: one teacher and 24 students signed in, and the list of
66 course members arrived. A video for one course opened for its members only.

Six kinds of forged or repeated login were tried, and all were refused.

Not tested: Canvas, ILIAS and other platforms, the pages of Tobira after sign-in, a connected Opencast, and many people at the same time. The
[test plan](docs/TEST_PLAN.md) describes how to repeat the tests.

## Procedure

```bash
git clone https://github.com/nexterday/tobira-lti13_patch.git
git clone https://github.com/elan-ev/tobira.git
cd tobira
git checkout 085f308e20121604d5ae3fbc56096f31cc2c5ab4
git apply ../tobira-lti13_patch/tobira-lti13.patch
```

Then build Tobira as described in its documentation, and follow the [guide for administrators](LTI_DOCS.md).

**Do not apply the patch to a portal that you want to update later.** It changes the database with a step numbered 52. A later version of Tobira
may use this number for something else.

Further reading: [short introduction in German and English](INFO.md), [technical description](PR_DESCRIPTION.md), [changes](CHANGELOG.md). The
folder `mockups` shows the pages with made-up data, and `tools` holds the program that draws them.

## Colophon

| Checks on `main` | Patch of | Tobira | Licence |
|:--|:--|:--|:--|
| [![Result of the latest checks](https://img.shields.io/github/actions/workflow/status/nexterday/tobira-lti13_patch/ci.yml?branch=main&style=flat-square&label=&color=57534c)](https://github.com/nexterday/tobira-lti13_patch/actions/workflows/ci.yml) | 26 December 2026 | commit `085f308e` | [GNU GPL v3](LICENSE) |

Copyright 2026 [Nexterday](https://github.com/nexterday). Use at your own risk.
