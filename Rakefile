# frozen_string_literal: true

require "rake"

namespace :contracts do
  desc "Regenerate F3 schemas and F4 corpora from grammars/ (Ruby reference)"
  task :regen do
    ruby "scripts/regen-contracts.rb"
  end

  desc "Fail if schemas/ or corpora/ drift from the grammars"
  task check: :regen do
    clean = system("git", "diff", "--quiet", "--", "schemas", "corpora")
    abort "schemas/ or corpora/ are stale — run `rake contracts:regen` and commit" unless clean
  end
end

namespace :telemetry do
  desc "Triage a grammar-miss report (JSONL: input/consumer/context/timestamp) " \
       "into the classified report + candidate test rows"
  task :triage, [:file] do |_task, args|
    file = args[:file]
    abort "usage: rake telemetry:triage[<misses.jsonl>]" unless file
    require "shellwords"
    ruby "scripts/telemetry-triage.rb #{Shellwords.escape(file)}"
  end
end

namespace :codegen do
  desc "Emit the TS/Rust flavor substrates from artifacts/ (issue #158)"
  task :emit do
    ruby "scripts/codegen/emit.rb"
  end

  desc "Fail if codegen/ drifts from the artifacts"
  task check: :emit do
    clean = system("git", "diff", "--quiet", "--", "codegen")
    abort "codegen/ is stale against artifacts/ — run `rake codegen:emit` and commit" unless clean
  end
end
