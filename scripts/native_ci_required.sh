#!/bin/sh
# Compare the complete PR merge tree to its first parent. Treat missing history
# and Git errors as requiring the full native suite.
set -eu
base="${1:-}"
head="${2:-HEAD}"
if [ -n "$base" ] && [ "$(git rev-parse --verify "$head^1" 2>/dev/null)" = "$base" ] &&
    git diff --no-renames --ignore-submodules=none --quiet "$base" "$head" -- . \
        ':(exclude)docs/**' ':(exclude)site/**' ':(exclude)tests/js/**' \
        ':(exclude)README.md' ':(exclude)README.ko.md' ':(exclude)CONTRIBUTING.md' \
        ':(exclude)src/main.rs' ':(exclude)src/server.rs' \
        ':(exclude)scripts/measure_*.py' &&
    git diff -a --exit-code --no-renames -G 'target_|cfg_attr|unsafe|extern |native|hardware|macos|Darwin|arm64|aarch64|framework|include_(bytes|str)!' \
        "$base" "$head" -- src/main.rs src/server.rs >/dev/null
then
    echo false
else
    echo true
fi
