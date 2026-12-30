# Releasing

The Rust, Python and JavaScript packages are all called `fortnite-replay` and always have the same version. [release.yml](.github/workflows/release.yml) builds, tests and publishes them. No tokens are stored: the registries trust that workflow ("trusted publishing").

## Every release

1. Set the new version in these files:
   - `Cargo.toml`
   - `bindings/python/pyproject.toml`
   - `bindings/js/package.json`, with `npm version 0.2.0 --no-git-tag-version` in that folder. This also updates `package-lock.json`.
2. Run `cargo check` here and in each folder in `bindings`, so that the `Cargo.lock` files have the new version. Then `python3 .github/check_versions.py` has to print the version.
3. Commit, push to `main` and wait for CI.
4. Push the tag:

   ```bash
   git tag v0.2.0 && git push origin v0.2.0
   ```

5. Once everything is built and tested, approve the environment `release` in the run on GitHub. Only then the packages are published. A published version cannot be replaced.

To try it without publishing, start the workflow by hand: Actions → Release → Run workflow. It leaves the finished packages in the run.

## Before the first release

crates.io and npm can only trust a workflow for packages that exist, so their first version has to be published by hand. PyPI does not need that.

### crates.io

1. Sign in on [crates.io](https://crates.io) with GitHub, and confirm your email address in the account settings.
2. Create a token in the account settings with the scope `publish-new`, and a short expiry.
3. Run this here, on the commit that will get the tag:

   ```bash
   cargo login
   cargo publish
   cargo logout
   ```

   Then revoke the token on the website.
4. On the crate's page: Settings → Trusted Publishing → Add. Repository owner `linustg`, repository `fortnite-replay-rs`, workflow `release.yml`, environment `release`.

### PyPI

1. Create an account on [pypi.org](https://pypi.org) and turn on two-factor authentication.
2. In the account sidebar: Publishing → add a new pending publisher for GitHub. Project `fortnite-replay`, owner `linustg`, repository `fortnite-replay-rs`, workflow `release.yml`, environment `release`. This does not reserve the name.

### npm

1. Create an account on [npmjs.com](https://www.npmjs.com) and turn on two-factor authentication.
2. Start the Release workflow by hand and download `npm` from the finished run. Unpack it and publish the file in it:

   ```bash
   npm login
   npm publish fortnite-replay-0.1.0.tgz
   ```

3. Shortly before the **next** release, open the package's settings on npmjs.com → Trusted Publisher → GitHub Actions. User `linustg`, repository `fortnite-replay-rs`, workflow `release.yml`, environment `release`, and allow `npm publish`. npm drops this setting if nothing is published with it within two days, which is why it has to wait.

### Then

Push the tag `v0.1.0`. This publishes to PyPI, and skips crates.io and npm because they have that version already. After that, replace the "Install" sections in the READMEs of the wrappers.
