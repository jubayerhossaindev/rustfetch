#!/usr/bin/env bash
# Install the complete vendored Fastfetch ASCII collection without flattening it.
set -euo pipefail
cd "$(dirname "$0")/.."

destination="${1:?usage: install-logos.sh <destination-directory>}"
source_dir="src/logo/ascii"
expected_count=534

if [[ ! -d "$source_dir" ]]; then
    echo "install-logos: source directory not found: $source_dir" >&2
    exit 1
fi

source_count="$(find "$source_dir" -type f -name '*.txt' | wc -l | tr -d ' ')"
if [[ "$source_count" -ne "$expected_count" ]]; then
    echo "install-logos: expected $expected_count source logos, found $source_count" >&2
    exit 1
fi

mkdir -p "$destination"
find "$destination" -type f -name '*.txt' -delete

while IFS= read -r -d '' source_file; do
    relative_path="${source_file#"$source_dir"/}"
    install -D -m 0644 "$source_file" "$destination/$relative_path"
done < <(find "$source_dir" -type f -name '*.txt' -print0)

destination_count="$(find "$destination" -type f -name '*.txt' | wc -l | tr -d ' ')"
if [[ "$destination_count" -ne "$expected_count" ]]; then
    echo "install-logos: expected $expected_count installed logos, found $destination_count" >&2
    exit 1
fi

while IFS= read -r -d '' source_file; do
    relative_path="${source_file#"$source_dir"/}"
    cmp --silent "$source_file" "$destination/$relative_path"
done < <(find "$source_dir" -type f -name '*.txt' -print0)

echo "install-logos: $destination_count ASCII logo files installed and byte-verified."
