#!/usr/bin/env bash
# Which rust legs does CI still have to run for these files? (job `changes`)
#
# Prints and writes to $GITHUB_OUTPUT:
#   tree  a key over every tracked file except the browser tests' pictures
#   sets  the legs to run, as a JSON list; [] when all of them passed on `tree`
#
# Reads CODE and FULL (does this change need the code checks, and the long
# ones), ATTEMPT (above 1: run everything) and REPO, and asks the repository's
# Actions cache for the marks `passed-<leg>-<tree>`.
set -euo pipefail

legs=()
if [ "$FULL" = true ]; then
	legs=(lint test without-leads release cad)
elif [ "$CODE" = true ]; then
	legs=(lint)
fi

tree=$(git ls-tree -r HEAD |
	awk -F'\t' '$2 !~ /^web\/dashboard\/e2e(-site)?\/__screenshots__\/.*\.png$/' |
	git hash-object --stdin)

# Has this leg passed on this tree, in a run of this repository's own branches?
# A cache entry names the ref whose run wrote it; a fork's pull request writes
# under its own refs/pull/<n>/merge.
passed() {
	local ref n
	while read -r ref; do
		case "$ref" in
		refs/heads/*) return 0 ;;
		refs/pull/*/merge)
			n=${ref#refs/pull/}
			[ "$(gh api "repos/$REPO/pulls/${n%/merge}" --jq '.head.repo.id == .base.repo.id' 2>/dev/null)" = true ] && return 0
			;;
		esac
	done < <(gh api "repos/$REPO/actions/caches?key=passed-$1-$tree&per_page=30" \
		--jq ".actions_caches[] | select(.key == \"passed-$1-$tree\") | .ref" 2>/dev/null)
	return 1
}

todo=()
for leg in ${legs[@]+"${legs[@]}"}; do
	if [ "${ATTEMPT:-1}" -le 1 ] && passed "$leg"; then
		echo "$leg: passed on these files before, not run again"
	else
		echo "$leg: runs"
		todo+=("$leg")
	fi
done

sets=$(jq -cn '$ARGS.positional' --args ${todo[@]+"${todo[@]}"})
printf 'tree=%s\nsets=%s\n' "$tree" "$sets" | tee -a "${GITHUB_OUTPUT:-/dev/null}"
