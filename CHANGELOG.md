# Changelog

Notable changes to `doclib`. Versions follow [Semantic Versioning](https://semver.org).

## [0.3.0] - 2026-12-19

### Added

**Bulk tagging.** Tagging used to happen one document at a time, which made
importing a few hundred books slow. There are now two ways to tag many at once.

- **`doclib import <path> --tag <TAG>`** tags every document in the batch.
  Repeat the flag or separate tags with commas.
  - With `--auto`, the tags are applied as given, with no prompts.
  - Interactively, they come pre-selected on each document's tag prompt, to
    keep, untick or add to for that one document.
  - Documents already in the catalog get the tags added to the ones they have,
    so running an import again over a folder is also a way to tag that folder.

  ```sh
  doclib import ~/books/compilers --tag compilers --tag automata
  doclib import ~/papers/ml --auto --kind article --tag ml,to-read
  ```

- **`doclib tag --many [query]`** picks several documents, then the tags to add
  to all of them. With a query, every match starts ticked; without one, the
  whole catalog is offered with nothing ticked. In the picker, `→` ticks
  everything and `←` clears it.
  - `--untagged` offers only documents with no tags, to catch up after an
    `import --auto`.
  - `--remove` takes tags off instead. It offers only the tags the selected
    documents carry.

  ```sh
  doclib tag --many knuth
  doclib tag --untagged
  doclib tag --remove compilers
  ```

Bulk changes only add or remove the tags you pick: the other tags on each
document are left alone. `doclib tag` without flags still edits one document's
full set of tags, as before.

[0.3.0]: https://github.com/CfM47/doc_catalog/compare/v0.2.1...v0.3.0
