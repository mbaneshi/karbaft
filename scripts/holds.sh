# shellcheck shell=bash
# Read by check-queue, queue-status, check-share and mac-check, not run by itself.
# holds <commit> <other>: the commit's tree is what it and <other> make together. Either it
# contains <other>, or merging <other> in would change no file (in a stack, dev after the
# lower head is merged): the same tree, so its results stand. ci-merge is the judge and
# asks for dev's tip inside the commit. A git older than 2.38 answers by containment alone.
holds() {
	! git merge-base --is-ancestor "$2" "$1" 2>/dev/null || return 0
	local made
	made=$(git merge-tree --write-tree "$1" "$2" 2>/dev/null) && [ "$made" = "$(git rev-parse "$1^{tree}")" ]
}
