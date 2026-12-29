#!/usr/bin/env bash
# Run from the repository root with all release tags fetched.
set -euo pipefail

metadata=$(cargo metadata --locked --format-version 1 --no-deps)
packages=()
tags=()
release_tag=
for crate in varlink_parser varlink_generator varlink_derive varlink varlink_stdinterfaces varlink-cli; do
    version=$(jq -er --arg name "$crate" '.packages[] | select(.name == $name and .publish != []) | .version' <<< "$metadata")
    tag="$crate-v$version"
    if git show-ref --verify --quiet "refs/tags/$tag"; then
        echo "Already tagged: $tag"
        continue
    fi
    echo "New release: $tag"
    packages+=(-p "$crate")
    tags+=("$tag")
    if [[ $crate == varlink ]]; then
        release_tag=$tag
    fi
done

if [[ -n ${PUBLISH_TAG:-} ]]; then
    if [[ $PUBLISH_TAG != "$release_tag" ]]; then
        echo "Expected the exact new varlink tag from Cargo.toml" >&2
        exit 1
    fi
elif (( ${#packages[@]} == 0 )); then
    echo "No version changes. Dry-running all publishable workspace crates."
    packages=(--workspace)
fi

printf 'packages=%s\ntags=%s\n' "${packages[*]}" "${tags[*]}" >> "$GITHUB_OUTPUT"
