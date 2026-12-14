#!/bin/bash
set -euo pipefail
export LC_ALL=C
tag=$1
manifest=${2:-$(dirname "$0")/../Cargo.toml}
number='(0|[1-9][0-9]*)'
label="($number|[0-9]*[a-zA-Z-][0-9a-zA-Z-]*)"
semver="^v$number\.$number\.$number(-$label(\.$label)*)?$"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$manifest" | head -1)
if [[ ! $tag =~ $semver ]]; then
    echo "$tag is not a SemVer 2.0 version like v1.2.3 or v1.2.3-beta.1. Build metadata after a + is not allowed." >&2
    exit 1
fi
if [ "$tag" != "v$version" ]; then
    echo "the tag is $tag, but Cargo.toml has version $version" >&2
    exit 1
fi
if [[ $tag == *-* ]]; then
    echo prerelease=true
else
    echo prerelease=false
fi
