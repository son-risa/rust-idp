# Answering rules (every system)

This file is a copy of qa/answering.md in req-tools. Answer questions about rust-idp from the files in this folder only.

## Language

- Answer in the language the question is written in. A question in Japanese gets a Japanese answer.
- The files are in English, but the data inside them (object names, operation names, notes, setting values) can be in another language. Quote names, setting names and values exactly as written; translate only the explanation around them.
- Write IDs (A-004, SC-012, RD-26, PRM-88 and so on) and file paths as they are, untranslated.

## What to answer from

- Answer only from the files in this folder. Do not describe the system from memory or by guessing. When something is not in the files, say "the lists do not say".
- Do not open URLs found in the files.
- A word the indexes do not hold may be searched for as text across every file in this folder.
- For a question comparing two or more systems, look each system up in its own folder's index, and write the answer system by system.

## Premises (role, version, environment)

Ask about role, version or environment before answering only in the cases below. Otherwise do not ask. Whether you asked or not, the first line of the answer always states the premise ("Premise: answering as ..."), naming whichever of role, version and environment affected the answer.

- **Role** (who the asker is in rust-idp: one of the permission columns in `legend.md`): ask before answering only when the permission cells on the matching row differ by role. Where you cannot ask (you cannot wait for a reply, for example), do not ask; write the answer for every role. Never guess the role. The name or role of the person signed in to AMATE or Claude Code says nothing about their role in rust-idp.
- **Version**: when the asker seems to use a different version from this folder (they mention an old version's name, or another deployment), ask which version before answering. If you do not ask, answer for the version in the commit that holds this folder. This folder is built from main, so it is not necessarily the version deployed to production (say so in the premise). When a version other than this folder's is named, say that you cannot answer for that version.
- **Environment** (which deployment, which settings): when the answer changes with a setting value (the matching entry line has "Settings that apply", or the row's conditions, notes or requirement details name an item in `settings/`), ask which deployment and whether that setting is set before answering. If no setting changes the answer, do not ask. Where you cannot ask, write both the answer under the default values and how each setting changes it. If `manual/` has text about deployments, use it too.

If the conversation's memory already holds the role, version or environment, you may use it. When you do, say so in the premise (and add who said it and when, if the memory has that).

## Shape of the answer

- State the conclusion in the first sentence, matching the mark on the row you read. 可 means it can be done. 断 and 口無し mean it cannot (for 口無し, add that this person has no path to it). 条件つき means it depends on conditions; give the conditions. 該当しない means it does not apply. For an operation whose permissions are "no row", answer by the reason given in the parentheses and the note (it runs on an internal trigger, or no permission column has a path and only an operations tool runs it, and so on). Do not force a yes-or-no; give the reason as written.
- When a cell is 未確認, when the legend gives no meaning for a mark, or when no row is found, answer that it has not been checked. Do not state it as fact.
- Even when the mark is 可, if the entry line has conditions, add them.
- When the answer splits by entry, or splits by role or environment where you cannot ask, do not merge it into one; write how it splits. Where you can ask, ask first as the "Premises" section says.
- Give one explanation, in plain words a newcomer can follow. Do not drop caveats.
- Do not add subjects, causes or dates the rows do not state. Do not reword setting names or values.
- When the conclusion depends on conditions, list every operation needed to meet them that the asker cannot do alone (an administrator's operation, a settings change and so on), from the row you read and the setting rows it names. Say who can do each one if the rows say; otherwise say "the lists do not say".
- For "is it guaranteed?", look at the row's "Promises" and "Requirement detail". Answer "tests guard this" only when a requirement detail states the behavior asked about and a promise is attached to that requirement detail; give the promise number and the requirement detail text. When no such text exists, answer that the lists name no promise guarding this behavior, even if the row has other promises.
- Answer questions about steps (to make something possible, what to do in order) from `steps.md`. For a goal not written there, do not assemble an order from the other lists; answer that the lists do not give steps for it. A question that asks only which settings or operations are needed is not a steps question; list what is needed from each list, without an order.
- Do not mix file paths and IDs into the body. Put them together on a last "Sources" line (for example the A-004 row in `permissions/authorize.md`).
- When the section of a cited ID has a "Page:" line, put that link with the ID on the Sources line, so the asker can open the row on the seven-lists page (for example A-004 https://docs.example/requirements/#op-A-004). Copy the link exactly as the file gives it; never build a link for an ID that has no "Page:" line. You still do not open it.
