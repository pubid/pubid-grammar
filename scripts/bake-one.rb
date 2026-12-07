#!/usr/bin/env ruby
# frozen_string_literal: true

# Bake one PARG flavor artifact at an explicitly pinned compiler.
# Usage: ruby scripts/bake-one.rb <flavor> <version> [--pack]
# The `parsanol` binstub always resolves the LATEST installed gem, so a
# bake must force the compiler with `gem "<name>", "<version>"` before
# require; the script prints Parsanol::VERSION and verifies the
# compiler_version stamp recorded inside the baked envelope matches.
#
# `--pack` also writes `<flavor>.pargc` beside the JSON: the same artifact
# as bytes (format v2, engine >= 1.7.0), for the runtimes that load packed
# files. Opt-in. A packed file is a BUILD OUTPUT and is never committed:
# .gitignore keeps `artifacts/*.pargc` out of the repository. A package
# payload (a gem, a runtime bundle) carries it when a runtime needs it.

flavor = ARGV.fetch(0)
version = ARGV.fetch(1)
pack = ARGV.delete("--pack") ? true : false

gem "parsanol", version
require "parsanol"
puts "baking #{flavor} with Parsanol::VERSION=#{Parsanol::VERSION}"

require "parsanol/parg"
require "json"

base = File.expand_path("..", __dir__)
source = File.join(base, "grammars", "#{flavor}.parg")
out = File.join(base, "artifacts", "#{flavor}.json")

document = Parsanol::PARG::Parser.new(File.read(source)).parse
Parsanol::PARG::Imports.merge!(document, [File.join(base, "grammars")])
envelope = Parsanol::PARG::Compiler.compile(document,
                                            tables_dir: File.join(base, "tables")).envelope

stamp = envelope["compiler_version"]
abort "compiler stamp #{stamp.inspect} != requested #{version.inspect}" unless stamp == version

File.binwrite(out, JSON.generate(envelope))
puts "wrote #{out} (checksum #{envelope["checksum"][0, 12]}..., " \
     "compiler_version #{stamp})"

if pack
  unless defined?(Parsanol::PARG::Packed)
    abort "parsanol #{Parsanol::VERSION} has no packed artifact support " \
          "(the packed format needs engine >= 1.7.0)"
  end

  # The engine verifies the JSON text with its own load first; only a
  # verified artifact is ever packed.
  packed = out.sub(/\.json\z/, ".pargc")
  File.binwrite(packed, Parsanol::PARG::Artifact.pack(JSON.generate(envelope)))
  puts "wrote #{packed} (packed artifact, format v2)"
end
