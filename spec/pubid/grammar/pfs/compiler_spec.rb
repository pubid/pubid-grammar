# frozen_string_literal: true

require "spec_helper"


RSpec.describe Pubid::Grammar::Pfs::Compiler do
  let(:doi_definition_path) do
    File.join(PFS_REPO_ROOT, "definitions/doi.pfs")
  end

  let(:etsi_definition_path) do
    File.join(PFS_REPO_ROOT, "definitions/etsi.pfs")
  end

  describe "the committed doi_pfs outputs" do
    it "recompiles definitions/doi.pfs byte-identically (generation is deterministic)" do
      dir = Dir.mktmpdir("pfs-golden")
      result = described_class.compile(
        doi_definition_path,
        source_rel: "definitions/doi.pfs",
        flavor_key: "doi_pfs",
        grammar_out: File.join(dir, "doi_pfs.parg"),
        artifact_out: File.join(dir, "doi_pfs.json"),
        repo_root: PFS_REPO_ROOT,
        parsanol_version: ENV.fetch("PARSANOL_VERSION", "1.5.1.0"),
      )

      committed = File.read(File.join(PFS_REPO_ROOT, "grammars/doi_pfs.parg"))
      expect(result.grammar_text).to eq(committed)
      expect(File.read(result.artifact_path))
        .to eq(File.read(File.join(PFS_REPO_ROOT, "artifacts/doi_pfs.json")))
    end
  end

  describe "the committed etsi_pfs outputs (pubid#706 phase 2)" do
    it "recompiles definitions/etsi.pfs byte-identically (generation is deterministic)" do
      dir = Dir.mktmpdir("pfs-golden")
      result = described_class.compile(
        etsi_definition_path,
        source_rel: "definitions/etsi.pfs",
        flavor_key: "etsi_pfs",
        grammar_out: File.join(dir, "etsi_pfs.parg"),
        artifact_out: File.join(dir, "etsi_pfs.json"),
        repo_root: PFS_REPO_ROOT,
        parsanol_version: ENV.fetch("PARSANOL_VERSION", "1.5.1.0"),
      )

      committed = File.read(File.join(PFS_REPO_ROOT, "grammars/etsi_pfs.parg"))
      expect(result.grammar_text).to eq(committed)
      expect(File.read(result.artifact_path))
        .to eq(File.read(File.join(PFS_REPO_ROOT, "artifacts/etsi_pfs.json")))
    end

    it "bakes the embedded test panel into the artifact (accepts, rejects, captures)" do
      artifact = Parsanol::PARG::Artifact.new(
        JSON.parse(File.read(File.join(PFS_REPO_ROOT, "artifacts/etsi_pfs.json"))),
        nil, File.join(PFS_REPO_ROOT, "tables"),
        imports_dir: File.join(PFS_REPO_ROOT, "grammars"),
      )
      expect(artifact.run_tests).to be_empty
    end
  end

  describe "validation demos — one rejection per rule, each cited" do
    it "rejects a definition from a newer dialect (fail-closed pfs versioning)" do
      yaml = <<~YAML
        pfs: 2
        scheme: demo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types: { base: { key: demo } }
        fields: { number: { pattern: "1*digit", kind: string } }
        grammar: { digit: "%x30-39" }
        templates: { canonical: "DEMO {number}" }
        urn: { namespace: demo, schema: { atoms: [], types: [] } }
        examples: { positives: ["DEMO 1"] }
      YAML

      expect { validate_definition(yaml) }
        .to raise_error(Pubid::Grammar::Pfs::InvalidDefinition,
                        /pfs: definition declares pfs: 2; this compiler speaks pfs: 1/)
    end

    it "rejects a reserved token claimed as a type key" do
      yaml = File.read(doi_definition_path).sub(/key: doi$/, "key: amd")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          %r{types\.resource\.key: reserved token "amd" — `ed`, `amd` and `cor` belong},
        )
    end

    it "rejects a reserved token claimed as a stage abbreviation" do
      yaml = File.read(doi_definition_path).sub('abbr: ["DOI"]', 'abbr: ["ED"]')

      expect { validate_definition(yaml) }
        .to raise_error(Pubid::Grammar::Pfs::InvalidDefinition, /types\.resource\.stage\.abbr\[0\]: reserved token "ED"/)
    end

    it "rejects overlapping alternates (a structurally identical accept form)" do
      yaml = File.read(doi_definition_path)
        .sub(/  alternates:\n    - '\[url_prefix\].*'\n/m,
             "  alternates:\n    - '\"doi:\" {prefix} \"/\" {suffix}'\n")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /templates\.alternates\[0\]: ambiguity: alternate is structurally identical to the canonical/,
        )
    end

    it "rejects two types with identical token sets (same key)" do
      yaml = File.read(doi_definition_path)
        .sub(/^  resource:\n    key: doi\n    title: "DOI"\n    short: "DOI"\n    tag: "pubid:doi:resource"\n    stage:\n      code: pubdoi\n      stage_code: published\n      abbr: \["DOI"\]\n/m, "")
        .sub(/^types:\n/m, <<~YAML)
          types:
            resource:
              key: doi
              title: "DOI"
              short: "DOI"
              tag: "pubid:doi:resource"
            twin:
              key: doi
              title: "DOI twin"
        YAML

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.twin\.key: ambiguity: type key "doi" is already claimed by type "resource"/,
        )
    end

    it "rejects duplicate field names (the strict loader never lets YAML's " \
       "last-key-wins hide a copy-paste)" do
      yaml = <<~YAML
        pfs: 1
        scheme: demo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types: { base: { key: demo } }
        fields:
          number:
            pattern: "1*digit"
            kind: string
          number:
            pattern: "2*digit"
            kind: string
        grammar: { digit: "%x30-39" }
        templates: { canonical: "DEMO {number}" }
        urn: { namespace: demo, schema: { atoms: [], types: [] } }
        examples: { positives: ["DEMO 1"] }
      YAML

      expect { validate_definition(yaml) }
        .to raise_error(Pubid::Grammar::Pfs::Loader::DuplicateKeyError, /duplicate key "number"/)
    end

    it "rejects an unknown top-level key (a key this compiler does not know " \
       "means a dialect newer than pfs:1)" do
      yaml = File.read(doi_definition_path).sub(/^scheme: doi\n/, "scheme: doi\nupdate_codes: {}\n")

      expect { validate_definition(yaml) }
        .to raise_error(Pubid::Grammar::Pfs::InvalidDefinition, /unknown key\(s\) "update_codes"/)
    end

    it "rejects a positive example that does not parse, citing the row" do
      yaml = File.read(doi_definition_path)
        .sub('- input: "doi:10.1000/182"', '- input: "doi:10.X/182"')

      expect { compile_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::ExampleFailure,
          /examples\.positives\[0\]: input "doi:10.X\/182" does not parse/,
        )
    end

    it "rejects a negative example that parses, citing the row" do
      yaml = File.read(doi_definition_path).sub('    - "doi:"', '    - "doi:10.1000/x"')

      expect { compile_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::ExampleFailure,
          /examples\.negatives\[0\]: negative input "doi:10.1000\/x" parses/,
        )
    end

    it "rejects a declared render the canonical template does not produce" do
      yaml = File.read(doi_definition_path)
        .sub('      renders: "doi:10.1000/182"', '      renders: "doi:10.1000/183"')

      expect { compile_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::ExampleFailure,
          /renders "doi:10.1000\/182" under the canonical template, not the declared/,
        )
    end
  end

  describe "etsi-specific rejection demos (pubid#706 phase 2)" do
    it "rejects a negative that the etsi grammar accepts (accept/reject mismatch)" do
      yaml = File.read(etsi_definition_path)
        .sub('    - "ETSI EN"', '    - "ETSI EN 300 175"')

      expect { compile_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::ExampleFailure,
          /examples\.negatives\[2\]: negative input "ETSI EN 300 175" parses/,
        )
    end

    it "accepts the int-kind URN core (phase 3 gap d) and emits the coded " \
       "schema's `core: [[\"number\", :int]]` shape" do
      result = compile_definition(File.read(etsi_definition_path), flavor_key: "etsi_pfs")

      schema = result.ruby_files
        .find { |path| path.end_with?("etsi_pfs/pubid_urn_schema.rb") }
        .then { |path| File.read(path) }
      expect(schema).to include('type "pubid:etsi:amendment", "amd", core: [["number", :int]]')
      expect(schema).to include('type "pubid:etsi:corrigendum", "cor", core: [["number", :int]]')
      expect(schema).to include('type "pubid:etsi:etsi-standard", "es", core: []')
    end

    it "rejects an unknown core kind (fail-closed: only string and int exist)" do
      yaml = File.read(etsi_definition_path)
        .sub("- { type: \"pubid:etsi:amendment\", token: amd, core: [[number, int]] }",
             "- { type: \"pubid:etsi:amendment\", token: amd, core: [[number, float]] }")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.schema\.types\[1\]: unsupported core kind "float"/,
        )
    end

    it "rejects a render face that claims a tail the input did not carry " \
       "(the render verification pins every conditional segment, cited on the row)" do
      yaml = File.read(etsi_definition_path)
        .sub(%{- input: "ETSI EN 300 175"
      renders: "ETSI EN 300 175"},
             %{- input: "ETSI EN 300 175"
      renders: "ETSI EN 300 175 V1.5.1"})

      expect { compile_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::ExampleFailure,
          /renders "ETSI EN 300 175" under the canonical template, not the declared/,
        )
    end

    it "rejects a template referencing an undeclared grammar rule" do
      yaml = File.read(etsi_definition_path)
        .sub(' [{supplements}] [" V" {version} / " ed." {edition}] [" (" {year} "-" {month} ")"]\'',
             ' [{supplements}] [" V" {version} / " ed." {edition}] [" (" {year} "-" letter "-" {month} ")"]\'')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          %r{templates\.alternates\[0\]: unknown grammar rule letter},
        )
    end

    it "rejects a grammar fragment carrying an unnamed capture (the " \
       "named-segments rule: every segment carries a semantic name)" do
      yaml = File.read(doi_definition_path)
        .sub(%q{suffix_char: "%x30-39 / %x41-5A / %x61-7A / %x2E / %x5F / %x2D / %x2F / %x28 / %x29"},
             %q{suffix_char: '("%x30-39" / "%x41-5A")'})

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /grammar\.suffix_char: unnamed capture: every grammar segment must carry a semantic/,
        )
    end

    it "accepts a fragment whose captures are all named, and names every " \
       "generated rule semantically (number, part, supplement_kind, ...)" do
      result = compile_definition(File.read(etsi_definition_path), flavor_key: "etsi_pfs")
      grammar = File.read(result.grammar_path)

      # The compiler-generated rules all carry the scheme-prefixed
      # semantic names; the definition's own fragments carry theirs.
      grammar.scan(/^\s{2}(etsi_\w+)\s*=/).flatten.each do |rule|
        expect(rule).to match(/\Aetsi_[a-z0-9_]+\z/),
          "generated rule #{rule.inspect} carries no semantic name"
      end
      %w[etsi_type etsi_number etsi_part etsi_parts etsi_supplement
         etsi_supplement_kind etsi_supplement_number etsi_supplements].each do |rule|
        expect(grammar).to match(/^\s{2}#{rule} = /),
          "the grammar carries no #{rule} rule"
      end
      expect(grammar).to include("etsi_part = (1*alnum_char) as part")
      expect(grammar).to include("etsi_supplements = (1*etsi_supplement) as supplements")
    end

    it "rejects a list field whose item names no declared field" do
      yaml = File.read(etsi_definition_path)
        .sub("    item: part\n", "    item: phantom\n")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.parts\.item: must name a declared field/,
        )
    end

    it "rejects a fold whose flag collides with a declared field" do
      yaml = File.read(etsi_definition_path)
        .sub("    fold: { into: version, flag: is_edition }",
             "    fold: { into: version, flag: year }")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.edition\.fold\.flag: the boolean flag "year" must not collide/,
        )
    end

    it "rejects a supplements face claimed by two wrapper kinds" do
      yaml = File.read(etsi_definition_path)
        .sub('      face: "C"', '      face: "A"')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /supplements\.wrappers\.corrigendum\.face: ambiguity: face "A" is already claimed/,
        )
    end

    it "rejects an mr hook on a segment the shared renderer does not expose" do
      yaml = File.read(etsi_definition_path)
        .sub("  edition: { field: version }\n", "  edition: { field: version }\n  volume: { field: type }\n")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /mr\.volume: unknown MR segment/,
        )
    end

    it "rejects an edition affix on a segment that carries no fold" do
      yaml = File.read(etsi_definition_path)
        .sub("- { field: version, affix: \"v\", edition_affix: \"ed.\", lower: true }",
             "- { field: type, affix: \"v\", edition_affix: \"ed.\", lower: true }")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.official\[\d+\]\.edition_affix: the segment field "type" carries no fold/,
        )
    end

    it "rejects a field pattern spanning multiple lines (edition-2 line " \
       "discipline is the compiler's job, never the definition's)" do
      yaml = File.read(etsi_definition_path)
        .sub("    pattern: \"1*digit\"",
             "    pattern: \"1*digit\\\\n  2*digit\"")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.minor\.pattern: pattern spans multiple lines/,
        )
    end
  end

  describe "the committed cen_pfs outputs (pubid-grammar#121, the six " \
           "declared-emission features)" do
    let(:cen_definition_path) do
      File.join(PFS_REPO_ROOT, "definitions/cen.pfs")
    end

    it "recompiles definitions/cen.pfs byte-identically (generation is deterministic)" do
      dir = Dir.mktmpdir("pfs-golden")
      result = described_class.compile(
        cen_definition_path,
        source_rel: "definitions/cen.pfs",
        flavor_key: "cen_pfs",
        grammar_out: File.join(dir, "cen_pfs.parg"),
        artifact_out: File.join(dir, "cen_pfs.json"),
        repo_root: PFS_REPO_ROOT,
        parsanol_version: ENV.fetch("PARSANOL_VERSION", "1.5.1.0"),
      )

      committed = File.read(File.join(PFS_REPO_ROOT, "grammars/cen_pfs.parg"))
      expect(result.grammar_text).to eq(committed)
      expect(File.read(result.artifact_path))
        .to eq(File.read(File.join(PFS_REPO_ROOT, "artifacts/cen_pfs.json")))
    end
  end

  describe "the #121 feature surfaces, per feature" do
    let(:cen_definition_path) do
      File.join(PFS_REPO_ROOT, "definitions/cen.pfs")
    end

    # feature 1 — multi-type declared emission
    it "emits one class per declared type with its scheme-canonical wire tag" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      identifiers = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers.rb") }
        .then { |path| File.read(path) }
      %w[EuropeanNorm TechnicalReport TechnicalSpecification Guide CenReport
         CenWorkshopAgreement EuropeanSpecification EuropeanPrestandard
         HarmonizationDocument AdoptedEuropeanNorm].each do |klass|
        expect(identifiers).to include("autoload :#{klass},")
      end

      tr = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers/technical_report.rb") }
        .then { |path| File.read(path) }
      expect(tr).to include("def self.polymorphic_name")
      expect(tr).to include('"pubid:cencenelec:technical-report"')
    end

    it "rejects a token claimed by two types (one spelling selects one class)" do
      yaml = File.read(cen_definition_path)
        .sub('    tokens: ["TS"]', '    tokens: ["TR"]')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.technical_specification\.tokens\[0\]: ambiguity: token "TR" already selects/,
        )
    end

    # feature 2 — draft-stage serialization
    it "emits the stage value maps and compacts the typed-stage trio to its code" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      identifier = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifier.rb") }
        .then { |path| File.read(path) }
      expect(identifier).to include('"pren" => { stage_code: :proposal }')
      expect(identifier).to include('"fpren" => { stage_code: :final_proposal }')
      expect(identifier).to include('hash["stage"] = stage.code.to_s')
    end

    it "rejects a stage spelling claimed by two stages" do
      yaml = File.read(cen_definition_path)
        .sub("  fpren:\n    tokens: [\"FprEN\"]", "  fpren:\n    tokens: [\"FprEN\", \"prEN\"]")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /stages\.fpren\.tokens\[1\]: ambiguity: spelling "prEN" already claimed/,
        )
    end

    # feature 3 — cen's wrapper shapes
    it "generates the extended run: separator capture, per-wrapper items, " \
       "the optional ordinal and the date columns, faces longest-first" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")
      grammar = File.read(result.grammar_path)

      expect(grammar).to include('("/" as supplements_slash / "+" as supplements_plus)')
      expect(grammar).to include("cen_cenelec_supplement_corrigendum = {")
      expect(grammar).to include('"AC" as supplement_kind [cen_cenelec_supplement_number]')
      # the face-length order: the corrigendum item rule precedes the amendment's
      expect(grammar).to match(
        /cen_cenelec_supplement = \( cen_cenelec_supplement_corrigendum \/ cen_cenelec_supplement_amendment \)/,
      )
    end

    it "rejects a wrapper word face in the extended shape when it is not a face word" do
      yaml = File.read(cen_definition_path).sub('face: "AC"', 'face: "amd"')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /supplements\.wrappers\.corrigendum\.face: must be a single upper-case kind face letter/,
        )
    end

    # feature 4 — adopted-base dispatch
    it "emits the two explicit hook call points, never an implicit adoption" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      builder = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/builder.rb") }
        .then { |path| File.read(path) }
      expect(builder).to include("return AdoptedBase.build(self, data) if data[:adopted]")
      expect(builder).to include("implicit = AdoptedBase.implicit(self, data)")
    end

    it "emits the printed-face facet for the implicit IEC adoption (pubid#874)" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      model = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers/adopted_european_norm.rb") }
        .then { |path| File.read(path) }
      expect(model).to include("attribute :implicit_adoption, :boolean")
      expect(model).to include("equality_ignored :implicit_adoption")

      renderer = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/renderer.rb") }
        .then { |path| File.read(path) }
      expect(renderer).to include("def view_adopted(root)")
      expect(renderer).to include('text.sub(/\AIEC\s+/, "")')
    end

    it "rejects an adopted dispatch on a non-builder-only capture" do
      yaml = File.read(cen_definition_path).sub("  field: adopted\n  hook: coded",
                                                "  field: number\n  hook: coded")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /adopted\.field: must name a declared builder-only string capture/,
        )
    end

    it "rejects an adopted hook other than `coded` (the escape hatch is the " \
       "only mechanism, and it is explicit)" do
      yaml = File.read(cen_definition_path).sub("hook: coded", "hook: magic")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /adopted\.hook: must be `coded`/,
        )
    end

    # feature 5 — publisher-type defaults
    it "emits the per-type publisher default (the designation types carry it)" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      cr = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers/cen_report.rb") }
        .then { |path| File.read(path) }
      expect(cr).to include('Publisher.new(body: "CR")')

      tr = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers/technical_report.rb") }
        .then { |path| File.read(path) }
      expect(tr).to include('Publisher.new(body: "EN")')
    end

    it "rejects a publisher default claimed by two types" do
      yaml = File.read(cen_definition_path)
        .gsub('    publisher_default: "CWA"', '    publisher_default: "CR"')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.cen_workshop_agreement\.publisher_default: ambiguity: publisher default "CR"/,
        )
    end

    # feature 6 — fused URN segments
    it "generates the fused segments: the publisher group, the adopted MR " \
       "face and the stage code" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      urn = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/urn_generator.rb") }
        .then { |path| File.read(path) }
      expect(urn).to include('group.map(&:downcase).join("-")')
      expect(urn).to include('mr.tr("._", "::")')
      expect(urn).to include('segments << "stage." + code.to_s')
      expect(urn).to include('["amd", id.number, id.year]')
      expect(urn).to include('"plus"')
    end

    it "rejects an adopted face with no declared dispatch (the face renders " \
       "the hook-provided adoption — removing the section is a compile error)" do
      yaml = File.read(cen_definition_path)
        .gsub(/^adopted:\n(?:  .*\n)+\n/, "")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /templates\.canonical: \{adopted\} is a compiler-generated supplement-run capture/,
        )
    end

    it "rejects a fused adopted-MR segment without the adopted dispatch" do
      yaml = File.read(cen_definition_path)
        .gsub(/^adopted:\n(?:  .*\n)+\n/, "")
        .gsub(" {adopted}", "")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.official\[\d+\]\.adopted_mr: the definition declares no `adopted:` dispatch/,
        )
    end
  end

  describe "the numeric kinds (issue #151)" do
    it "binds a kind: integer capture as an Integer and emits the integer column" do
      result = compile_definition(<<~YAML)
        pfs: 1
        scheme: intdemo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types: { base: { key: demo } }
        grammar: { digit: "%x30-39" }
        fields:
          number: { pattern: "1*digit", kind: string }
          ordinal: { pattern: "1*digit", kind: integer }
        templates: { canonical: '"DEMO " {number} "-" {ordinal}' }
        urn: { namespace: demo, schema: { atoms: [], types: [] } }
        examples:
          positives:
            - input: "DEMO 1-42"
              renders: "DEMO 1-42"
      YAML

      # the compiled capture is a NUMBER, not the capture text
      expect(result.captures.fetch("DEMO 1-42").fetch(:ordinal)).to eq(42)
      expect(result.captures.fetch("DEMO 1-42").fetch(:ordinal)).to be_a(Integer)

      identifier = result.ruby_files.find { |p| p.end_with?("/identifier.rb") }
      expect(File.read(identifier)).to include("attribute :ordinal, :integer")
      # the shared-column number keeps its inherited string kind
      expect(File.read(identifier)).to include("attribute :number, :string")
    end

    it "declares and assigns the numeric column on the scheme-mode shared base" do
      result = compile_definition(<<~YAML)
        pfs: 1
        scheme: numdemo
        organization: { name: Demo, publisher: NM, prefixes: ["NM"] }
        grammar: { digit: "%x30-39" }
        types:
          standard:
            key: nmstd
            title: "NM Standard"
            short: "NM"
            tag: "pubid:numdemo:standard"
          report:
            key: nmrep
            title: "NM Report"
            short: "NM R"
            tag: "pubid:numdemo:report"
            tokens: ["R"]
        fields:
          publisher:
            pattern: '("NM" / "R")'
            kind: string
          ordinal:
            pattern: "1*digit"
            kind: integer
        templates: { canonical: '{publisher} " " {ordinal}' }
        urn:
          namespace: numdemo
          official:
            - { field: publisher, lower: true }
            - { field: ordinal }
          schema:
            atoms:
              - { path: ordinal, prefix: ordinal }
            types:
              - { type: "pubid:numdemo_pfs:standard", token: nmstd, core: [] }
        examples:
          positives:
            - input: "NM 42"
              renders: "NM 42"
      YAML

      identifier = result.ruby_files.find { |p| p.end_with?("/identifier.rb") }
      # the shared base declares the numeric column with its kind
      expect(File.read(identifier)).to include("attribute :ordinal, :integer")
      builder = result.ruby_files.find { |p| p.end_with?("/builder.rb") }
      # and the builder assigns the bound Integer whole
      expect(File.read(builder)).to include("identifier.ordinal = data[:ordinal] if data[:ordinal]")
    end

    it "rejects kind: integer on a shared ::Pubid::Identifier column (the " \
       "fleet retype ruling)" do
      yaml = File.read(doi_definition_path)
        .sub(/^fields:\n/, "fields:\n  number:\n    pattern: '2*digit'\n    kind: integer\n")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.number\.kind: "number" is a shared ::Pubid::Identifier column/,
        )
    end

    it "rejects kind: integer with sub_numbering (the separator fold is " \
       "string-kind machinery)" do
      yaml = File.read(doi_definition_path)
        .sub(/    kind: string/, "    kind: integer\n    sub_numbering:\n      separators: [\".\"]")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.\w+\.sub_numbering: a numeric kind carries no sub-numbering/,
        )
    end

    it "rejects kind: integer on a calendar field (the Components::Date fold " \
       "is string-kind)" do
      yaml = File.read(doi_definition_path)
        .sub(/kind: string/, "kind: integer")
        .sub("fields:\n  prefix:", "fields:\n  year:\n    pattern: '4digit'\n    kind: integer\n  prefix:")
        .sub("templates:", "date:\n  fields: [year]\n\ntemplates:")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /date\.fields: a calendar field is string-kind/,
        )
    end

    it "still rejects an unsupported kind, citing the numeric widening" do
      yaml = File.read(doi_definition_path).sub(/kind: string/, "kind: float")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /unsupported field kind "float".*and `integer` \(a numeric kind/,
        )
    end
  end

  describe "the tail-facet declaration (pubid#865, pubid#866)" do
    let(:cen_definition_path) do
      File.join(PFS_REPO_ROOT, "definitions/cen.pfs")
    end

    it "emits the declared plain columns with their defaults and equality-ignored flags" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      identifier = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifier.rb") }
        .then { |path| File.read(path) }
      expect(identifier).to include("attribute :sheet, :string")
      expect(identifier).to include('attribute :part_separator, :string, default: -> { "-" }')
      expect(identifier).to include('attribute :interpretation_sheet_separator, :string, default: -> { "/" }')
      expect(identifier).to include("equality_ignored :part_separator")
      expect(identifier).to include("equality_ignored :interpretation_sheet_separator")
      expect(identifier).to include("equality_ignored :draft_amendment_year_separator")

      builder = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/builder.rb") }
        .then { |path| File.read(path) }
      expect(builder).to include("identifier.sheet = present_string(data[:sheet])")
      expect(builder).to include("identifier.interpretation_sheet = present_string(data[:interpretation_sheet])")
    end

    it "emits the urn word segments and the urn-mapped stage code" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      urn = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/urn_generator.rb") }
        .then { |path| File.read(path) }
      expect(urn).to include('segments << "sheet" if @identifier.sheet')
      expect(urn).to include('segments << "is" if @identifier.interpretation_sheet')
      expect(urn).to include('segments << "amd" if @identifier.draft_amendment_number')
      expect(urn).to include('URN_draft_amendment_stage')
      expect(urn).to include('"Fpr" => "final_proposal"')
    end

    it "emits the declared schema facets and atoms" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      schema = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/pubid_urn_schema.rb") }
        .then { |path| File.read(path) }
      expect(schema).to include('facet "part_separator", "partsep"')
      expect(schema).to include('facet "draft_amendment_year_separator", "damdyearsep"')
      expect(schema).to include('atom "sheet", "sheet"')
      expect(schema).to include('atom "draft_amendment_number", "damdnum"')
    end

    it "types the adopted edition column as the shared Components::Edition" do
      result = compile_definition(File.read(cen_definition_path), flavor_key: "cen_pfs")

      wrapper = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/identifiers/adopted_european_norm.rb") }
        .then { |path| File.read(path) }
      expect(wrapper).to include("attribute :edition, ::Pubid::Components::Edition")

      builder = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/builder.rb") }
        .then { |path| File.read(path) }
      expect(builder).to include('ADOPTED_EDITION_FACE = "ED"')
      expect(builder).to include('ADOPTED_EDITION_KIND = "edition"')

      renderer = result.ruby_files
        .find { |path| path.end_with?("cen_pfs/renderer.rb") }
        .then { |path| File.read(path) }
      expect(renderer).to include("edition.respond_to?(:number)")
    end

    it "rejects a default on a non-string field" do
      yaml = File.read(doi_definition_path)
        .sub("    kind: string", "    kind: integer\n    default: \"1\"")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.prefix\.default: must be a string default value on a string field/,
        )
    end

    it "rejects a non-boolean equality_ignored" do
      yaml = File.read(doi_definition_path)
        .sub("    kind: string", "    kind: string\n    equality_ignored: \"yes\"")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.prefix\.equality_ignored: must be a boolean/,
        )
    end

    it "rejects a word segment with no guard field" do
      yaml = File.read(cen_definition_path)
        .sub('    - { word: "sheet", guard: sheet }', '    - { word: "sheet" }')

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.official\[3\]\.guard: must name a declared field/,
        )
    end

    it "rejects a guard on a segment that is not a word segment" do
      yaml = File.read(cen_definition_path)
        .sub("    - { field: sheet }", "    - { field: sheet, guard: sheet }")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.official\[4\]\.guard: is only declared on a \{word:, guard:\} segment/,
        )
    end

    it "rejects a schema facet naming an unknown column" do
      yaml = File.read(cen_definition_path)
        .sub("      - { path: part_separator, name: partsep }",
             "      - { path: nope, name: partsep }")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /urn\.schema\.facets\[0\]: unknown field path "nope"/,
        )
    end

    it "rejects an unsupported adopted edition column kind" do
      yaml = File.read(cen_definition_path)
        .sub("    kind: edition", "    kind: number")

      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /adopted\.edition\.kind: unsupported edition column kind "number"/,
        )
    end
  end

  describe "the committed bsi_pfs outputs (pubid-testsuite#190)" do
    let(:bsi_definition_path) do
      File.join(PFS_REPO_ROOT, "definitions/bsi.pfs")
    end

    it "recompiles definitions/bsi.pfs byte-identically (generation is deterministic)" do
      dir = Dir.mktmpdir("pfs-golden")
      result = described_class.compile(
        bsi_definition_path,
        source_rel: "definitions/bsi.pfs",
        flavor_key: "bsi_pfs",
        grammar_out: File.join(dir, "bsi_pfs.parg"),
        artifact_out: File.join(dir, "bsi_pfs.json"),
        repo_root: PFS_REPO_ROOT,
        parsanol_version: ENV.fetch("PARSANOL_VERSION", "1.5.1.0"),
      )

      committed = File.read(File.join(PFS_REPO_ROOT, "grammars/bsi_pfs.parg"))
      expect(result.grammar_text).to eq(committed)
      expect(File.read(result.artifact_path))
        .to eq(File.read(File.join(PFS_REPO_ROOT, "artifacts/bsi_pfs.json")))
    end
  end

  describe "the #190 declaration surfaces (wrapper/select/map/pad/suffix)" do
    let(:map_definition) do
      <<~YAML
        pfs: 1
        scheme: mapdemo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types:
          base:
            key: mdstd
            title: "Demo Standard"
            short: "DEMO"
            tag: "pubid:mapdemo:standard"
          report:
            key: mdrep
            title: "Demo Report"
            short: "R"
            tag: "pubid:mapdemo:report"
            tokens: ["R"]
        grammar: { digit: "%x30-39" }
        fields:
          publisher: { pattern: '("DEMO" / "R")', kind: string }
          number: { pattern: "1*digit", kind: string }
          sep:
            pattern: '(":" / " ")'
            kind: string
            map: { ':': colon, ' ': space }
            render: { colon: ":", space: " " }
        templates: { canonical: '{publisher} " " {number} {sep} "X"' }
        urn: { namespace: mapdemo, schema: { atoms: [], types: [] } }
        examples:
          positives:
            - input: "DEMO 1:X"
              renders: "DEMO 1:X"
            - input: "DEMO 1 X"
              renders: "DEMO 1 X"
      YAML
    end

    let(:pad_definition) do
      <<~YAML
        pfs: 1
        scheme: paddemo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types:
          base:
            key: pdstd
            title: "Demo Standard"
            short: "DEMO"
            tag: "pubid:paddemo:standard"
          report:
            key: pdrep
            title: "Demo Report"
            short: "R"
            tag: "pubid:paddemo:report"
            tokens: ["R"]
        grammar: { digit: "%x30-39" }
        fields:
          publisher: { pattern: '("DEMO" / "R")', kind: string }
          number: { pattern: "1*digit", kind: string }
          month: { pattern: "2digit", kind: integer, pad: 2 }
        templates: { canonical: '{publisher} " " {number} ":" {month}' }
        urn:
          namespace: paddemo
          official:
            - { field: publisher, lower: true }
            - { field: number }
            - { field: month }
          schema:
            atoms:
              - { path: month, prefix: month, kind: int }
            types: []
        examples:
          positives:
            - input: "DEMO 1:09"
              renders: "DEMO 1:09"
      YAML
    end

    let(:wrap_definition) do
      <<~YAML
        pfs: 1
        scheme: wrapdemo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types:
          base:
            key: wdstd
            title: "Demo Standard"
            short: "DEMO"
            tag: "pubid:wrapdemo:standard"
          branch:
            key: wdbr
            title: "Demo Branch"
            short: "DEMO"
            tag: "pubid:wrapdemo:branch"
            select: branch_sep
          addendum_document:
            key: wdad
            title: "Addendum Document"
            short: "Addendum"
            tag: "pubid:wrapdemo:addendum-document"
            wrapper:
              select: addendum_number
              columns: [addendum_number, addendum_year, addendum_type]
              drop: [addendum_type]
        grammar: { digit: "%x30-39" }
        fields:
          publisher: { pattern: '"DEMO"', kind: string }
          number: { pattern: "1*digit", kind: string }
          branch_sep: { pattern: '(":" / " ")', kind: string }
          addendum_type: { pattern: '"No\\."', kind: string, equality_ignored: true }
          addendum_number: { pattern: "1*digit", kind: string }
          addendum_year: { pattern: "4digit", kind: integer }
        templates:
          canonical: '({publisher} " " {number} {branch_sep} "Branch" / {publisher} " " {number} ":" {addendum_type} " " {addendum_number} ":" {addendum_year})'
        urn:
          namespace: wrapdemo
          schema:
            atoms:
              - { path: branch_sep, prefix: bsep }
              - { path: addendum_number, prefix: addn }
              - { path: addendum_year, prefix: addy, kind: int }
            types: []
        examples:
          positives:
            - input: "DEMO 1:Branch"
              renders: "DEMO 1:Branch"
            - input: "DEMO 1:No. 2:1990"
              renders: "DEMO 1:No. 2:1990"
      YAML
    end

    let(:suffix_definition) do
      <<~YAML
        pfs: 1
        scheme: sufdemo
        organization: { name: Demo, publisher: DEMO, prefixes: ["DEMO "] }
        types:
          base:
            key: sfstd
            title: "Demo Standard"
            short: "DEMO"
            tag: "pubid:sufdemo:standard"
        grammar: { digit: "%x30-39", upper: "%x41-5A" }
        fields:
          publisher: { pattern: '"DEMO"', kind: string }
          number: { pattern: "1*digit", kind: string }
          year: { pattern: "4digit", kind: string }
        supplements:
          run: supplements
          item: supplement
          kind: supplement_kind
          number: supplement_number
          number_kind: string
          date: [year]
          wrappers:
            amendment:
              face: "A"
              tag: "pubid:sufdemo:amendment"
              title: "Amendment"
              fields: [year]
              mr: [amd, number, year]
              urn: [amd, number, year]
              suffix: { word: "AMD", flag: amd_suffix_form }
          consolidated:
            tag: "pubid:sufdemo:consolidated-identifier"
            title: "Consolidated identifier"
        templates:
          canonical: '{publisher} " " {number} [":" {year}] [{supplements}]'
        urn:
          namespace: sufdemo
          schema:
            atoms:
              - { path: year, prefix: year }
              - { path: identifiers, prefix: ids, kind: ids }
            types: []
        examples:
          positives:
            - input: "DEMO 1:1990+A2:1995"
              renders: "DEMO 1:1990+A2:1995"
            - input: "DEMO 1 AMD2"
              renders: "DEMO 1 AMD2"
      YAML
    end

    it "applies a declared value map in the generated builder and renders through the face map" do
      result = compile_definition(map_definition)
      builder = result.ruby_files.find { |p| p.end_with?("/builder.rb") }
      source = File.read(builder)
      expect(source).to include("SEP_MAP = {")
      expect(source).to include("\":\" => \"colon\",")
      expect(source).to include("\" \" => \"space\",")
      expect(source)
        .to include("identifier.sep = SEP_MAP.fetch(unwrap(data[:sep]).to_s) if data[:sep]")
      renderer = result.ruby_files.find { |p| p.end_with?("/renderer.rb") }
      expect(File.read(renderer)).to include("FACE_sep")
    end

    it "binds a padded integer as text and casts it with base 10" do
      result = compile_definition(pad_definition)
      capture = result.captures.fetch("DEMO 1:09")
      expect(capture.fetch(:month)).to eq("09")
      expect(capture.fetch(:month)).to be_a(String)

      identifier = result.ruby_files.find { |p| p.end_with?("/identifier.rb") }
      expect(File.read(identifier)).to include("attribute :month, :integer")
      builder = result.ruby_files.find { |p| p.end_with?("/builder.rb") }
      expect(File.read(builder))
        .to include("identifier.month = Integer(unwrap(data[:month]).to_s, 10) if data[:month]")
      renderer = result.ruby_files.find { |p| p.end_with?("/renderer.rb") }
      expect(File.read(renderer)).to include("format(\"%02d\", root.month)")
    end

    it "rejects pad on a non-integer field" do
      yaml = pad_definition.sub(
        'month: { pattern: "2digit", kind: integer, pad: 2 }',
        'month: { pattern: "2digit", kind: string, pad: 2 }',
      )
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.month\.pad: pad applies to an integer field only/,
        )
    end

    it "rejects a pad width outside 1..6" do
      yaml = pad_definition.sub("pad: 2 }", "pad: 9 }")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /fields\.month\.pad: must be an integer width 1\.\.6/,
        )
    end

    it "emits the wrapper type: base leaf, wrapper columns, compact_hash, unwrap" do
      result = compile_definition(wrap_definition)
      expect(result.captures.fetch("DEMO 1:No. 2:1990").fetch(:addendum_year)).to eq(1990)

      builder = File.read(result.ruby_files.find { |p| p.end_with?("/builder.rb") })
      expect(builder).to include("WRAPPER_ADDENDUM_DOCUMENT_COLUMNS = [")
      expect(builder).to include("return build_wrapper_addendum_document(data) if data[:addendum_number]")
      expect(builder).to include("def build_wrapper_addendum_document(data)")
      expect(builder).to include("return Identifiers::Branch if data[:branch_sep]")

      wrapper = File.read(result.ruby_files
        .find { |p| p.end_with?("/identifiers/addendum_document.rb") })
      expect(wrapper).to include("attribute :base, ::Pubid::")
      expect(wrapper).to include("def self.compact_hash(_model, hash)")
      expect(wrapper).to include("hash.delete(\"addendum_type\")")
      expect(wrapper).to include("def root")

      identifier = File.read(result.ruby_files.find { |p| p.end_with?("/identifier.rb") })
      expect(identifier).to include("attribute :addendum_year, :integer")
      expect(identifier).to include("equality_ignored :addendum_type")

      renderer = File.read(result.ruby_files.find { |p| p.end_with?("/renderer.rb") })
      expect(renderer).to include("wrapped = nil")
      expect(renderer)
        .to include("if root.is_a?(Identifiers::AddendumDocument) && root.base")
    end

    it "rejects a wrapper type that is also a designation" do
      yaml = wrap_definition.sub(
        "    tag: \"pubid:wrapdemo:addendum-document\"\n    wrapper:",
        "    tag: \"pubid:wrapdemo:addendum-document\"\n    designation: face\n    tokens: [\"AD\"]\n    wrapper:",
      )
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.addendum_document\.wrapper: a wrapper type is neither adopted nor a designation/,
        )
    end

    it "rejects wrapper drop columns outside the wrapper's own columns" do
      yaml = wrap_definition.sub("drop: [addendum_type]", "drop: [publisher]")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.addendum_document\.wrapper\.drop: names columns outside the wrapper's own/,
        )
    end

    it "rejects a select leaf carrying a wrapper" do
      yaml = wrap_definition.sub(
        "    select: branch_sep\n",
        "    select: branch_sep\n    wrapper:\n      select: branch_sep\n",
      )
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.branch\.select: a selected leaf is neither adopted, a designation nor a wrapper/,
        )
    end

    it "rejects drop columns on a type with no select or wrapper" do
      yaml = wrap_definition.sub("    select: branch_sep\n", "    drop: [branch_sep]\n")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /types\.branch\.drop: drop columns belong to a `select:` leaf or a `wrapper:` type/,
        )
    end

    it "emits the supplement suffix face: grammar rule, flag, renderer member branch" do
      result = compile_definition(suffix_definition)
      expect(result.grammar_text).to include("\"A\" as supplement_kind \"MD\" as supplements_suffix")
      expect(result.captures.fetch("DEMO 1 AMD2").to_s).to include("supplements_suffix")

      builder = File.read(result.ruby_files.find { |p| p.end_with?("/builder.rb") })
      expect(builder)
        .to include("attrs[:amd_suffix_form] = true if unwrap(item[:supplements_suffix] || item[\"supplements_suffix\"])")
      expect(builder).to include("item[:supplements_suffix]")

      amendment = File.read(result.ruby_files
        .find { |p| p.end_with?("/identifiers/amendment.rb") })
      expect(amendment)
        .to include("attribute :amd_suffix_form, :boolean, default: -> { false }")

      renderer = File.read(result.ruby_files.find { |p| p.end_with?("/renderer.rb") })
      expect(renderer)
        .to include("member.is_a?(Identifiers::Amendment) && member.amd_suffix_form")
      expect(renderer).to include("run << \" AMD\#{member.number.to_s.match?(/\\A\\d+\\z/) ? '' : ' '}\#{member.number}\"")
    end

    it "rejects a suffix word not opening with the wrapper face" do
      yaml = suffix_definition.sub("word: \"AMD\"", "word: \"BMD\"")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /supplements\.wrappers\.amendment\.suffix\.word: must be an upper-case word opening with the wrapper face/,
        )
    end

    it "rejects a suffix flag that is not a lower-case column name" do
      yaml = suffix_definition.sub("flag: amd_suffix_form", "flag: \"AMD Flag\"")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /supplements\.wrappers\.amendment\.suffix\.flag: must be a lower-case column name/,
        )
    end

    it "rejects the suffix face without the extended wrapper shape" do
      yaml = suffix_definition
        .sub("number_kind: string\n  date: [year]\n", "number_kind: integer\n  date: []\n")
        .sub(/  consolidated:\n    tag: "pubid:sufdemo:consolidated-identifier"\n    title: "Consolidated identifier"\n/, "")
      expect { validate_definition(yaml) }
        .to raise_error(
          Pubid::Grammar::Pfs::InvalidDefinition,
          /supplements\.wrappers\.amendment\.suffix: the suffix face needs the extended wrapper shape/,
        )
    end
  end
end
