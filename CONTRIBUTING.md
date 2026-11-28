# Contributing to NJ-Whip

Thanks for helping. Small pull requests with one topic each are easiest to review.

## Start here

- New? Look for issues labelled [good first issue](https://github.com/NJ-Burrito/NJ-Whip/labels/good%20first%20issue).
- Bug or idea: open an issue from the templates first, so we agree on the change before you write it.

Found a security problem? Report it privately: [SECURITY.md](SECURITY.md).

## Run the checks

```bash
cargo test --release --locked
node web/check.mjs
```

The same two commands CI runs on Windows.

## Rules

- Windows only. Test on Windows 10 or 11 before you open a pull request.
- No API keys or private prompts in a commit.
- One topic per branch, pull request into `main`.
- Deletions go to the recycle bin, never `rm -rf`.

## Commit messages

Imperative and scoped, for example `site: fix the Arabic footer link`.
