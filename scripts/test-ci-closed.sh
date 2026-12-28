#!/usr/bin/env bash
# ci.yml on a closed pull request: the closing run shares the pull request's
# concurrency group, so GitHub cancels the run still going, and no job of its own
# runs. A job cancelled halfway must leave no passed mark behind.
#
#   scripts/test-ci-closed.sh [ci.yml]
set -euo pipefail
here=$(CDPATH='' cd -- "$(dirname "$0")" >/dev/null && pwd)
exec ruby -ryaml - "${1:-$here/../.github/workflows/ci.yml}" <<'RUBY'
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

bad.each { |b| puts "FAIL #{b}" }
exit(bad.empty? ? 0 : 1)
RUBY
