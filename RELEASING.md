# Releasing

The Rust, Python and JavaScript packages are all called `fortnite-replay` and always have the same version. [release.yml](.github/workflows/release.yml) builds, tests and publishes them. No tokens are stored: the registries trust that workflow in this repository, with the environment `release` ("trusted publishing").

## Every release

1. Set the new version in these files:
   - `Cargo.toml`
   - `bindings/python/pyproject.toml`
   - `bindings/js/package.json`, with `npm version 0.2.0 --no-git-tag-version` in that folder. This also updates `package-lock.json`.
2. Run `cargo check` here and in each folder in `bindings`, so that the `Cargo.lock` files have the new version. Then `python3 .github/check_versions.py` has to print the version.
3. In `CHANGELOG.md`, turn "Unreleased" into a heading with the version and date, such as `## 0.2.0 (2027-01-31)`, and check that it has all changes that matter to users. It becomes the text of the GitHub release.
4. Commit, push to `main` and wait for CI.
5. Push the tag:

   ```bash
   git tag v0.2.0 && git push origin v0.2.0
   ```

6. Once everything is built and tested, approve the environment `release` in the run on GitHub. Only then the packages are published, followed by the release on GitHub. A published version cannot be replaced.

To try it without publishing, start the workflow by hand: Actions → Release → Run workflow. It leaves the finished packages in the run.
