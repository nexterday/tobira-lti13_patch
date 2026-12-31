# Design

## Size of the change

<picture><source media="(prefers-color-scheme: dark)" srcset="images/figure-1-dark.svg"><img src="images/figure-1-light.svg" width="100%" alt="Figure 1. Lines added by the patch to Tobira at commit 085f308e, as bars to scale: 4,071 in a new folder, 494 of documentation, 78 for the database and 48 in existing code."></picture>

*Almost all of the patch is new code in a folder of its own. It adds only 48 lines to existing source files.*

## Decisions

<picture><source media="(prefers-color-scheme: dark)" srcset="images/table-design-dark.svg"><img src="images/table-design-light.svg" width="100%" alt="Design decisions. There are no additional libraries, so there is less to check and update; only one signature method, RS256, is supported. Simple pages for picking videos work inside a course page without cookies; there are more pages to maintain beside the portal. Each login attempt is valid once, for ten minutes, so a copied login is useless; it needs a table in the database."></picture>

The files and known gaps are listed in the [technical description](../PR_DESCRIPTION.md).
