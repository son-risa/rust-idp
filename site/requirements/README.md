# The seven requirement lists for rust-idp

`index.html` is a single page that puts the requirements of rust-idp into seven lists (things × operations × permissions, screens, settings, external systems, external things × operations, data model, and procedures). It was written by reading the code at 8f3fe0f.

## Files

- `data/rows.json`: Things × operations × permissions (ROWS). The `route` of each child row is matched against the routes in `docs/routes.md`
- `data/screens.json`: The list of screens (SCREENS) and the cross-check against the tables (CHECK)
- `data/settings.json`: Settings (ST, SCL, GN, GATE, OV, SP, UR)
- `data/external.json`: External systems (XS), external things × operations (XOR), and exits that are not in any list (XO)
- `data/dmodel.json`: The data model (DMR), the links from operations to tables (OPDM), and how each table is used (DMOP; for cross-cutting tables only, the operations that use them are also written here)
- `data/steps.json`: Procedures (TJ)
- `data/config.json`: The permission columns, the legend and the page text
- `data/lists.json`: What `assemble.ts` builds from the five files above (do not edit by hand)
- `data/details.json`: Requirement details (RD). Each one is a statement of behavior that must hold, made by splitting a row of the seven lists into finer parts, held in English (`en`) and Japanese (`ja`). `from` holds ids of rows in the seven lists and ids of premises in `formal/premises.json` (when the same id also exists in another model, it is written in the form `P-SIG(webauthn)`). A detail that points to no row in the seven lists gives its reason in `no_row` (at most 1 such detail; to allow more, also change `NO_ROW_MAX` in `check.ts`). Numbers are never reused
- `data/no_detail.json`: Rows decided to have no requirement details (ND). Each entry holds the id of a row in the seven lists (including procedure steps) or of a non-functional requirement, and the reason for having no details, in Japanese and English (`ja`, `en`). The rows are not removed from the seven lists or from the page; they are listed with their reasons at the end of the page's 「要件詳細」 view. They are not counted as link gaps. If any requirement detail has such a row in its `from`, `check.ts` turns red. When a row is to get details after all, remove it from here in the PR that adds the details
- `data/place_text.json`: Markers for the first and last lines of each implementation-location range. The key is `path:line`, and the value holds `line` (the first 120 characters of that line, with surrounding whitespace removed), `next` (the same for the next line) and `fn` (for .rs only: the preceding `impl` line and the `fn` name). In files other than .rs, runs of numbers (such as `1.100.0`) are masked before comparing. `check.ts` compares each marker with that line in the current file and turns red if the line has shifted onto a different line. It also turns red for a key whose marker matches 2 or more lines in the file, so put the start of a range on a line whose marker does not repeat
- `data/nonfunctional.json`: The non-functional requirements list (NF). This is a separate list outside the seven lists, for requirements that do not become rows in the seven lists. Each entry holds its kind (`level`: a target level, `list`: a list of things provided, `assurance`: a check that shows the requirement is kept), its item number in IPA's Non-Functional Requirements Grade 2018 (`ipa`), the text in English and Japanese, how it is verified (`verify`; `how` is `ci`, `test` or `manual`, and `ref` is a file in the repo or `workflow file#job`), and its links (`links`; ids of rows in the seven lists, requirement details, or other NFs). Numbers are never reused

## Write each link in one place

For a link that is read in both directions, the source file holds only one direction, and `assemble.ts` derives the other into `lists.json`. If the derived direction is written in a source file, `assemble.ts` exits with 1.

| Direction written in the source file | Derived direction |
|---|---|
| Child row → settings that apply to it (`GATE`) | Setting → child rows it restricts (`GPID`) |
| External thing × operation → operations (`XOR[].a_ops`) | Operation → external systems (`OPEXT`), external system → operations (`XS[].parents`), operations linked to no external system (`XO.unlinked_parents`) |
| Operation → tables it records to (`OPDM`) | Table → operations that use it (`o` and `m` of `DMOP`; cross-cutting tables are not named by `OPDM`, so they are written in `DMOP`) |

Which direction to write is decided in this order.

1. If one side is a coarser form of the other (for example, links of external things × operations rolled up to external systems), write the finer side. The coarse side can be built from the fine side, but not the other way around.
2. If both are equally fine, write it on the side that can hold values attached to the link (such as confirmed or expected).
3. If that still does not decide it, write it pointing from the finer, more changeable side to the coarser, more stable side (child row or operation → setting or table). Then a PR that adds a route or operation to the code only needs to write it in one place, on the row it adds. This is also the same direction in which a requirement detail's `from` points to rows.

