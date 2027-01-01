# Contribute a change

Open a focused issue or pull request for a bug fix or feature. For a security
vulnerability, follow [SECURITY.md](SECURITY.md) and keep the report private.

Use a branch and pull request title without `codex`. Describe the behavior you
changed, the checks you ran, and any results you could not verify.

Give concurrent changes separate worktrees and build directories. After merge,
preserve validation artifacts and close the worktree using the
[worktree cleanup procedure](docs/MCP_DEVELOPMENT.md#작업을-병합한-뒤-워크트리를-정리한다).

## Run the offline checks

Install Rust 1.88.0 with `rustfmt` and `clippy`, Node.js 24, and Python 3. From the
repository root, run the same server and bridge checks as CI.

```sh
RUSTUP_TOOLCHAIN=1.88.0 bash scripts/check.sh
```

The script checks Rust formatting, Clippy, tests, a release build, JavaScript
tests, and Python tests. Local runs show free space on the checkout volume before
the build. The script needs no DAW or SDK.

For native changes, use a macOS arm64 machine. Run the library tests and build
the package without installing or loading it.

```sh
(
	export CARGO_TARGET_DIR="$PWD/target/native-addon"
	for crate in parameter-api editor-api node-api dsp-api preset-api; do
		cargo +1.88.0 fmt --manifest-path "native/$crate/Cargo.toml" -- --check
		cargo +1.88.0 test --manifest-path "native/$crate/Cargo.toml"
	done
	cargo +1.88.0 fmt --manifest-path native/addon/Cargo.toml -- --check
	cargo +1.88.0 test --locked --release --manifest-path native/addon/Cargo.toml -- --test-threads=1
	sh native/build.sh
)
```

The add-on tests run serially with optimization because they share mock host
state and exercise the native request deadline with large synthetic capsules.
Native builds currently report an existing `dead_code` warning for
`request::external_menu::observe`.

Pull requests and pushes to `main` run `Core offline checks`. A Linux job
compares the proposed merge or push with its base. Changes limited to
documentation, site content, JS tests, the MCP CLI and tool catalog, or
measurement scripts can skip the Mac job. Edits to platform bindings and
native references in the CLI or server trigger the Mac job.
Other changes, including native builds and CI configuration, run
`macOS arm64 native checks`. Missing diff information triggers the Mac job.
Native tests use mocks. Verify live workflows separately in the DAW or on
physical hardware. See
[native integration](native/README.md) for ABI and SDK validation requirements.

If GitHub cancels the macOS job before assigning a runner, use **Re-run failed
jobs**. The first attempt uses `xcode-27` on pull requests and `macos-15` on
pushes to `main`. The second attempt uses `macos-26`, and later attempts use
`macos-15`. Each attempt runs the full arm64 native suite.

## Preserve user data and access guards

Keep the MCP server in native Rust. JavaScript belongs in the embedded DAW
bridge. Preserve request, session, document, instance, and cross-process access
guards. Do not expose arbitrary evaluation, shell execution, or unchecked
scripts.

Run any separately authorized live checks in a named scratch session. Preserve
user songs and settings. Report accepted requests, verified effects, and unknown
outcomes separately.

Keep songs, audio, raw app logs, private paths, credentials, and proprietary app
resources out of commits and public reports. Use small synthetic fixtures for
reproductions. Preserve MIT notices on copied bridge and EditTask assets.

## Check and publish the project site

Run `python3 scripts/check_pages.py` to check the two language pages,
search metadata, sitemap, and links to repository evidence. The Core
offline checks run the same script.

After merging a verified site change into `main`, publish its exact
`site/` tree to the existing `gh-pages` branch.

```sh
git fetch origin main gh-pages
pages_tree=$(git rev-parse origin/main:site)
pages_parent=$(git rev-parse origin/gh-pages)
pages_revision=$(git rev-parse --short origin/main)
pages_commit=$(git commit-tree "$pages_tree" -p "$pages_parent" -m "Publish Pages from $pages_revision")
git push origin "$pages_commit:refs/heads/gh-pages"
```

Check both languages and the sitemap on the public project site after
the Pages build. The host-level `robots.txt` lives in
[the dev-universe Pages repository](https://github.com/dev-universe/dev-universe.github.io/blob/main/robots.txt).
