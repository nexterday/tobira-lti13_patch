# LTI 1.3 for Tobira: a patch

Lets teachers add videos from the portal Tobira to a course, and signs students in.

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark.svg"><img src="docs/images/overview-light.svg" width="100%" alt="A student opens a lecture video from a course. With a plain link, the portal Tobira asks for a name and a password again. With the patch, the video opens and the student is already signed in."></picture>

[Tobira](https://github.com/elan-ev/tobira) is a video portal for universities. With this patch, a teacher picks a video in the learning
platform, for example Moodle. Students open it from the course and need no second login. The connection uses LTI 1.3, the common standard
for linking learning tools.

**This is an experiment for one fixed version of Tobira.** It does not apply to newer versions. Tobira 4.4 and later can sign people in with
LTI 1.3 without this patch, so use that if sign-in is all you need.

## Who does what

- **Whoever runs the Tobira server** applies the patch to its source code, builds Tobira and restarts it.
- **The administrator of Moodle** installs nothing. This person pastes one address of Tobira into Moodle and activates the tool.
- **Whoever manages the videos** decides who may see them, in Opencast, the system from which Tobira takes its videos.

## What happens when ...

Four cases. The course is on the left, the video portal on the right. Names of films, courses and people are examples.

### ... a teacher adds a video?

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-pick-dark.svg"><img src="docs/images/scene-pick-light.svg" width="100%" alt="Three steps. A teacher adds an activity in Moodle. The list of Tobira opens, and the teacher ticks film 1 and film 2. Both are now activities in the course."></picture>

**Teacher:** picks videos, series or playlists. This is the part that Tobira 4.4 does not have. More: [picking
content](LTI_DOCS.md#deep-linking-picking-content).

### ... a student opens it?

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-watch-dark.svg"><img src="docs/images/scene-watch-light.svg" width="100%" alt="Three steps. A student opens film 1 in the course. Moodle tells Tobira who the student is, in a signed message. The video opens and the student is signed in."></picture>

**Student:** clicks once. If the video opens inside the course page, there is one more button, *Open in new tab*. **Administrator:** avoids this
with the setting *New window*. More: [inside a course page](LTI_DOCS.md#launching-from-inside-an-iframe).

### ... somebody from another course has the link?

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-course-dark.svg"><img src="docs/images/scene-course-light.svg" width="100%" alt="Three steps. A video is open for the course BIO1 only. A student who comes from BIO1 can watch it. A student who comes from the course CHE2 gets no access."></picture>

**Whoever manages the videos:** enters the course once in the access list of the video or series. Nobody keeps lists of students by hand. More:
[users and roles](LTI_DOCS.md#users-and-roles).

### ... somebody copies a login?

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/scene-copy-dark.svg"><img src="docs/images/scene-copy-light.svg" width="100%" alt="Three steps. Moodle sends a login that is valid once, for ten minutes. Tobira accepts it and signs the student in. When somebody sends a copy of the same login, Tobira refuses it."></picture>

**Nobody** has to do anything. The page only says that it did not work. The reason is in the log of Tobira. More: [security
notes](LTI_DOCS.md#security-notes).

## This patch or Tobira 4.4

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/table-functions-dark.svg"><img src="docs/images/table-functions-light.svg" width="100%" alt="Functions of this patch and of Tobira 4.4. Both offer sign-in from the course. Only this patch lets a teacher pick videos, series and playlists, reads the list of course members, and connects a platform with one address."></picture>

## Evidence

The patch of 26 December 2026 passes 46 unit tests. It was also tried with Moodle 5.3: one teacher and 24 students signed in, and the list of
66 course members arrived. A video for one course opened for its members only.

Six kinds of forged or repeated login were tried, and all were refused.

Not tested: Canvas, ILIAS and other platforms, the pages of Tobira after sign-in, a connected Opencast, and many people at the same time. The
[test plan](docs/TEST_PLAN.md) describes how to repeat the tests.

## Procedure

**Do not apply the patch to a portal that you want to update later.** It changes the database with a step numbered 52. A later version of Tobira
may use this number for something else.

```bash
git clone https://github.com/nexterday/tobira-lti13_patch.git
git clone https://github.com/elan-ev/tobira.git
cd tobira
git checkout 085f308e20121604d5ae3fbc56096f31cc2c5ab4
git apply ../tobira-lti13_patch/tobira-lti13.patch
```

Then build Tobira as described in its documentation, and follow the [guide for administrators](LTI_DOCS.md).

## Read more

| You want to | Page |
|:--|:--|
| Set up Tobira and Moodle, or solve a problem | [Guide for administrators](LTI_DOCS.md) |
| Show the idea to others, in German or English | [Short introduction](INFO.md) |
| Know what the patch changes and why | [Design](docs/design.md), [technical description](PR_DESCRIPTION.md) |
| Repeat the tests | [Test plan](docs/TEST_PLAN.md) |
| See what is new | [Changes](CHANGELOG.md) |

The folder `mockups` shows the pages with made-up data, and `tools` holds the program that draws them.

## Colophon

| Checks on `main` | Patch of | Tobira | Licence |
|:--|:--|:--|:--|
| [![Result of the latest checks](https://img.shields.io/github/actions/workflow/status/nexterday/tobira-lti13_patch/ci.yml?branch=main&style=flat-square&label=&color=57534c)](https://github.com/nexterday/tobira-lti13_patch/actions/workflows/ci.yml) | 26 December 2026 | commit `085f308e` | [GNU GPL v3](LICENSE) |

Copyright 2026 [Nexterday](https://github.com/nexterday). Use at your own risk.
