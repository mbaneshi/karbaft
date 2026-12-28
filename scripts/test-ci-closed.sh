#!/usr/bin/env bash
# ci.yml on a closed pull request: the closing run shares the pull request's
# concurrency group, so GitHub cancels the run still going, and no job of its own
# runs. A job cancelled halfway must leave no passed mark behind.
#
#   scripts/test-ci-closed.sh [ci.yml]
set -euo pipefail
here=$(CDPATH='' cd -- "$(dirname "$0")" >/dev/null && pwd)
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
# shellcheck disable=SC2016 # the stand-in's own variables
printf '#!/usr/bin/env bash\necho "$*" >>"%s/calls"\n[ "$1" != ps ] || echo abc\n' "$t" >"$t/docker"
chmod +x "$t/docker"
PATH=$t:$PATH RUNNER_NAME=r1 bash "$here/ci-leftovers" >/dev/null
[ "$(tr '\n' ';' <"$t/calls")" = "ps -aq --filter label=karb-ci-runner=r1;rm -f abc;" ] || { echo "FAIL ci-leftovers: $(cat "$t/calls")"; exit 1; }
: >"$t/calls"
PATH=$t:$PATH RUNNER_NAME='' bash "$here/ci-leftovers"
[ ! -s "$t/calls" ] || { echo "FAIL ci-leftovers without a runner name touched docker"; exit 1; }
echo "ok   leftovers: only this runner's labelled containers"
ruby -ryaml - "${1:-$here/../.github/workflows/ci.yml}" <<'RUBY'
y = YAML.load_file(ARGV[0])
bad = []
is = ->(what, ok) { ok ? puts("ok   #{what}") : bad << what }
closed = "github.event.action != 'closed'"
status = /\b(always|cancelled|failure|success)\(\)/
on = y['on'] || y[true]

is.call('the closing of a pull request starts a run', on['pull_request']['types'].include?('closed'))
is.call('the group is the pull request', y['concurrency']['group'].include?('github.event.pull_request.number'))
is.call('a newer run of a pull request cancels the older', y['concurrency']['cancel-in-progress'].to_s.include?("github.event_name == 'pull_request'"))

y['jobs'].each do |name, job|
  cond = job['if'].to_s
  # Skipped itself, or skipped with `changes`: no status function lifts that.
  follows = Array(job['needs']).include?('changes') && cond !~ status
  push_only = cond == "github.event_name == 'push'"
  is.call("job #{name} does not run for a closed pull request", cond.include?(closed) || follows || push_only)

  job['steps'].to_a.each do |step|
    label = "job #{name}, step #{step['name'] || step['uses']}"
    marks = step['uses'].to_s.start_with?('actions/cache/save') || step['run'].to_s.include?('>passed.txt')
    bad << "#{label}: saves a passed mark under a status function" if marks && step['if'].to_s =~ status
    # A step that may fail and be passed over would leave the mark to a red job.
    if step['continue-on-error'] && !step['uses'].to_s.start_with?('actions/cache/save') && !step['if'].to_s.include?('failure()')
      bad << "#{label}: may fail and the job goes on to its mark"
    end
  end
end

# A cancelled job may leave its container: each one is labelled with the runner's
# name, and every job on our runner removes those first.
y['jobs'].each do |name, job|
  steps = job['steps'].to_a
  steps.each do |step|
    step['run'].to_s.scan(/docker run\b[^\n]*/) do |line|
      is.call("job #{name}: its container carries the runner's name", line.include?('--label "karb-ci-runner=$RUNNER_NAME"'))
    end
  end
  next unless job['runs-on'].to_s.include?('CI_RUNNER')
  out = steps.index { |x| x['uses'].to_s.start_with?('actions/checkout') }
  is.call("job #{name} removes leftovers before its work", out && steps[out + 1].to_h['run'].to_s.include?('scripts/ci-leftovers'))
end

bad.each { |b| puts "FAIL #{b}" }
exit(bad.empty? ? 0 : 1)
RUBY
