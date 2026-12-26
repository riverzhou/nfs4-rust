#!/usr/bin/env bash
# Check rustfmt only on the Rust files changed between BASE and HEAD.
#
# The repository has a historical formatting baseline that is not clean, so a
# whole-workspace `cargo fmt --all -- --check` is not a meaningful gate and the
# baseline must not be mass-formatted (see AGENTS.md). A change is responsible
# for the Rust files it adds or edits; those are the files checked here.
#
# Usage: check_rustfmt_changed.sh [BASE_SHA] [HEAD_REF]
#   BASE_SHA may be empty or all zeros for events without a usable base
#   (new branch, workflow_dispatch); in that case the check is skipped.
set -euo pipefail

base="${1:-}"
head="${2:-HEAD}"

if [[ -z "$base" || "$base" =~ ^0+$ ]] || ! git cat-file -e "${base}^{commit}" 2>/dev/null; then
    echo "rustfmt: no usable base commit; skipping changed-file check"
    exit 0
fi

if ! git cat-file -e "${head}^{commit}" 2>/dev/null; then
    echo "rustfmt: unknown head commit '$head'" >&2
    exit 1
fi

mapfile -d '' -t files < <(
    git diff -z --name-only --diff-filter=ACMR "${base}...${head}" -- '*.rs'
)

if (( ${#files[@]} == 0 )); then
    echo "rustfmt: no changed Rust files"
    exit 0
fi

printf 'rustfmt: checking %d changed Rust file(s)\n' "${#files[@]}"
for file in "${files[@]}"; do
    printf '  %s\n' "$file"
done
# skip_children: checking one changed module must not pull its (possibly
# untouched, historically unformatted) out-of-line child modules in as well.
rustfmt --edition 2021 --config skip_children=true --check "${files[@]}"
