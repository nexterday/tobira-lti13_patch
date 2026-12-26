# LTI 1.3 for Tobira: a patch

A patch that lets the video portal [Tobira](https://github.com/elan-ev/tobira) work as an LTI 1.3 tool: sign-in from the course, picking videos as a teacher (Deep Linking), course roster, and registration with one address.

**Status: experimental.** It belongs to commit `085f308e20121604d5ae3fbc56096f31cc2c5ab4` of Tobira and does not apply to newer versions. **Tobira 4.4 and later can sign people in with LTI 1.3 without this patch**, so use that if sign-in is all you need. Picking content, the course roster and dynamic registration are only in this patch.

## Use

```bash
git clone https://github.com/elan-ev/tobira.git
cd tobira
git checkout 085f308e20121604d5ae3fbc56096f31cc2c5ab4
git apply ../tobira-lti13.patch
```

Then build Tobira as described in its documentation. The settings are explained in [LTI_DOCS.md](LTI_DOCS.md), which the patch also adds to the documentation of Tobira.

The patch adds a database migration with the number 52. A later version of Tobira may use the same number for something else. Do not apply the patch to a portal that you want to update later.

## Files

| File | Content |
| --- | --- |
| `tobira-lti13.patch` | the patch |
| `LTI_DOCS.md` | guide for administrators |
| `INFO.md` | short introduction, German and English |
| `PR_DESCRIPTION.md` | technical description |
| `docs/TEST_PLAN.md` | how to test it |
| `mockups/`, `tools/` | pictures of the pages with made-up data, and the program that writes them |
| `CHANGELOG.md` | changes |

## Quality

| What | How much (patch of 26 December 2026) |
| --- | --- |
| Unit tests | 46 tests |
| Real platform | Moodle 5.3: registration, picking content, launches by a teacher and 24 students, a roster of 66 people |
| Access | a video for one course opens for its members, and not for visitors or people of another course |
| Attacks | replayed launch, changed roles, unsigned token, wrong state, launch in another browser and unknown platform: all refused |

Not tested: Canvas, ILIAS and other platforms, the user interface of Tobira after the launch, a connected Opencast, and many people at the same time. The [test plan](docs/TEST_PLAN.md) says how to repeat the tests.

Use at your own risk.
