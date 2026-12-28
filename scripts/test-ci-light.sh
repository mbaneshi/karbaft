#!/usr/bin/env bash
# ci.yml: a heavy job runs only in a run started by hand, the light ones always,
# and a light green says that it is light. The rule of `check` is run as written.
#
#   scripts/test-ci-light.sh [ci.yml]
set -euo pipefail
here=$(CDPATH='' cd -- "$(dirname "$0")" >/dev/null && pwd)
ruby -ryaml -rjson -ropen3 - "${1:-$here/../.github/workflows/ci.yml}" <<'RUBY'
y = YAML.load_file(ARGV[0])
bad = 0
is = ->(what, ok) { puts "#{ok ? 'ok  ' : 'FAIL'} #{what}"; bad += 1 unless ok }
light = %w[boundary changes deploy check]
hand = "github.event_name == 'workflow_dispatch' && "
on = y['on'] || y[true]
is.call('the whole set can be started by hand', on.key?('workflow_dispatch'))
heavy = y['jobs'].keys - light
is.call('there are heavy jobs, and light ones', heavy.sort == %w[dashboard-e2e rust site-e2e web] && (light - y['jobs'].keys).empty?)
heavy.each do |j|
  c = y['jobs'][j]['if'].to_s
  # No `||`: nothing after the condition may lift it.
  is.call("#{j} runs only by hand", c.start_with?(hand) && !c.include?('||'))
end
light.each { |j| is.call("#{j} does not wait for a hand", !y['jobs'][j]['if'].to_s.include?('workflow_dispatch')) }
light.each { |j| is.call("#{j} is on GitHub's machine", y['jobs'][j]['runs-on'] == 'ubuntu-latest') }
is.call('a light check is called light', y['jobs']['check']['name'] == "${{ github.event_name == 'workflow_dispatch' && 'check' || 'check (light checks only)' }}")

rule = y['jobs']['check']['steps'].find { |s| s['name'] == 'all parts passed' }
is.call('the rule knows whether a hand started it', rule['env']['HEAVY'] == "${{ github.event_name == 'workflow_dispatch' }}")
# try <what> <green?> <heavy> <results that differ from success>
try = lambda do |what, green, heavy, other|
  needs = y['jobs']['check']['needs'].to_h { |j| [j, { 'result' => other[j] || 'success' }] }
  env = { 'NEEDS' => needs.to_json, 'CODE' => 'true', 'FULL' => 'true', 'SETS' => '["test"]', 'PROVEN' => '[]', 'HEAVY' => heavy }
  _, st = Open3.capture2e(env, 'bash', '-e', '-o', 'pipefail', '-c', rule['run'])
  is.call(what, st.success? == green)
end
both = { 'web' => 'skipped', 'rust' => 'skipped' }
try.call('light: green without the heavy jobs', true, 'false', both)
try.call('light: a red boundary is red', false, 'false', both.merge('boundary' => 'failure'))
try.call('light: a skipped boundary is red', false, 'false', both.merge('boundary' => 'skipped'))
try.call('light: a red deploy is red', false, 'false', both.merge('deploy' => 'failure'))
try.call('light: a skipped deploy is red', false, 'false', both.merge('deploy' => 'skipped'))
try.call('by hand: green with all', true, 'true', {})
try.call('by hand: a skipped rust is red', false, 'true', { 'rust' => 'skipped' })
try.call('by hand: a skipped web is red', false, 'true', { 'web' => 'skipped' })
try.call('by hand: a red rust is red', false, 'true', { 'rust' => 'failure' })
exit(bad.zero? ? 0 : 1)
RUBY
