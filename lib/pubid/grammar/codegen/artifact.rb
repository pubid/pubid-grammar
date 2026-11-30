# frozen_string_literal: true

require "json"

module Pubid
  module Grammar
    module Codegen
      # The baked artifact plus its frozen corpus, as the emission input.
      #
      # Everything the emitters read lives here so the mechanical/semantic
      # boundary stays one file: the artifact's envelope (identity,
      # freshness), the per-entry binding rows, the declared render spec
      # faces, the declared derive specs, the embedded tests, and the
      # corpus cases (accept/reject with the native tree + bound map).
      class Artifact
        Entry = Struct.new(:name, :root, :bindings, keyword_init: true)
        Binding = Struct.new(:capture, :path, :type, :card, :preprocess, keyword_init: true)

        attr_reader :flavor, :data, :corpus_path

        def self.load(base_dir, flavor)
          path = File.join(base_dir, "artifacts", "#{flavor}.json")
          raise ArgumentError, "no artifact at #{path}" unless File.file?(path)

          corpus_path = File.join(base_dir, "corpora", flavor, "corpus.json")
          new(flavor, JSON.parse(File.read(path)), corpus_path)
        end

        def initialize(flavor, data, corpus_path)
          @flavor = flavor
          @data = data
          @corpus_path = corpus_path
        end

        def grammar
          data["grammar"]
        end

        def version
          data["version"]
        end

        def edition
          data["edition"]
        end

        def checksum
          data["checksum"]
        end

        def source_hash
          data["source_hash"]
        end

        def compiler_version
          data["compiler_version"]
        end

        def default_entry
          data["default_entry"]
        end

        def shape
          data["shape"]
        end

        def entry_names
          data["entries"].keys.sort
        end

        def entry(name)
          raw = data["entries"][name] or return nil
          Entry.new(
            name: name,
            root: raw["root"],
            bindings: (raw["bindings"] || []).map do |row|
              Binding.new(
                capture: row["capture"],
                path: row["path"],
                type: row["type"],
                card: row["card"],
                preprocess: row["preprocess"],
              )
            end,
          )
        end

        # The envelope's default entry (the substrate's parse lane).
        def main_entry
          entry(default_entry || entry_names.first)
        end

        # The declared render spec faces ("default" first — the canonical
        # human face; further variants keep envelope order).
        def render_faces
          (data["render"] || {}).keys
        end

        def render_spec(face = "default")
          (data["render"] || {})[face]
        end

        # The declared derive specs (F6): name → template.
        def derive
          data["derive"] || {}
        end

        def embedded_tests
          data["tests"] || []
        end

        def order_warnings
          (data["lint"] || {})["order_warnings"] || []
        end

        # The corpus cases frozen by contracts:regen — the cross-engine
        # expectations (input, kind, parsanol_tree, bound, bound_hash).
        # Absent when the flavor carries no corpus round yet.
        def corpus_cases
          return [] unless corpus_path && File.file?(corpus_path)

          JSON.parse(File.read(corpus_path))["cases"] || []
        end
      end
    end
  end
end
