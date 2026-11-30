# frozen_string_literal: true

# Codegen — the grammar→engine surface generator (pubid/pubid-grammar#158).
#
# The baked artifacts are the SSOT; this namespace emits the mechanical
# surface of the engine flavor modules (the parse lane, the binding/wire
# tables, the render-face order, the URN schema atoms, the corpus test
# scaffolds) as the override-free substrate layer the hand modules
# import and extend with their semantic delta. The split is specified in
# docs/CODEGEN-SPEC.md; the retirement order in docs/CODEGEN-RETIREMENT.md.
#
# Emission is explicit (`rake codegen:emit`), deterministic (the same
# artifact emits byte-identical output), and drift-checked
# (`rake codegen:check` — the contracts discipline).
module Pubid
  module Grammar
    module Codegen
      autoload :Artifact, "#{__dir__}/codegen/artifact"
      autoload :TsEmitter, "#{__dir__}/codegen/ts_emitter"
      autoload :RsEmitter, "#{__dir__}/codegen/rs_emitter"
    end
  end
end