`lists.json` is also a summary built from the source files, so CI (the doc-drift job and the Pages build) runs `assemble.ts` and turns red if there is a difference.

## Rebuilding

After changing the data, run the following in order from the repo root. The page script `build.ts` (its template is `page.html`) is in the public son-risa/req-tools, and `<req-tools>` is where it is checked out. Build both the page and the QA files from the single req-tools commit that CI pins (currently 2c87e93). If you use different versions, the tool hash written in the QA files' `source.json` differs from CI's, and CI turns red.

```sh
node site/requirements/assemble.ts
node site/requirements/check.ts
node <req-tools>/build.ts --config site/requirements/data/config.json --lists site/requirements/data/lists.json --steps site/requirements/data/steps.json --out site/requirements
node <req-tools>/qa/generate.ts --data site/requirements/data --ledger .vicara/ledger --out requirements/qa --repo son-risa/rust-idp
node <req-tools>/facts.ts --config <req-tools>/systems/rust-idp/links.json --root . --ledger .vicara/ledger --repo son-risa/rust-idp --out requirements/facts.json
```

The last line rebuilds the question-answering skill (the QA files) in `requirements/qa/` at the repo root. The script is in the public son-risa/req-tools, and `<req-tools>` is where it is checked out. Match the version to the commit that CI (`.github/workflows/ci.yml`) pins. Run it in any PR that changes the seven lists or the ledger (`.vicara/ledger/`); CI checks it with `--check`. `requirements/qa/manual/` is a place for people to write, and the script does not touch it (`manual/rules.md` goes into SKILL.md as answering rules specific to rust-idp; write it in English, matching the headings and field names of the files). `page` in `data/config.json` is the URL of the public page, and each ID in the files gets a link to its row on the page.

The facts line rebuilds `requirements/facts.json`: the numbers of promises, tests, mutation targets and rows of each list, and each promise's text. The home page (docs.amate.ai) reads this file instead of the seven lists. It holds no commit or date, so it changes only when the seven lists, the requirement details or the ledger change; run it in the same PRs as the QA files. CI checks it with `--check`.

`requirements/fixed-questions.json` holds fixed questions with the facts a right answer rests on, written by hand. CI runs `node <req-tools>/qa/questions-check.ts --qa requirements/qa --questions requirements/fixed-questions.json`, which checks that the file the index routes each question to holds those facts (no model is asked). The file sits outside `requirements/qa/` so that it is not part of the skill's own files. A loader that also bundles the rest of the repo (AMATE does, unless the pack excludes a path) can still hand it to the model, so exclude it there before using these questions to test a model's answers. When a change to the seven lists turns it red, check that the answer was meant to change and fix the question in the same PR. Add a question when a mismatch is found, so it stays fixed.

`check.ts` checks, among other things, that: each route in `docs/routes.md` appears in exactly one child row; every id link in the seven lists exists; requirement detail ids do not repeat, the English and Japanese texts are both present, and the rows and premises in `from` exist; for non-functional requirements, the ids, the English and Japanese texts, the form of the IPA item numbers, the files and jobs used for verification, and the links exist; ids of rows decided to have no requirement details exist as rows in the seven lists or as non-functional requirements, have reasons in English and Japanese, and are not in the `from` of any requirement detail; and, for implementation locations written in the `at`, `file`, `e`, `reader` and `tool` fields of the seven lists' source files (a path from the root with `:line` or `:line-line`, optionally followed by more `, line`; text fields such as why and notes are not checked), the file exists and the lines fit within it. If anything disagrees, it exits with 1. When you add or remove a route, fix `data/rows.json` in the same PR. In the data model, write implementation locations as paths from the root in the location fields (`at` of links, `at` of tables, and `at` of each note in `notes_at`), and do not write paths in text fields such as `why` and `notes`. Text fields in the other lists still contain paths, and these are not checked. Besides the file and line range, the location check compares markers for the first and last lines of every range written in any field (text fields included) of the seven lists' source files, `steps.json` and `config.json` against `data/place_text.json` (because adding lines inside a range leaves the start in place and makes only the end land on a different line. End lines such as `}` tend to repeat, so whether a marker matches 2 or more lines in the file is checked only for start lines. For a range whose end marker matches 2 or more lines, adding lines inside the range may not turn that range red). Even in text fields, a missing file or lines outside the file are red. Whether a line's content matches the text is not checked (a location whose end line alone touches a changed hunk is listed by `--fix` under 「動かさなかった」, and it exits with 1).

