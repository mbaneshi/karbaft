#!/usr/bin/env bash
# Which rust legs does CI still have to run for these files? (job `changes`)
#
# Also answers the same for the jobs web, deploy, dashboard-e2e and site-e2e.
#
# Prints and writes to $GITHUB_OUTPUT:
#   tree  a key over every tracked file except the browser tests' pictures and
#         the documents no rust code reads (`unread` below)
#   sets  the legs to run, as a JSON list; [] when all of them passed on `tree`
#   whole   the key of the four jobs: every tracked file, nothing left out,
#           because the browser suites read the pictures
#   proven  the jobs that passed on `whole` before, as a JSON list
#   proof   "<job>:<run id> ..." for those
#
# Reads CODE and FULL (does this change need the code checks, and the long
# ones), SCOPE ("light": lint and test only), ATTEMPT (above 1: run everything) and REPO, and asks the repository's
# Actions cache for the marks `passed-<leg>-<tree>`.
set -euo pipefail

legs=()
if [ "$FULL" = true ]; then
	legs=(lint test)
	# Only a plain "light" leaves the other legs out (scripts/ci-scope.sh).
	[ "${SCOPE:-}" = light ] || legs+=(without-leads release cad)
elif [ "$CODE" = true ]; then
	legs=(lint)
fi

# Documents and agent notes that no build script, program or test reads. Only
# what is named here is left out; scripts/test-ci-legs.sh fails when code under
# crates/ comes to mention one of them. docs/releases is built into the server
# and docs/architecture is compared with the code, so neither may be added.
unread='^(KERNEL|PARKING|PRINCIPLES|SECURITY|VISION)[.]md$|^[.]claude/|^docs/(adr|api|business|guides|legal|operations|research|roadmap|runbooks|superpowers)/'

tree=$(git ls-tree -r HEAD |
	awk -F'\t' -v unread="$unread" '$2 !~ unread && $2 !~ /^web\/dashboard\/e2e(-site)?\/__screenshots__\/.*\.png$/' |
	git hash-object --stdin)

# A cache entry names the ref whose run wrote it: does it count? Only a run of
# this repository's own branches; a fork's pull request writes under its own
# refs/pull/<n>/merge.
ours() {
	local n
	case "$1" in
	refs/heads/*) return 0 ;;
	refs/pull/*/merge)
		n=${1#refs/pull/}
		[ "$(gh api "repos/$REPO/pulls/${n%/merge}" --jq '.head.repo.id == .base.repo.id' 2>/dev/null)" = true ] && return 0
		;;
	esac
	return 1
}

# "<key> <ref>" of the marks whose key starts with $1; none when GitHub does not
# answer.
marks() {
	gh api "repos/$REPO/actions/caches?key=$1&per_page=30" \
		--jq '.actions_caches[] | "\(.key) \(.ref)"' 2>/dev/null
}

# Has this rust leg passed on `tree`?
passed() {
	local key ref
	while read -r key ref; do
		[ "$key" = "passed-$1-$tree" ] && ours "$ref" && return 0
	done < <(marks "passed-$1-$tree")
	return 1
}

# The run in which this job passed on `whole`: its mark is
# passed-<job>-<whole>-<run id>.
proof() {
	local key ref run
	while read -r key ref; do
		run=${key#"passed-$1-$whole-"}
		[ "$run" != "$key" ] && [[ $run =~ ^[0-9]+$ ]] && ours "$ref" && {
			echo "$run"
			return 0
		}
	done < <(marks "passed-$1-$whole-")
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

whole=$(git rev-parse 'HEAD^{tree}')
proven=()
why=()
if [ "${ATTEMPT:-1}" -le 1 ]; then
	for job in web deploy dashboard-e2e site-e2e; do
		if run=$(proof "$job"); then
			echo "$job: passed on these files in run $run, not run again"
			proven+=("$job")
			why+=("$job:$run")
		fi
	done
fi
list=$(jq -cn '$ARGS.positional' --args ${proven[@]+"${proven[@]}"})
printf 'whole=%s\nproven=%s\nproof=%s\n' "$whole" "$list" "${why[*]-}" | tee -a "${GITHUB_OUTPUT:-/dev/null}"
