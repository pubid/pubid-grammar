#!/usr/bin/env ruby
# frozen_string_literal: true

# The codegen CLI (issue #158): emit the TS/Rust flavor substrates from
# the baked artifacts.
#
#   ruby scripts/codegen/emit.rb              # the manifest flavors (scripts/codegen/manifest)
#   ruby scripts/codegen/emit.rb evs amca     # named flavors
#   ruby scripts/codegen/emit.rb --all        # every flavor (opt-in; the
#                                             # differential gate must be
#                                             # verified per flavor before
#                                             # its substrate is committed)
#
# Output: codegen/ts/<flavor>/substrate.ts + parity.test.ts and
# codegen/rs/<flavor>/<flavor>_substrate.rs + <flavor>_substrate_tests.rs.
# Deterministic — re-emitting the same artifact is byte-identical;
# `rake codegen:check` fails on drift (the contracts discipline).

$LOAD_PATH.unshift File.expand_path("../../lib", __dir__)
require "pubid/grammar"
require "fileutils"

base = File.expand_path("../..", __dir__)
manifest_path = File.join(base, "scripts", "codegen", "manifest")
args = ARGV
flavors =
  if args.empty?
    File.readlines(manifest_path)
      .map(&:strip)
      .reject { |line| line.empty? || line.start_with?("#") }
  elsif args.include?("--all")
    Dir.glob(File.join(base, "artifacts", "*.json"))
      .map { |f| File.basename(f, ".json") }
      .sort
  else
    args
  end

emitted = Hash.new { |h, k| h[k] = [] }

flavors.each do |flavor|
  artifact = Pubid::Grammar::Codegen::Artifact.load(base, flavor)

  ts_files = Pubid::Grammar::Codegen::TsEmitter.new(artifact).emit
  ts_dir = File.join(base, "codegen", "ts", flavor)
  FileUtils.mkdir_p(ts_dir)
  ts_files.each { |name, text| File.write(File.join(ts_dir, name), text) }
  emitted[:ts] << flavor

  rs_files = Pubid::Grammar::Codegen::RsEmitter.new(artifact).emit
  rs_dir = File.join(base, "codegen", "rs", flavor)
  FileUtils.mkdir_p(rs_dir)
  rs_files.each { |name, text| File.write(File.join(rs_dir, name), text) }
  emitted[:rs] << flavor

  puts "emitted #{flavor} (#{artifact.checksum})"
end

puts "ts: #{emitted[:ts].join(' ')}" if emitted[:ts].any?
puts "rs: #{emitted[:rs].join(' ')}" if emitted[:rs].any?