In a PR that adds or removes lines in src, run `node site/requirements/check.ts --fix` (the message on a red CI also says so). `--fix` uses the line mapping from `git diff -U0` between the merge-base with `origin/main` (change it with `--base <commit>`) and the current working tree. It moves the start and end of each location whose markers match in the base src, and re-stamps that key's markers from the current file (because even when the start line does not move, the end line, the next line or the `fn` name may change). It rewrites the locations in the five source files of the seven lists, `steps.json`, `config.json` and `index.html`, and the keys in `place_text.json`, and finally runs `assemble.ts` again. It does not move the following locations, lists them under 「動かさなかった」 and exits with 1: a location whose range start or end touches a line inside a changed hunk (except when the start line changed but the marker at the same position matches the stored marker, which is the case of only bumping a version number on the line), and a location where one of the lines added between the start and the next line reads the same as the start line (it may have paired the first line of the added hunk with the original start). For these, read the code, fix the location, and also fix the markers in `place_text.json` by hand. Keys whose markers were re-stamped are listed under 「付け直した」 with the old and new markers, so compare whether the location's text matches the current line. The diff ordering is fixed to `diff.indentHeuristic=true` and `diff.algorithm=myers` so that it does not depend on git settings. It does not search again by text (because that would move a location to a different line with the same text). Copying only the markers over would make shifted locations green. If deleting or shrinking a src file puts a location out of range, fix the seven lists' source files in the same PR as well (the doc-drift job in CI also checks this).

On a pull request, CI also runs `drift.ts --pr` of req-tools with the settings in `.vicara/follow.json`. It lists the code files whose promises (tied to them by the mutation targets) did not change in the same PR. If there are any, the check turns red. Changes only inside test items (from a line starting with `#[cfg(test)]` to where its braces close) are not looked at. If the behaviour stays the same, say so in a commit message: `No-Change: <file path>: <reason, 10 characters or more>`.

## Link gaps

`links.ts` in req-tools reads this repo's settings kept on the req-tools side (the paths of the seven lists' files and the field names). Each time, it derives the links from rows in the seven lists to requirement details, non-functional requirements and routes, from the requirement details' `from` and the non-functional requirements' `links`, and counts coverage gaps. The links are not stored in any file (because writing them in both directions lets them drift apart).

- For each of the seven lists: rows that a requirement detail points to directly, rows whose linked operations (rows of things × operations × permissions) have requirement details, rows pointed to by a non-functional requirement that has a verification method (including manual-only ones), and rows with none of these (gaps)
  - Linked operations: `ops` for screens, `GPID` and `GATE` for settings, `parents` and `OPEXT` for external systems, `a_ops` for external things × operations, the confirmed operations of `DMOP` (`o`; the expected ones in `m` are not counted) for the data model, and `ops` for procedure steps
  - Data model rows are counted by table name, and a table pointed to as `D-xxx` is treated as the same row
- Routes with no row in the seven lists, and routes that have a row but whose row has no requirement details
- Non-functional requirements with no verification method, and those verified only manually
- Rows listed in `data/no_detail.json` are not counted as gaps, and are reported separately as "rows decided to have no requirement details"

```sh
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root .            # Markdown
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root . --json     # 同じ中身を JSON で
node <req-tools>/links.ts --config <req-tools>/systems/rust-idp/links.json --root . --places   # 実装の在処の照合
```

For now it only counts, and exits with 0 even when there are gaps (it exits with 1 when a list in the seven lists is empty, or when a requirement detail's from is in none of the lists). The counting is done by CI on the req-tools side, which checks out this repo's main (this repo's CI does not count). Whether to turn gaps red will be decided after looking at the numbers.

For the introduction site, `site/build.sh` copies `index.html` to `site/public/requirements/index.html` after the Zensical build. While copying, `details.ts` adds the requirement details and the rows decided to have no requirement details as the 「要件詳細」 view, and `nonfunctional.ts` adds the non-functional requirements list as the 「非機能要件」 view (they are not put into `index.html` itself). Requirements (Japanese) in the English nav and 要件一覧 in the Japanese nav point here.

The page does not contain secrets, people's names, email addresses, or the ids and names of production clients.
