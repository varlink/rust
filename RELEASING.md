# Releasing varlink

The [Release workflow](https://github.com/varlink/rust/actions/workflows/release.yml)
runs manually on `master`. A blank **publish_tag** runs verification only.
The workflow uses the versions committed in Cargo.toml and never bumps them.

## One-time setup

In GitHub, restrict the `release` environment to deployments from the
`master` branch. Keep branch protection enabled.

A crate owner must add a GitHub Actions publisher under **Settings → Trusted
Publishing** for each of the following crates on crates.io.

- [varlink_parser](https://crates.io/crates/varlink_parser/settings/new-trusted-publisher)
- [varlink_generator](https://crates.io/crates/varlink_generator/settings/new-trusted-publisher)
- [varlink_derive](https://crates.io/crates/varlink_derive/settings/new-trusted-publisher)
- [varlink](https://crates.io/crates/varlink/settings/new-trusted-publisher)
- [varlink_stdinterfaces](https://crates.io/crates/varlink_stdinterfaces/settings/new-trusted-publisher)
- [varlink-cli](https://crates.io/crates/varlink-cli/settings/new-trusted-publisher)

| Setting | Value |
| --- | --- |
| Repository owner | `varlink` |
| Repository name | `rust` |
| Workflow filename | `release.yml` |
| Environment | `release` |

Only the publish job can request a [short-lived crates.io token](https://crates.io/docs/trusted-publishing).
No Cargo token needs to be stored in GitHub. Register new crates before adding
them to the list in `.github/release-plan.sh`.

## Prepare a release PR

1. Choose versions using semantic versioning. Coordinate the major versions of
   `varlink`, `varlink_generator`, `varlink_derive` and `varlink_stdinterfaces`.
   Version the parser and CLI independently.
2. Update the crate manifests, workspace dependency requirements and Cargo.lock.
   If using cargo-release, use the `cargo release version` subcommand for
   version changes only. Leave examples and certification unpublished.
3. Review the diff, run the workspace tests and merge the version PR. Check
   that no new version has already been published or tagged.

## Verify and publish

Run a dry run from Actions or with the GitHub CLI.

```sh
gh workflow run release.yml --ref master
```

Check the selected commit and the **Check release versions** log. Each crate
without a `<crate>-v<version>` tag is included. When all versions are tagged,
a dry run verifies the whole publishable workspace. Verification runs formatting,
Clippy, tests, documentation and Cargo's packaging checks without OIDC access.

To publish, enter the exact new `varlink` tag. For example, if the manifest
version is 14.0.0, run the following command.

```sh
gh workflow run release.yml --ref master -f publish_tag=varlink-v14.0.0
```

The workflow repeats verification, publishes the selected crates in dependency
order, pushes the crate tags atomically and creates a GitHub release with
generated notes. Verify the release and the versions on crates.io.

## Recovery

If publishing fails partway through, check crates.io for successful uploads.
Verify their packaged `.cargo_vcs_info.json` against the workflow commit before
tagging those versions. Rerun the failed publish job using the same commit once
the cause is fixed if no crates were uploaded. For a partial upload, publish
only the missing versions from that commit with appropriate owner credentials,
then create the remaining tags and GitHub release. Published versions are immutable.

If only the GitHub release job fails, rerun that job. It accepts tags already
pointing at the release commit and refuses to move existing tags.
