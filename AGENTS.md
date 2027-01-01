# AGENTS.md: the CGP website

Follow these rules for every change to this repository. The knowledge base's [website
section](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/website/README.md) holds
each page's record. Read it from the checkout at `../cgp-knowledge-base`, or on GitHub when it is
absent.

## Universal rules

These rules hold in every CGP repository. The [knowledge base's
AGENTS.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/AGENTS.md) holds their
canonical wording. Read it before a change that reaches the knowledge base, and change a rule there
before updating this block:

- Learn CGP and its tools from the `/cgp` skill and the knowledge base; never restate them in this
  file.
- Prefer the local sibling checkout when reading another project.
- Write a cross-project link as a GitHub URL on `main`.
- Name official release versions only, never a pre-release.
- Commit only when the user explicitly asks, on the current branch.
- Verify a claim against the source before writing it.
- Keep every view of the same truth in sync in the same change.
- Ask the user when a decision is ambiguous.
- Apply point-first writing to internal prose, and natural writing to public-facing documents
  such as READMEs, using the optional `/point-first-writing` skill when it is available.

## Task guides

Each kind of task has its reading in the knowledge base's `website/` section:

- **Changing a page:** what the size of the change needs, as [the reading
  levels](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/website/writing-guides/README.md#before-writing-a-page)
  give. A correction needs this file, the page's record, and the source of the fact. A revision adds
  the guide for that kind of page and the strategy section behind the passage. A new page, a
  rewrite, or a new claim adds the strategy's `messaging.md` and `voice.md` and the page kind's row
  of the [reading
  map](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/website/writing-guides/README.md#the-reading-map),
  which gives reference, tooling, and release-notes pages a shorter set.
- **Adding or moving a page, or writing a blog post:** `writing-guides/README.md` and
  `information-architecture.md`.
- **Changing the theme or a page's styles:** `visual-design.md`.
- **Changing the build, the navigation, or the `example-code` crates:** `site.md`, and the README of
  the crate: [example-code](example-code/README.md),
  [example-code-nightly](example-code-nightly/README.md), or
  [example-code-v0-8](example-code-v0-8/README.md).

## Public prose

Every page follows the communication strategy's claims, name, and style, and the author reads the
pages that carry the argument:

- Read the knowledge base's `communication-strategy/claims.md` whenever a page makes a claim about
  what CGP is good for, and give the claim its problem and its strength. Raise an objection or CGP's
  boundary only on the evaluation pages.
- Give every page a written `title` and `description`, as the knowledge base's [title
  rules](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/website/seo.md#titles-and-descriptions)
  set.
- Name Context-Generic Programming in each page's prose and relate a short form of the tag line to
  its content, following the knowledge base's [naming
  rule](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/communication-strategy/messaging.md#the-naming-rule);
  the skill pages and the published blog posts are exempt.
- Never publish an invented benchmark, adoption figure, or quotation.
- Never disparage another crate, language, or community.
- Set each page's tone and cost statements by the knowledge base's
  [tone-and-costs table](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/communication-strategy/messaging.md#tone-and-costs-by-surface).
  Pages are enthusiastic at first contact and objective in the technical material, and only the
  evaluation pages the table names state the learning curve, the verbose diagnostics, the young
  ecosystem, and where a simpler tool wins in full.
- Write every page in natural-writing's natural style by default, the front page and every page
  under `docs/` included; the release notes alone use point-first style.
- Let agents draft the pages, and have the author read in full before publication the pages the
  knowledge base's
  [AI disclosure policy](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/communication-strategy/ai-disclosure.md#authorship-and-review-claims)
  lists; ship everything else on its guide plus a spot check, and flag a judgement call for the
  author's reading rather than deciding alone.
- Add one provenance line at the foot of each page written or substantially rewritten, in the
  [wording for its
  kind](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/communication-strategy/ai-disclosure.md#the-wording-by-page-kind),
  linking the section of the AI disclosure page that matches how it was made, and record the level
  in the page's record; leave the front page without one, add none to an existing page unless the
  author asks, and add none to a scaffolded stub.

## Code

Every snippet on a page is verified against current CGP:

- Invoke the `/cgp` skill before writing CGP code, and verify every snippet against the current `cgp`
  release, the `cgp` source, or its tests.
- Prefer code already verified in the knowledge base's `examples/` directory, and the idioms its
  guides teach.
- Say which context shape a page's code is in, with the qualifiers the knowledge base's
  `vocabulary.md` defines; an introductory page may record the shape in its record instead.
- Never take current syntax from an existing blog post; read the post's record for its stale parts
  first, and use the knowledge base's `releases/` directory to date an unfamiliar construct.
- Put a page's code in the `example-code/` crate, one module per heading, except a Projects page,
  whose code is checked against the project's repository; do not mirror the knowledge base's own
  snippets there.
- Put a snippet that shows an unstable feature it needs in the `example-code-nightly/` crate
  instead, on the nightly it pins, as
  [example-code-nightly/README.md](example-code-nightly/README.md) describes.
- Put a snippet that uses `cgp-serde` or Hypershell in the `example-code-v0-8/` crate while those
  projects use `cgp` 0.8.0, as [example-code-v0-8/README.md](example-code-v0-8/README.md) describes.
- Run the `example-code` tests after changing a page's code, as
  [example-code/README.md](example-code/README.md) describes, and the `example-code-nightly` tests
  when the page has nightly snippets.
- Fill an elided body with a comment saying so, write a rejected snippet as a compile-fail fixture,
  and prefer duplication between files over a shared helper neither page shows.
- Treat a page without an `example-code` file as unvisited, not unverified, and check generated code
  with `cargo cgp expand`, which the crate does not replace.

## Links

A published page links only public resources, and links into the knowledge base only through the
exceptions below:

- Never link a published page into the knowledge base.
- Make only three hand-written exceptions: `docs/ai/disclaimer.md`, which may link the base's
  repository page and its issue tracker; `docs/contribute.md`, which may link the issue tracker
  alone; and the pages under `docs/ai/knowledge-base/`, which may also link the four top-level entry
  files (`README.md`, `summary.md`, `AGENTS.md`, and `sibling-projects.md`) and name a section's
  directory in prose rather than link a document inside it.
- Let only the published skill pages under `docs/ai/skills/` cite the knowledge base by deep GitHub
  URL; nobody hand-writes them, and another page must not link there.
- Do not correct these links or extend the exception to another page.
- Link only public resources: other pages on this site, the `cgp` repository and its siblings,
  docs.rs, crates.io, and ordinary external sources.

## Legacy resources

The site presents only current resources:

- Do not link, list, or recommend the CGP Patterns book or the Hermes SDK, or direct a page to
  present either.
- Point a reader who wants a first-principles explanation or a real system at this site's Concepts and
  Projects pages instead.
- Leave the book's record, the project history, and the blog records that mention them as they are.
- Leave an acknowledgement of where CGP came from to the author, and raise a page that already
  mentions a legacy resource with the author.

## The agent skill

The skill pages are a published snapshot of `cgp-skills`, which is the only place to change them:

- Do not edit the symlinks under `docs/ai/skills/`; correct the skill in `cgp-skills`.
- Leave the `cgp-skills` submodule pointer to the author.
- Read the `../cgp-skills` checkout for what the skill says, and treat a lagging published snapshot
  as normal: it is not a defect and does not need an issue, note, or fix.

## Blog posts

A published post is a dated artifact, so a correction goes beside it rather than into it:

- Do not rewrite a published post; it is a dated artifact, edited only when its record says it was
  published unfinished.
- Annotate a misleading post, supersede it with a new one, or record the drift in its record, as the
  author decides; record the drift by default for release posts.
- Never change a published post's `slug`, and never rewrite a snippet in it.
- Add a `substack` front-matter field to a published post once its copy is on Substack. The field
  changes none of the post's text, and the post's subscribe panel links the copy.
- Correct a page under `docs/` in place, without a changelog note, except a page under
  `docs/release-notes/`: it is dated like a post, so correct it only where it misstates its own
  release, and record a later change on the later release's page.

## Build

The site stays a stock Docusaurus build that fails on a broken link or anchor:

- Build and serve the site with the commands in [README.md](README.md), and check the build's exit
  status rather than its output.
- Keep `onBrokenLinks` and `onBrokenAnchors` set to `throw`; fix every reference when a page or heading
  moves.
- Take a page's position from `sidebar_position` and its directory's `_category_.json`.
- Put a reference or concept page in the directory of its group, and keep the address of a page that
  moves with a `slug` from the docs root, such as `slug: /reference/macros/cgp_fn`. Leave a redirect
  stub under `static/` for an address that no page has any more, as the knowledge base's [Addresses
  and
  redirects](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/website/site.md#addresses-and-redirects)
  describes.
- Update the announcement bar in `docusaurus.config.ts` by hand with every release announcement.
- Keep the site stock: do not add plugins, and do not add React beyond the landing page.
- Allow one exception, which the author approved: the newsletter's subscribe form, which the rehype
  plugin `plugins/rehype-subscribe-box.mjs` places at each blog post's truncate marker and the
  footer's Newsletter column repeats.
- Use the theme's tokens from `src/css/custom.css` in page styles, never a hex colour.
- Treat `notes/` as working material, not site content; do not edit or copy from it.

## Knowledge base

Each page has a record in the knowledge base that changes with it:

- Add or revise the page's knowledge-base record in the same change.
- State what needs updating in the knowledge base when its checkout is absent.
