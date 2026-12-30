# frozen_string_literal: true

module Pubid
  module Grammar
    module Pfs
      # Definition validation. Every check raises {InvalidDefinition} with
      # the citing rule — the section path of the offending declaration —
      # so the compiler's refusals are actionable (and spec-pinned).
      #
      # The v1 rules:
      #   * `pfs:` — exactly #{Pfs::SCHEMA_VERSION}; newer fails closed.
      #   * reserved tokens — `ed`, `amd`, `cor` are the edition/supplement
      #     machinery's tokens; a definition may not claim them as type
      #     keys/names, publisher or prefix tokens, or stage abbreviations.
      #   * ambiguity — two types with the same token set (key, tag, or
      #     stage abbreviation), or two structurally identical accept
      #     templates, are compile-time errors citing the conflict.
      #   * duplicate field names — rejected by the strict loader (silent
      #     last-key-wins is not a definition), plus field-vs-fragment
      #     name collisions here.
      #   * unknown keys — fail closed everywhere; `pfs:` versioning is
      #     additive, so an unknown key means a newer dialect, not noise.
      module Validator
        RESERVED_TOKENS = %w[ed amd cor].freeze
        NAME = /\A[a-z][a-z0-9_]*\z/
        TOKEN = /\A[A-Za-z][A-Za-z0-9_.\-:]*\z/
        SCHEME = /\A[a-z][a-z0-9_]*\z/
        TAG = /\Apubid:[a-z0-9_]+:[a-z0-9\-]+\z/

        TOP_LEVEL_KEYS = %w[
          pfs scheme title organization grammar types fields templates
          urn examples modules date supplements mr stages adopted
          serialization
        ].freeze

        # The kinds a field's list render may declare.
        LIST_RENDER_STYLES = %w[prefix infix].freeze
        # The kinds a urn.schema.types[] core entry may carry.
        CORE_KINDS = %w[string int].freeze
        # The MR segments a definition may hook (the shared
        # Renderers::MrString segment order minus the hooks the shared
        # model already answers: publisher reads the publisher attribute,
        # the rest are value slots a flavor fills).
        MR_SEGMENTS = %w[type number year edition].freeze

        module_function

        # @param raw [Hash] the strict-loaded definition
        # @param source_path [String] citing path for the header
        # @param source_sha [String] sha256 of the raw definition bytes
        # @param module_library [Hash{String => ModuleLibrary::Module}] the
        #   loaded module library (name → module); empty when absent
        # @return [Definition::Root]
        # @raise [InvalidDefinition]
        def validate(raw, source_path:, source_sha:, module_library: {})
          check_keys("definition", raw, TOP_LEVEL_KEYS)
          check_version(raw.fetch("pfs", nil))

          scheme = check_scheme(raw)
          organization = check_organization(raw)
          modules, module_bindings = check_modules(raw.fetch("modules", []), module_library, raw)
          grammar = check_grammar(raw, scheme, modules)
          # The merged fragment view: module fragments first, then the
          # definition's own. Names are unique across the view — the
          # module-aware collision checks guarantee it. Templates resolve
          # against it, so a composed definition names a module's face
          # (`en_face`) exactly like its own fragment.
          grammar = merged_grammar(modules, grammar)
          types = check_types(raw, scheme)
          stages = check_stages(raw["stages"])
          fields = check_fields(raw, scheme, grammar)
          check_wrapper_columns(types, fields)
          supplements, fields = check_supplements(raw["supplements"], fields)
          adopted = check_adopted(raw["adopted"], fields)
          templates = check_templates(raw, fields, grammar, adopted,
                                      raw.dig("supplements", "fragment", "field"))
          mr = check_mr(raw["mr"], fields)
          urn = check_urn(raw, fields, supplements, adopted)
          serialization = check_serialization(raw.fetch("serialization", nil))

          Definition::Root.new(
            source_path: source_path,
            source_sha: source_sha,
            scheme: scheme,
            title: raw["title"],
            organization: organization,
            grammar: grammar,
            types: types,
            fields: fields,
            templates: templates,
            urn: urn,
            examples: check_examples_shape(raw),
            modules: modules.freeze,
            module_bindings: module_bindings.freeze,
            date: check_date(raw.fetch("date", nil), fields),
            supplements: supplements,
            mr: mr,
            stages: stages,
            adopted: adopted,
            serialization: serialization,
          )
        end

        # serialization: — the wire shape. `flat_publisher` defaults to
        # true (the cen shape: the publisher column serializes as a bare
        # scalar, the copublishers as a list of scalars); `false` keeps
        # the lutaml component shapes ({"body": "DD"} — the coded-BSI
        # form). Absent section = the legacy flat shape.
        def check_serialization(raw)
          return Definition::Serialization.new(flat_publisher: true) if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("serialization", "must be a map")
          end
          check_keys("serialization", raw, %w[flat_publisher])
          flat = raw.fetch("flat_publisher", true)
          unless [true, false].include?(flat)
            raise InvalidDefinition.new("serialization.flat_publisher",
                                        "must be a boolean")
          end

          Definition::Serialization.new(flat_publisher: flat)
        end

        # Resolve the `modules:` entries against the library and run the
        # MODULE-AWARE checks the composition exists to enable:
        #
        #   * fragment collisions — a `grammar:` name claimed by two modules,
        #     or by a module and the definition, is a compile-time ambiguity
        #     citing both claimants (templates resolve against the merged
        #     view, so a collision is a silent rebinding if allowed);
        #   * token claims — a module token colliding with the definition's
        #     publisher, prefixes, type keys or stage abbreviations, or with
        #     a co-bound module's tokens, cites both (the module-aware form
        #     of the type-token ambiguity rule);
        #   * reserved tokens hold inside modules and their parameters too;
        #   * versioning — resolved and version-checked by the library
        #     (fail-closed on unknown and stale versions).
        def check_modules(entries, library, raw)
          entries ||= []
          unless entries.is_a?(Array)
            raise InvalidDefinition.new("modules",
                                        "must be an array of module bindings")
          end

          bindings = entries.map.with_index do |entry, i|
            rule = "modules[#{i}]"
            unless entry.is_a?(Hash)
              raise InvalidDefinition.new(
                rule,
                "must be {module:, version:[, parameters:]} — a bare module " \
                "name would let the version drift silently",
              )
            end
            check_keys(rule, entry, %w[module version parameters])
            name = entry["module"]
            unless name.is_a?(String) && ModuleLibrary::NAME.match?(name)
              raise InvalidDefinition.new("#{rule}.module",
                                          "must be a dotted module name, got #{name.inspect}")
            end
            version = entry["version"]
            unless version.is_a?(Integer)
              raise InvalidDefinition.new(
                "#{rule}.version",
                "must be the integer version the definition is written against",
              )
            end
            parameters = entry["parameters"] || {}
            unless parameters.is_a?(Hash)
              raise InvalidDefinition.new("#{rule}.parameters", "must be a map")
            end
            ModuleLibrary::Binding.new(
              name: name, version: version, parameters: parameters,
            )
          end

          resolved = ModuleLibrary.resolve(bindings, library)

          check_fragment_collisions(resolved)
          check_module_token_claims(resolved, raw)
          check_identity_base_modules(resolved, bindings)

          [resolved.map { |_, mod| mod }, bindings]
        end

        # Compile-time span of the identity declarations: a module whose
        # identity names the module carrying its adopted face holds the
        # definition to BINDING that module — an en.overlay composed
        # without iso.inner would declare a base the composition cannot
        # resolve.
        def check_identity_base_modules(resolved, bindings)
          bound = bindings.map(&:name)
          resolved.each do |binding, mod|
            base = mod.identity&.base_module
            next if base.nil? || bound.include?(base)

            raise InvalidDefinition.new(
              "modules",
              "module #{mod.name.inspect} (#{binding.name}) declares the " \
              "identity base #{base.inspect}, which the definition does not " \
              "bind — add it to `modules:` or the composition cannot resolve",
            )
          end
        end

        # A fragment name claimed twice across the composition — modules
        # first, then the definition — is an ambiguity, not an override.
        def check_fragment_collisions(resolved)
          seen = {}
          resolved.each do |binding, mod|
            mod.grammar.each_key do |name|
              if seen.key?(name)
                raise InvalidDefinition.new(
                  "modules",
                  "ambiguity: grammar rule #{name.inspect} is declared by " \
                  "#{seen[name]} and by module #{mod.name.inspect} " \
                  "(#{binding.name}) — templates resolve against the merged " \
                  "view, so a collision would be a silent rebinding",
                )
              end
              seen[name] = "module #{mod.name.inspect} (#{binding.name})"
            end
          end
          seen
        end

        # A module's claimed tokens must be unclaimed by every CO-BOUND
        # module: two modules fighting over one token is an unresolved
        # composition. Claims shared with the BINDING definition are
        # co-ownership, not competition — the definition binding a module
        # IS the sharing (its prefixes, publisher and stage abbreviations
        # may all name the module's spellings; the overlay's EN face is
        # the definition's head token and its stage abbreviation). The
        # claim is case-insensitive — head dispatch is.
        def check_module_token_claims(resolved, _raw)
          claimed = {}
          resolved.each do |binding, mod|
            mod.tokens.each do |token|
              owner = claimed[token.to_s.downcase.tr(":-_.", "")]
              next unless owner

              raise InvalidDefinition.new(
                "modules",
                "ambiguity: modules #{owner} and #{mod.name.inspect} " \
                "(#{binding.name}) both claim token #{token.inspect} — " \
                "co-bound modules must not compete for a token",
              )
            end
            mod.tokens.each do |token|
              claimed[token.to_s.downcase.tr(":-_.", "")] =
                "module #{mod.name.inspect} (#{binding.name})"
            end
          end
        end

        # The definition-side token inventory the module claims are checked
        # against: publisher, prefixes, type keys and stage abbreviations.
        def token_claims(raw)
          claims = {}
          org = raw["organization"] || {}
          claims[org["publisher"].to_s.downcase.tr(":-_.", "")] = "organization.publisher" if org["publisher"].is_a?(String)
          (org["prefixes"] || []).each do |token|
            claims[token.to_s.downcase.tr(":-_.", "")] = "organization.prefixes" if token.is_a?(String)
          end
          (raw["types"] || {}).each do |name, body|
            next unless body.is_a?(Hash)

            claims[body["key"].to_s.downcase.tr(":-_.", "")] = "types.#{name}.key" if body["key"].is_a?(String)
            (body.dig("stage", "abbr") || []).each do |abbr|
              claims[abbr.to_s.downcase.tr(":-_.", "")] = "types.#{name}.stage.abbr" if abbr.is_a?(String)
            end
          end
          claims
        end

        # The merged fragment view the templates reference and the PARG
        # generator emits: module fragments, then the definition's own.
        def merged_grammar(modules, grammar)
          modules.reduce({}) { |merged, mod| merged.merge(mod.grammar) }
                 .merge(grammar)
        end

        def check_version(value)
          unless value.is_a?(Integer)
            raise InvalidDefinition.new("pfs", "must be the integer #{Pfs::SCHEMA_VERSION}")
          end
          return if value == Pfs::SCHEMA_VERSION

          raise InvalidDefinition.new(
            "pfs",
            "definition declares pfs: #{value}; this compiler speaks pfs: " \
            "#{Pfs::SCHEMA_VERSION} (fail-closed: upgrade the compiler)",
          )
        end

        def check_scheme(raw)
          scheme = raw["scheme"]
          unless scheme.is_a?(String) && SCHEME.match?(scheme)
            raise InvalidDefinition.new("scheme",
                                        "must be a lower-case scheme key, got #{scheme.inspect}")
          end
          scheme
        end

        def check_keys(where, hash, allowed)
          return unless hash.is_a?(Hash)

          unknown = hash.keys - allowed
          return if unknown.empty?

          raise InvalidDefinition.new(
            where,
            "unknown key(s) #{unknown.map(&:inspect).join(', ')} — known: " \
            "#{allowed.join(', ')} (a key this compiler does not know means " \
            "a dialect newer than pfs:#{Pfs::SCHEMA_VERSION})",
          )
        end

        def check_organization(raw)
          org = raw["organization"]
          unless org.is_a?(Hash)
            raise InvalidDefinition.new("organization", "section is required")
          end
          check_keys("organization", org, %w[name publisher prefixes])

          name = org["name"]
          unless name.is_a?(String) && !name.empty?
            raise InvalidDefinition.new("organization.name", "must be a string")
          end

          publisher = org["publisher"]
          unless publisher.is_a?(String) && TOKEN.match?(publisher)
            raise InvalidDefinition.new(
              "organization.publisher",
              "must be a token, got #{publisher.inspect}",
            )
          end
          check_reserved("organization.publisher", publisher)

          prefixes = org["prefixes"]
          unless prefixes.is_a?(Array) && prefixes.all? do |p|
            p.is_a?(String) && !p.empty?
          end
            raise InvalidDefinition.new(
              "organization.prefixes",
              "must be an array of head-dispatch tokens",
            )
          end
          prefixes.each_with_index do |token, i|
            check_reserved("organization.prefixes[#{i}]", token)
          end

          Definition::Organization.new(
            name: name, publisher: publisher, prefixes: prefixes.freeze,
          )
        end

        def check_grammar(raw, scheme, resolved_modules = [])
          fragments = raw["grammar"] || {}
          unless fragments.is_a?(Hash)
            raise InvalidDefinition.new("grammar", "must be a map of rule name → term")
          end
          check_grammar_map(fragments, "grammar")
          # Module-aware collision: the definition may not re-claim a name a
          # bound module already declared (the merged view would make the
          # definition's copy a silent override).
          resolved_modules.each do |mod|
            fragments.each_key do |name|
              next unless mod.grammar.key?(name)

              raise InvalidDefinition.new(
                "grammar.#{name}",
                "ambiguity: grammar rule #{name.inspect} is already declared by " \
                "module #{mod.name.inspect} — the definition and its modules " \
                "must not compete for a rule name",
              )
            end
          end
          fragments.freeze
        end

        # The shared fragment checks (rule names, single-line terms,
        # balanced quotes/brackets), citable under any prefix — the
        # definition's `grammar:` and a module's `grammar:` both use it.
        #
        # The NAMED-SEGMENTS rule (owner directive 2026-11-13, PFS v2):
        # a fragment's term may not carry an UNNAMED capture — a
        # parenthesized group without an explicit `as name`. The grammar
        # is read by every consuming body, so every segment it produces
        # carries a semantic name (number, publisher, copublisher, ...);
        # the compiler names its own generated rules the same way, and an
        # anonymous group in a hand-written fragment is a compile-time
        # rejection citing the rule, never an anonymous node on the wire.
        def check_grammar_map(fragments, prefix)
          fragments.each do |name, term|
            unless name.is_a?(String) && NAME.match?(name)
              raise InvalidDefinition.new("#{prefix}.#{name}",
                                          "rule name must be lower-case snake_case")
            end
            unless term.is_a?(String) && !term.empty?
              raise InvalidDefinition.new("#{prefix}.#{name}", "term must be a string")
            end
            unless single_line?(term)
              raise InvalidDefinition.new(
                "#{prefix}.#{name}",
                "term spans multiple lines — edition-2 line discipline is the " \
                "compiler's job; a fragment is a single-line term",
              )
            end
            unless balanced?(term)
              raise InvalidDefinition.new("#{prefix}.#{name}",
                                          "unbalanced quotes or brackets")
            end
            unnamed_capture = unnamed_capture_in(term)
            if unnamed_capture
              raise InvalidDefinition.new(
                "#{prefix}.#{name}",
                "unnamed capture: every grammar segment must carry a semantic " \
                "name (… ) as number … — the generated grammar is read by the " \
                "consuming bodies, so an anonymous group is rejected at compile " \
                "time (owner directive 2026-11-13: PFS names every segment)",
              )
            end
          end
        end

        # The offset of the first parenthesized group in +term+ that
        # carries no `as name` — the named-segments rejection's witness.
        # Quote-aware; a group is named iff the run after its closing
        # paren is `as <name>` (a nested group must be named too — the
        # rule names every segment, not only the outermost).
        def unnamed_capture_in(term)
          depth = 0
          quote = false
          term.each_char.with_index do |char, i|
            case char
            when '"' then quote = !quote
            when "("
              depth += 1 unless quote
            when ")"
              next if quote

              depth -= 1
              next if depth.positive?

              rest = term[(i + 1)..].to_s.lstrip
              return i unless rest.match?(/\Aas\s+[a-z][a-z0-9_]*(?![a-z0-9_])/)
            end
          end
          nil
        end

        def check_types(raw, scheme)
          types = raw["types"]
          unless types.is_a?(Hash) && !types.empty?
            raise InvalidDefinition.new("types", "at least one type is required")
          end

          seen_keys = {}
          seen_tags = {}
          seen_abbrs = {}
          seen_tokens = {}
          seen_publisher_defaults = {}
          types.map do |name, body|
            unless name.is_a?(String) && NAME.match?(name)
              raise InvalidDefinition.new("types.#{name}", "type name must be snake_case")
            end
            check_keys("types.#{name}", body,
                       %w[key web title short tag stage tokens publisher_default adopted designation wrapper select drop])

            key = body["key"]
            unless key.is_a?(String) && NAME.match?(key)
              raise InvalidDefinition.new("types.#{name}.key",
                                          "must be a lower-case token, got #{key.inspect}")
            end
            check_reserved("types.#{name}.key", key)
            if seen_keys.key?(key)
              raise InvalidDefinition.new(
                "types.#{name}.key",
                "ambiguity: type key #{key.inspect} is already claimed by type " \
                "#{seen_keys[key].inspect} — two types with identical token sets " \
                "are a compile-time error",
              )
            end
            seen_keys[key] = name

            tag = body["tag"] || "pubid:#{scheme}:#{name}"
            unless tag.is_a?(String) && TAG.match?(tag)
              raise InvalidDefinition.new("types.#{name}.tag",
                                          "must match pubid:<flavor>:<type>, got #{tag.inspect}")
            end
            if seen_tags.key?(tag)
              raise InvalidDefinition.new(
                "types.#{name}.tag",
                "ambiguity: wire tag #{tag.inspect} already claimed by " \
                "#{seen_tags[tag].inspect}",
              )
            end
            seen_tags[tag] = name

            stage = check_stage(name, body["stage"], seen_abbrs)
            adopted = body["adopted"] || false
            unless [true, false].include?(adopted)
              raise InvalidDefinition.new("types.#{name}.adopted",
                                          "must be a boolean")
            end
            tokens = check_type_tokens(name, body["tokens"], seen_tokens,
                                       seen_abbrs)
            publisher_default = body["publisher_default"]
            designation = body["designation"] || false
            unless [true, false, "face"].include?(designation)
              raise InvalidDefinition.new(
                "types.#{name}.designation",
                "must be a boolean, or \"face\" (the face-only designation — " \
                "the token selects the class and prints the face, nothing " \
                "serializes beyond _type)",
              )
            end
            if designation
              # The designation shape (either mode): the designation token
              # is not a publisher — the column keeps the organization
              # default, so a publisher_default would re-introduce the
              # column default the designation exists to avoid.
              if publisher_default
                raise InvalidDefinition.new(
                  "types.#{name}.designation",
                  "a designation type cannot carry publisher_default — the " \
                  "designation token selects the class and prints the face, " \
                  "the column keeps the organization publisher",
                )
              end
              unless designation == "face"
                unless stage
                  raise InvalidDefinition.new(
                    "types.#{name}.designation",
                    "a designation type must declare its stage — the type/" \
                    "stage/typed_stage trio the identifier carries is the " \
                    "stage registry entry",
                  )
                end
              end
            end
            select = body["select"]
            if select && !(select.is_a?(String) && NAME.match?(select))
              raise InvalidDefinition.new("types.#{name}.select",
                                          "must name the selecting field, got #{select.inspect}")
            end
            leaf_drop = body["drop"] || []
            if wrapper_raw = body["wrapper"]
              unless leaf_drop.empty?
                raise InvalidDefinition.new("types.#{name}.drop",
                                            "a wrapper declares its drop columns under `wrapper:`")
              end
            end
            unless leaf_drop.is_a?(Array) && leaf_drop.all? { |c| c.is_a?(String) && NAME.match?(c) }
              raise InvalidDefinition.new("types.#{name}.drop",
                                          "must be a list of field names, got #{leaf_drop.inspect}")
            end
            if select && (adopted || designation || body["wrapper"])
              raise InvalidDefinition.new(
                "types.#{name}.select",
                "a selected leaf is neither adopted, a designation nor a wrapper",
              )
            end
            if body["wrapper"].nil? && !leaf_drop.empty? && select.nil?
              raise InvalidDefinition.new(
                "types.#{name}.drop",
                "drop columns belong to a `select:` leaf or a `wrapper:` type",
              )
            end
            wrapper = check_type_wrapper(name, body["wrapper"])
            if wrapper && (adopted || designation)
              raise InvalidDefinition.new(
                "types.#{name}.wrapper",
                "a wrapper type is neither adopted nor a designation — its " \
                "class is selected by the `select:` capture, and its base " \
                "leaf carries the head dispatch",
              )
            end
            if publisher_default && !adopted
              unless publisher_default.is_a?(String) && TOKEN.match?(publisher_default)
                raise InvalidDefinition.new(
                  "types.#{name}.publisher_default",
                  "must be the publisher token the type defaults to, " \
                  "got #{publisher_default.inspect}",
                )
              end
              if seen_publisher_defaults.key?(publisher_default)
                raise InvalidDefinition.new(
                  "types.#{name}.publisher_default",
                  "ambiguity: publisher default #{publisher_default.inspect} is " \
                  "already claimed by type #{seen_publisher_defaults[publisher_default].inspect}",
                )
              end
              seen_publisher_defaults[publisher_default] = name
            end

            Definition::Type.new(
              name: name,
              key: key,
              web: body["web"] || key,
              title: body["title"] || key,
              short: body["short"] || key,
              tag: tag,
              stage: stage,
              tokens: tokens,
              publisher_default: publisher_default,
              adopted: adopted,
              designation: designation,
              wrapper: wrapper,
              select: select,
              drop: leaf_drop.freeze,
            )
          end
        end

        # types.<name>.wrapper: {select:, columns: [, drop:]} — the capture
        # that selects the wrapper class, the wrapper-owned columns
        # (default: the selecting capture alone) and the render-only
        # facets dropped from the wire (default: none).
        def check_type_wrapper(type_name, raw)
          return nil if raw.nil?

          rule = "types.#{type_name}.wrapper"
          unless raw.is_a?(Hash)
            raise InvalidDefinition.new(rule, "must be a map")
          end
          check_keys(rule, raw, %w[select columns drop])
          select = raw["select"]
          unless select.is_a?(String) && NAME.match?(select)
            raise InvalidDefinition.new("#{rule}.select",
                                        "must name the selecting field, got #{select.inspect}")
          end
          columns = raw.fetch("columns", [select])
          unless columns.is_a?(Array) && !columns.empty? && columns.all? { |c| c.is_a?(String) && NAME.match?(c) }
            raise InvalidDefinition.new("#{rule}.columns",
                                        "must be a non-empty list of field names, got #{columns.inspect}")
          end
          drop = raw.fetch("drop", [])
          unless drop.is_a?(Array) && drop.all? { |c| c.is_a?(String) && NAME.match?(c) }
            raise InvalidDefinition.new("#{rule}.drop",
                                        "must be a list of field names, got #{drop.inspect}")
          end
          unless (drop - columns).empty?
            raise InvalidDefinition.new(
              "#{rule}.drop",
              "names columns outside the wrapper's own: #{(drop - columns).inspect}",
            )
          end
          columns = ([select] + columns).uniq.freeze unless columns.include?(select)

          Definition::TypeWrapper.new(select: select, columns: columns, drop: drop.freeze)
        end

        # Every wrapper declaration names declared MODEL columns (a
        # builder-only capture is the base leaf's own input, never a
        # wrapper column).
        def check_wrapper_columns(types, fields)
          # The selected leaves: the selecting capture and the dropped
          # columns are plain model columns too.
          types.select(&:select).each do |type|
            ([type.select] + type.drop).each do |name|
              field = fields.find { |f| f.name == name }
              unless field && !field.builder_only && field.kind != "list"
                raise InvalidDefinition.new(
                  "types.#{type.name}.select",
                  "must name a plain model column, got #{name.inspect}",
                )
              end
            end
          end
          types.select(&:wrapper).each do |type|
            names = [type.wrapper.select] + type.wrapper.columns
            names.uniq.each do |name|
              field = fields.find { |f| f.name == name }
              unless field
                raise InvalidDefinition.new(
                  "types.#{type.name}.wrapper",
                  "names undeclared field #{name.inspect}",
                )
              end
              if field.builder_only || field.kind == "list"
                raise InvalidDefinition.new(
                  "types.#{type.name}.wrapper",
                  "#{name.inspect} must be a plain model column (kind string or " \
                  "integer), got a #{field.builder_only ? 'builder-only' : 'list'} capture",
                )
              end
            end
          end
        end

        # The grammar spellings that select a type (issue #121 feature 1,
        # multi-type declared emission): a type-position token ("TR") or a
        # publisher-position token ("CR"). Tokens are unique across types,
        # and a type's stage abbreviations may not double as another type's
        # tokens — one spelling selects exactly one class.
        def check_type_tokens(type_name, tokens, seen_tokens, seen_abbrs)
          return [].freeze if tokens.nil?

          unless tokens.is_a?(Array) && tokens.all?(String) && !tokens.empty?
            raise InvalidDefinition.new(
              "types.#{type_name}.tokens",
              "must be a non-empty array of grammar spellings, got #{tokens.inspect}",
            )
          end
          tokens.each_with_index do |token, i|
            unless TOKEN.match?(token)
              raise InvalidDefinition.new("types.#{type_name}.tokens[#{i}]",
                                          "must be a grammar spelling, got #{token.inspect}")
            end
            owner = seen_tokens[token.upcase]
            if owner
              raise InvalidDefinition.new(
                "types.#{type_name}.tokens[#{i}]",
                "ambiguity: token #{token.inspect} already selects type " \
                "#{owner.inspect} — one spelling selects exactly one class",
              )
            end
            stage_owner = seen_abbrs[token.upcase]
            if stage_owner && stage_owner != type_name
              raise InvalidDefinition.new(
                "types.#{type_name}.tokens[#{i}]",
                "ambiguity: token #{token.inspect} is also a draft-stage " \
                "abbreviation of type #{stage_owner.inspect}",
              )
            end
            seen_tokens[token.upcase] = type_name
          end
          tokens.freeze
        end

        # The declared draft stages (issue #121 feature 2): `stages.<key>`
        # names the serialized code ("pren"), its accepted spellings
        # ("prEN") and the official-URN stage code ("proposal"). The
        # spellings are unique across stages and never collide with a
        # type token.
        def check_stages(raw)
          return {}.freeze if raw.nil?

          unless raw.is_a?(Hash) && !raw.empty?
            raise InvalidDefinition.new("stages", "must be a map of stage keys")
          end

          seen_tokens = {}
          raw.map do |name, body|
            unless name.is_a?(String) && NAME.match?(name)
              raise InvalidDefinition.new("stages.#{name}", "stage key must be snake_case")
            end
            check_keys("stages.#{name}", body, %w[tokens urn])
            tokens = body["tokens"]
            unless tokens.is_a?(Array) && tokens.all?(String) && !tokens.empty?
              raise InvalidDefinition.new(
                "stages.#{name}.tokens",
                "must be a non-empty array of accepted spellings, got #{tokens.inspect}",
              )
            end
            tokens.each_with_index do |token, i|
              unless TOKEN.match?(token)
                raise InvalidDefinition.new("stages.#{name}.tokens[#{i}]",
                                            "must be a spelling, got #{token.inspect}")
              end
              if seen_tokens.key?(token.upcase)
                raise InvalidDefinition.new(
                  "stages.#{name}.tokens[#{i}]",
                  "ambiguity: spelling #{token.inspect} already claimed by stage " \
                  "#{seen_tokens[token.upcase].inspect}",
                )
              end
              seen_tokens[token.upcase] = name
            end
            urn = body["urn"]
            unless urn.is_a?(String) && !urn.empty?
              raise InvalidDefinition.new("stages.#{name}.urn",
                                          "must be the official-URN stage code")
            end

            Definition::StageDecl.new(name: name, tokens: tokens.freeze, urn: urn)
          end
        end

        # The adopted-base dispatch (issue #121 feature 4, the §4 coded
        # escape hatch): `adopted.field` names the builder-only capture
        # carrying the adopted run; `hook` must be `coded` — the generated
        # builder calls the vendored hook class, which parses the adopted
        # string with the owning schemes' flavors. `attribute` names the
        # model column the adopted document lands on (the uniform `base`
        # renames the wrapper slot; the default is the capture name).
        # `identity: root_through` reads the wrapper's identity from the
        # ROOT document. `edition` declares the wrapper's glued edition
        # face. Never implicit: without the section the capture builds
        # nothing.
        def check_adopted(raw, fields)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("adopted", "must be a map")
          end
          check_keys("adopted", raw, %w[field hook attribute identity edition])
          field = raw["field"]
          declared = fields.find { |f| f.name == field }
          unless declared && declared.builder_only && declared.kind == "string"
            raise InvalidDefinition.new(
              "adopted.field",
              "must name a declared builder-only string capture — the run " \
              "the hook parses, got #{field.inspect}",
            )
          end
          hook = raw["hook"]
          unless hook == "coded"
            raise InvalidDefinition.new(
              "adopted.hook",
              "must be `coded` — the escape hatch calls the vendored hook " \
              "class beside the generated flavor, got #{hook.inspect}",
            )
          end
          attribute = raw.fetch("attribute", field)
          unless attribute.is_a?(String) && NAME.match?(attribute)
            raise InvalidDefinition.new("adopted.attribute",
                                        "must be a lower-case model column name")
          end
          identity = raw["identity"]
          if identity && identity != "root_through"
            raise InvalidDefinition.new(
              "adopted.identity",
              "must be `root_through` — the wrapper carries no identity of " \
              "its own, the official-URN identity segments and the MR hooks " \
              "read the ROOT document, got #{identity.inspect}",
            )
          end
          edition = check_adopted_edition(raw["edition"])

          Definition::Adopted.new(field: field, hook: hook, attribute: attribute,
                                  identity: identity, edition: edition)
        end

        # adopted.edition: the wrapper's glued edition face — the token
        # ("ED") printed with no separator inside (there is no
        # edition_space to supply) and the declared separator before it.
        def check_adopted_edition(raw)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("adopted.edition", "must be a map")
          end
          check_keys("adopted.edition", raw, %w[face separator kind])
          face = raw["face"]
          unless face.is_a?(String) && face.match?(/\A[A-Z]+\z/)
            raise InvalidDefinition.new("adopted.edition.face",
                                        "must be an upper-case face token, got #{face.inspect}")
          end
          separator = raw.fetch("separator", " ")
          unless separator.is_a?(String) && !separator.empty?
            raise InvalidDefinition.new("adopted.edition.separator",
                                        "must be a non-empty separator string")
          end
          kind = raw["kind"] || "string"
          unless %w[string edition].include?(kind)
            raise InvalidDefinition.new(
              "adopted.edition.kind",
              "unsupported edition column kind #{kind.inspect} — known: " \
              "string (the coded-BSI shape), edition (the shared " \
              "Components::Edition, the coded CenCenelec shape)",
            )
          end

          Definition::AdoptedEdition.new(face: face, separator: separator,
                                         kind: kind)
        end

        def check_stage(type_name, stage, seen_abbrs)
          return nil if stage.nil?

          unless stage.is_a?(Hash)
            raise InvalidDefinition.new("types.#{type_name}.stage", "must be a map")
          end
          check_keys("types.#{type_name}.stage", stage, %w[code stage_code abbr harmonized_stages])

          code = stage["code"]
          unless code.is_a?(String) && NAME.match?(code)
            raise InvalidDefinition.new("types.#{type_name}.stage.code",
                                        "must be a lower-case token")
          end

          stage_code = stage["stage_code"]
          unless stage_code.is_a?(String) && !stage_code.empty?
            raise InvalidDefinition.new("types.#{type_name}.stage.stage_code",
                                        "must be a harmonized stage code string")
          end

          abbrs = stage["abbr"] || []
          unless abbrs.is_a?(Array) && abbrs.all?(String) && !abbrs.empty?
            raise InvalidDefinition.new("types.#{type_name}.stage.abbr",
                                        "must be a non-empty array of spellings")
          end
          abbrs.each_with_index do |abbr, i|
            check_reserved("types.#{type_name}.stage.abbr[#{i}]", abbr)
            seen = seen_abbrs[abbr.upcase]
            if seen
              raise InvalidDefinition.new(
                "types.#{type_name}.stage.abbr[#{i}]",
                "ambiguity: abbreviation #{abbr.inspect} already claimed by type " \
                "#{seen.inspect} — two types with identical token sets are a " \
                "compile-time error",
              )
            end
            seen_abbrs[abbr.upcase] = type_name
          end

          harmonized = stage["harmonized_stages"] || []
          unless harmonized.is_a?(Array) && harmonized.all?(String)
            raise InvalidDefinition.new(
              "types.#{type_name}.stage.harmonized_stages",
              "must be an array of harmonized stage codes, got #{harmonized.inspect}",
            )
          end

          Definition::Stage.new(
            code: code, stage_code: stage_code, abbr: abbrs.freeze,
            harmonized_stages: harmonized.freeze,
          )
        end

        def check_fields(raw, scheme, grammar)
          fields = raw["fields"]
          unless fields.is_a?(Hash) && !fields.empty?
            raise InvalidDefinition.new("fields", "at least one field is required")
          end

          list = fields.map do |name, body|
            unless name.is_a?(String) && NAME.match?(name)
              raise InvalidDefinition.new("fields.#{name}", "field name must be snake_case")
            end
            if grammar.key?(name)
              raise InvalidDefinition.new(
                "fields.#{name}",
                "duplicate field name: a `grammar:` rule named #{name.inspect} " \
                "already exists — field captures compile to #{scheme}_#{name}, " \
                "but the bare name stays reserved for the fragment",
              )
            end
            check_keys("fields.#{name}", body,
                       %w[pattern kind sub_numbering item render fold builder_only map urn
                          default equality_ignored pad])

            pattern = body["pattern"]
            unless pattern.is_a?(String) && !pattern.empty?
              raise InvalidDefinition.new("fields.#{name}.pattern", "must be a term string")
            end
            unless single_line?(pattern)
              raise InvalidDefinition.new(
                "fields.#{name}.pattern",
                "pattern spans multiple lines — edition-2 line discipline is the " \
                "compiler's job",
              )
            end
            unless balanced?(pattern)
              raise InvalidDefinition.new("fields.#{name}.pattern",
                                          "unbalanced quotes or brackets")
            end
            pattern = apply_sub_numbering(name, pattern, body["sub_numbering"])

            kind = body["kind"] || "string"
            unless %w[string list integer].include?(kind)
              raise InvalidDefinition.new(
                "fields.#{name}.kind",
                "unsupported field kind #{kind.inspect} — pfs:1 carries `string` " \
                "and `list` (a list binds its `item` capture per repetition), " \
                "and `integer` (a numeric kind: the column stores an Integer " \
                "and the binding casts (integer))",
              )
            end
            check_numeric_kind(name, kind, body)
            pad = check_field_pad(name, kind, body)
            default, equality_ignored = check_field_column_options(name, kind, body)

            Definition::Field.new(
              name: name,
              pattern: pattern,
              kind: kind,
              item: body["item"],
              render: check_field_render(name, kind, body["render"]),
              fold: check_fold(name, body["fold"]),
              builder_only: body["builder_only"] || false,
              map: check_value_map(name, body["map"], "captured token"),
              urn: check_value_map(name, body["urn"], "stored value"),
              default: default,
              equality_ignored: equality_ignored,
              pad: pad,
            )
          end

          check_field_references(list)
          list
        end

        # The numeric kind (issue #151): `kind: integer` widens the field
        # type system — the column stores an Integer, the compiled
        # binding casts (integer), the serialized hash carries the
        # number. Two fail-closed boundaries:
        #
        # 1. The fleet-shared columns (Definition::SHARED_COLUMNS) stay
        #    their shared kinds — a compiled flavor retyping `number` or
        #    `publisher` would fork the determinism contract (the pubid
        #    retype rulings). A numeric column is declared under its own
        #    name.
        # 2. The calendar binding folds its fields into the shared
        #    Components::Date, whose fields are string-kind — a numeric
        #    date field would flow an Integer into the component.
        #
        # Everything downstream is generic: the binding row reads the
        # kind, the model attribute reads the kind, the render face and
        # the URN segments stringify the value.
        def check_numeric_kind(name, kind, body)
          return unless kind == "integer"

          if Definition::SHARED_COLUMNS.include?(name)
            raise InvalidDefinition.new(
              "fields.#{name}.kind",
              "#{name.inspect} is a shared ::Pubid::Identifier column (the " \
              "fleet's retype rulings keep it at its shared kind — no flavor " \
              "may redeclare it); declare the numeric column under its own name",
            )
          end
          if body["sub_numbering"]
            raise InvalidDefinition.new(
              "fields.#{name}.sub_numbering",
              "a numeric kind carries no sub-numbering — the separator fold is " \
              "string-kind machinery",
            )
          end
        end

        # The zero-pad option (a numeric column printed with a fixed width,
        # e.g. the BSI Flex month "2024-09" whose stored column is the plain
        # Integer 9): the render face and the official-URN segment pad the
        # value to `pad` digits; the serialized hash keeps the Integer. The
        # capture binds as a string (the engine's (integer) cast refuses a
        # zero-padded capture) and the builder casts it with base 10.
        def check_field_pad(name, kind, body)
          return nil unless body.key?("pad")

          unless kind == "integer"
            raise InvalidDefinition.new(
              "fields.#{name}.pad",
              "pad applies to an integer field only (a numeric column printed " \
              "with a fixed width), got kind #{kind.inspect}",
            )
          end
          pad = body["pad"]
          unless pad.is_a?(Integer) && pad >= 1 && pad <= 6
            raise InvalidDefinition.new(
              "fields.#{name}.pad",
              "must be an integer width 1..6, got #{pad.inspect}",
            )
          end
          pad
        end

        # The column options: `default` (a plain string field's default
        # value — the model attribute default the shared canonicalization
        # drops from to_hash while the value equals it) and
        # `equality_ignored` (a spelling facet the identity comparison
        # skips). Both apply to plain string fields only: a list's value
        # is its items and a numeric column carries no spelling facet.
        def check_field_column_options(name, kind, body)
          default = body["default"]
          unless default.nil?
            unless kind == "string" && default.is_a?(String)
              raise InvalidDefinition.new(
                "fields.#{name}.default",
                "must be a string default value on a string field, got #{default.inspect}",
              )
            end
          end
          ignored = body["equality_ignored"] || false
          unless [true, false].include?(ignored)
            raise InvalidDefinition.new("fields.#{name}.equality_ignored",
                                        "must be a boolean")
          end
          [default, ignored]
        end

        # The list render declaration: REQUIRED on a list field (the render
        # face composes the array through it), refused on a plain field.
        # A plain string field may instead carry a VALUE map as its render
        # face (the draft-stage spellings — the stored code "pren" prints
        # as "prEN"), and a list keeps the composition.
        def check_field_render(name, kind, render)
          return nil if render.nil?

          if kind == "list"
            check_list_render(name, render)
          else
            unless render.is_a?(Hash)
              raise InvalidDefinition.new(
                "fields.#{name}.render",
                "on a string field this is the value→face map (a list carries " \
                "the composition map), got #{render.inspect}",
              )
            end
            check_value_map(name, render, "stored value")
          end
        end

        # The value map (issue #121 features 2 and 5): a Hash of
        # String → String — captured token → stored column (`map:`) or
        # stored column → printed/URN face (`render:` / `urn:`). Fail-closed:
        # an off-table value is a KeyError at the consumer, never a silent
        # pass-through.
        def check_value_map(name, map, what)
          return nil if map.nil?

          unless map.is_a?(Hash) && !map.empty? &&
              map.keys.all?(String) && map.values.all?(String)
            raise InvalidDefinition.new(
              "fields.#{name}",
              "must be a map of #{what} → value, got #{map.inspect}",
            )
          end
          map.freeze
        end

        # The list render declaration: REQUIRED on a list field (the render
        # face composes the array through it), refused on a plain field.
        def check_list_render(name, render)
          unless render.is_a?(Hash)
            raise InvalidDefinition.new("fields.#{name}.render", "must be a map")
          end
          check_keys("fields.#{name}.render", render, %w[glue style])
          glue = render["glue"]
          unless glue.is_a?(String) && !glue.empty?
            raise InvalidDefinition.new("fields.#{name}.render.glue",
                                        "must be a separator string")
          end
          style = render["style"] || "prefix"
          unless LIST_RENDER_STYLES.include?(style)
            raise InvalidDefinition.new(
              "fields.#{name}.render.style",
              "unsupported style #{style.inspect} — known: " \
              "#{LIST_RENDER_STYLES.join(', ')} (`prefix` glues each item " \
              "before itself, `infix` joins the items)",
            )
          end
          Definition::ListRender.new(glue: glue, style: style)
        end

        # The ed.N-style fold: the capture folds into another field's
        # column plus a boolean flag (the coded flavors'
        # `ed.N → version + is_edition` shape). Fail-closed on unknown
        # targets, self-folds and flag names.
        def check_fold(name, fold)
          return nil if fold.nil?

          unless fold.is_a?(Hash)
            raise InvalidDefinition.new("fields.#{name}.fold", "must be a map")
          end
          check_keys("fields.#{name}.fold", fold, %w[into flag])
          into = fold["into"]
          unless into.is_a?(String) && NAME.match?(into)
            raise InvalidDefinition.new("fields.#{name}.fold.into",
                                        "must be a field name")
          end
          if into == name
            raise InvalidDefinition.new("fields.#{name}.fold.into",
                                        "a fold cannot target its own capture")
          end
          flag = fold["flag"]
          unless flag.is_a?(String) && NAME.match?(flag)
            raise InvalidDefinition.new("fields.#{name}.fold.flag",
                                        "must be a boolean flag name")
          end
          Definition::Fold.new(into: into, flag: flag)
        end

        # Cross-field reference checks: a list's `item` names a declared
        # field (and only one list claims it); a fold's target is a
        # declared plain field and its flag name is free; a builder-only
        # field is never referenced by a render surface (the render face
        # guards below refuse it in the template check).
        def check_field_references(fields)
          by_name = fields.each_with_object({}) { |field, map| map[field.name] = field }
          claimed_items = {}
          fields.each do |field|
            next unless field.kind == "list"

            item_name = field.item
            unless item_name.is_a?(String) && by_name.key?(item_name)
              raise InvalidDefinition.new(
                "fields.#{field.name}.item",
                "must name a declared field — the item capture the list " \
                "binds per repetition, got #{item_name.inspect}",
              )
            end
            item = by_name[item_name]
            unless item.kind == "string" && item.render.nil? && item.fold.nil?
              raise InvalidDefinition.new(
                "fields.#{field.name}.item",
                "must name a plain string field without fold or render",
              )
            end
            if claimed_items.key?(item_name)
              raise InvalidDefinition.new(
                "fields.#{field.name}.item",
                "ambiguity: item capture #{item_name.inspect} is already " \
                "claimed by the list field #{claimed_items[item_name].inspect}",
              )
            end
            claimed_items[item_name] = field.name
          end
          fields.each do |field|
            next if field.fold.nil?

            target = by_name[field.fold.into]
            unless target && target.kind == "string" && target.fold.nil?
              raise InvalidDefinition.new(
                "fields.#{field.name}.fold.into",
                "must name a declared plain string field, got " \
                "#{field.fold.into.inspect}",
              )
            end
            flag = field.fold.flag
            collides = by_name.key?(flag) || fields.any? do |other|
              other != field && other.fold&.flag == flag
            end
            if collides
              raise InvalidDefinition.new(
                "fields.#{field.name}.fold.flag",
                "the boolean flag #{flag.inspect} must not collide with a " \
                "declared field or another fold flag",
              )
            end
          end
        end

        # The sub-numbering extension (tier-B extension 6, #706 §6): a
        # decimal/dashed sub-number suffix on a field, declared at the
        # pattern level so the wizard offers it as a form field. CalConnect's
        # `CC/Adv 0707.1:2007` is the motivating surface. The declaration
        # folds into the field's pattern — the capture stays WHOLE (the
        # sub-number is part of the field's value, exactly as the coded
        # flavors model it), so the model stores what the scheme prints.
        def apply_sub_numbering(field_name, pattern, sub_numbering)
          return pattern if sub_numbering.nil?

          unless sub_numbering.is_a?(Hash)
            raise InvalidDefinition.new("fields.#{field_name}.sub_numbering",
                                        "must be a map")
          end
          check_keys("fields.#{field_name}.sub_numbering", sub_numbering, %w[separators])
          separators = sub_numbering["separators"]
          unless separators.is_a?(Array) && !separators.empty? &&
              separators.all? { |s| s.is_a?(String) && !s.empty? && !s.include?('"') }
            raise InvalidDefinition.new(
              "fields.#{field_name}.sub_numbering.separators",
              "must be a non-empty array of separator literals",
            )
          end

          "#{pattern} [(#{separators.map { |s| "\"#{s}\"" }.join(' / ')}) 1*digit]"
        end

        def check_templates(raw, fields, grammar, adopted = nil,
                            fragment_field = nil)
          templates = raw["templates"]
          unless templates.is_a?(Hash)
            raise InvalidDefinition.new("templates", "section is required")
          end
          check_keys("templates", templates, %w[canonical alternates])

          canonical_text = templates["canonical"]
          unless canonical_text.is_a?(String) && !canonical_text.empty?
            raise InvalidDefinition.new("templates.canonical",
                                        "must be the canonical template string")
          end

          canonical = Template.parse(canonical_text, rule: "templates.canonical")
          if canonical.sequences.size > 1
            raise InvalidDefinition.new(
              "templates.canonical",
              "top-level alternation cannot be a render face — put the variants " \
              "under `alternates:`",
            )
          end
          check_refs(canonical, fields, grammar, "templates.canonical", adopted,
                     fragment_field)
          check_canonical_optionals(canonical)

          alternates = (templates["alternates"] || []).map.with_index do |text, i|
            unless text.is_a?(String) && !text.empty?
              raise InvalidDefinition.new("templates.alternates[#{i}]",
                                          "must be a template string")
            end
            rule = "templates.alternates[#{i}]"
            parsed = Template.parse(text, rule: rule)
            check_refs(parsed, fields, grammar, rule, adopted, fragment_field)

            if Template.same_structure?(parsed, canonical)
              raise InvalidDefinition.new(
                rule,
                "ambiguity: alternate is structurally identical to the canonical " \
                "template — an accept form that matches exactly what the " \
                "canonical form matches is an overlapping alternate",
              )
            end
            parsed
          end

          alternates.each_with_index do |parsed, i|
            later = alternates[(i + 1)..].index do |other|
              Template.same_structure?(other, parsed)
            end
            next unless later

            raise InvalidDefinition.new(
              "templates.alternates[#{i + 1 + later}]",
              "ambiguity: structurally identical to templates.alternates[#{i}] " \
              "— overlapping alternates are a compile-time error",
            )
          end

          { canonical: canonical, alternates: alternates }
        end

        def check_refs(template, fields, grammar, rule, adopted = nil,
                       fragment_field = nil)
          # The captures a face may never reference: a list's item capture
          # (the list renders whole through its `render:` composition) and
          # the supplement run's generated internals. Renderable
          # exceptions: a fold's SOURCE capture (its render presence is
          # the fold flag), the run list itself, the adopted dispatch's
          # run (the face renders the adopted identifier) and the
          # fragment's ordinal capture.
          item_names = fields.select { |f| f.kind == "list" && f.item }.map(&:item)
          run_name = fields.find { |f| f.builder_only && f.kind == "list" }&.name
          renderable_builder_only = [adopted&.field, fragment_field].compact
          unrenderable = fields.select do |f|
            next true if item_names.include?(f.name)
            next false if f.fold
            next false if f.name == run_name
            next false if renderable_builder_only.include?(f.name)

            f.builder_only
          end.map(&:name)
          walk(template) do |item|
            case item
            when Template::Field
              field = fields.find { |f| f.name == item.name }
              unless field
                raise InvalidDefinition.new(rule,
                                            "unknown field {#{item.name}}")
              end
              next unless unrenderable.include?(item.name)

              if item_names.include?(item.name)
                list_name = fields.find { |f| f.item == item.name }&.name
                raise InvalidDefinition.new(
                  rule,
                  "{#{item.name}} is a list's item capture — the list " \
                  "{#{list_name}} renders whole through its `render:` " \
                  "composition; items are not a render surface",
                )
              end
              raise InvalidDefinition.new(
                rule,
                "{#{item.name}} is a compiler-generated supplement-run " \
                "capture — only the run itself is a render surface",
              )
            when Template::Ref
              unless grammar.key?(item.name)
                raise InvalidDefinition.new(
                  rule,
                  "unknown grammar rule #{item.name} — declare it under " \
                  "`grammar:` (or bind the module that declares it)",
                )
              end
            end
          end
        end

        # A canonical optional renders as a PRESENCE GUARD (it renders its
        # inner face iff every field inside captured), so an optional with
        # no field inside has no presence signal — its rendering could not
        # be decided. Parse-only alternates are free of the rule.
        def check_canonical_optionals(canonical)
          walk(canonical) do |item|
            next unless Template::Opt === item

            unless Template.fields_in(item).any?
              raise InvalidDefinition.new(
                "templates.canonical",
                "an optional segment with no field inside cannot render — " \
                "the render face decides presence from the captured fields",
              )
            end
          end
        end

        # The model columns a URN atom path or core path may root at: the
        # declared fields, the consolidated bundle's member list, the
        # adopted wrapper's columns (the adopted document and, declared,
        # its edition face) and — where a designation type exists — the
        # typed trio the designation sets (type/stage/typed_stage).
        def model_columns(fields, adopted, has_designation)
          columns = fields.map(&:name) + ["identifiers"]
          if adopted
            columns << adopted.attribute
            columns << "edition" if adopted.edition
          end
          columns.concat(%w[type stage typed_stage]) if has_designation
          columns
        end

        def check_urn(raw, fields, supplements, adopted)
          urn = raw["urn"]
          unless urn.is_a?(Hash)
            raise InvalidDefinition.new("urn", "section is required")
          end
          check_keys("urn", urn, %w[namespace schema official])
          check_keys("urn.schema", urn["schema"], %w[atoms types facets])

          namespace = urn["namespace"]
          unless namespace.is_a?(String) && NAME.match?(namespace)
            raise InvalidDefinition.new("urn.namespace",
                                        "must be a lower-case namespace, got #{namespace.inspect}")
          end

          official = check_urn_official(urn["official"] || [], fields, adopted)

          columns = model_columns(fields, adopted,
                                  (raw["types"] || {}).any? { |_, b| b.is_a?(Hash) && b["designation"] })
          schema = urn["schema"] || {}
          atoms = (schema["atoms"] || []).map.with_index do |atom, i|
            rule = "urn.schema.atoms[#{i}]"
            check_keys(rule, atom, %w[path prefix kind])
            path = atom["path"]
            # `identifiers` is the consolidated bundle's member list — a
            # compiler-generated column the declared wrappers synthesize.
            # A dotted path roots at the column it reads ("publisher.body").
            root = path.to_s.split(".").first
            unless columns.include?(root)
              raise InvalidDefinition.new(rule, "unknown field path #{path.inspect}")
            end
            prefix = atom["prefix"]
            unless prefix.is_a?(String) && NAME.match?(prefix)
              raise InvalidDefinition.new(rule, "prefix must be a lower-case token")
            end
            Definition::UrnAtom.new(
              path: path, prefix: prefix, kind: atom["kind"] || "string",
            )
          end

          types = (schema["types"] || []).map.with_index do |type, i|
            rule = "urn.schema.types[#{i}]"
            check_keys(rule, type, %w[type token core])
            type_str = type["type"]
            unless type_str.is_a?(String) && TAG.match?(type_str)
              raise InvalidDefinition.new(rule,
                                          "must match pubid:<flavor>:<type>")
            end
            token = type["token"]
            unless token.is_a?(String) && NAME.match?(token)
              raise InvalidDefinition.new(rule, "token must be a lower-case token")
            end
            core = check_urn_core(rule, type["core"] || [], columns)
            Definition::UrnType.new(type: type_str, token: token, core: core)
          end

          tags = types.map(&:type)
          if tags.uniq.size != tags.size
            raise InvalidDefinition.new("urn.schema.types",
                                        "ambiguity: duplicate URN type declarations")
          end

          facets = (schema["facets"] || []).map.with_index do |facet, i|
            rule = "urn.schema.facets[#{i}]"
            check_keys(rule, facet, %w[path name kind])
            path = facet["path"]
            root = path.to_s.split(".").first
            unless columns.include?(root)
              raise InvalidDefinition.new(rule, "unknown field path #{path.inspect}")
            end
            facet_name = facet["name"]
            unless facet_name.is_a?(String) && NAME.match?(facet_name)
              raise InvalidDefinition.new(rule, "name must be a lower-case token")
            end
            kind = facet["kind"] || "string"
            unless %w[string list bool bools].include?(kind)
              raise InvalidDefinition.new(
                rule,
                "unsupported facet kind #{kind.inspect} — known: string, list, bool, bools",
              )
            end
            Definition::UrnFacet.new(path: path, name: facet_name, kind: kind)
          end

          Definition::Urn.new(namespace: namespace, atoms: atoms, types: types,
                              official: official, facets: facets)
        end

        # The core declaration of a urn.schema.types[] row: bare column
        # paths (string-kind) or `[path, kind]` pairs — pfs:1 phase 3 adds
        # the `int` kind (the coded schemas' `core: [["number", :int]]`
        # supplement rows). The normalized rows carry the pairs; the
        # generator emits them verbatim.
        def check_urn_core(rule, core, columns)
          unless core.is_a?(Array)
            raise InvalidDefinition.new(rule, "core must be an array of column paths")
          end
          core.map do |entry|
            path, kind =
              case entry
              when String then [entry, "string"]
              when Array
                unless entry.size == 2
                  raise InvalidDefinition.new(rule,
                                              "a typed core entry must be [path, kind]")
                end
                entry
              else
                raise InvalidDefinition.new(
                  rule,
                  "core entries are column paths or [path, kind] pairs, " \
                  "got #{entry.inspect}",
                )
              end
            unless columns.include?(path.to_s.split(".").first)
              raise InvalidDefinition.new(rule, "unknown core path #{path.inspect}")
            end
            unless CORE_KINDS.include?(kind)
              raise InvalidDefinition.new(
                rule,
                "unsupported core kind #{kind.inspect} — known: " \
                "#{CORE_KINDS.join(', ')}",
              )
            end
            [path, kind]
          end
        end

        # The calendar binding (`date:`): the declared fields fold into the
        # shared ::Pubid::Components::Date — the coded flavors' own shape —
        # and the serialized hash stays flat (the shared flat-scalar
        # machinery). A definition without `date:` keeps its fields as
        # plain string attributes (doi's shape).
        def check_date(date, fields)
          return nil if date.nil?

          unless date.is_a?(Hash)
            raise InvalidDefinition.new("date", "must be a map")
          end
          check_keys("date", date, %w[component fields])

          component = date["component"] || "pubid"
          unless component == "pubid"
            raise InvalidDefinition.new(
              "date.component",
              "unsupported component #{component.inspect} — pfs:1 folds the " \
              "calendar fields into the shared ::Pubid::Components::Date",
            )
          end

          date_fields = date["fields"]
          known = fields.map(&:name)
          unless date_fields.is_a?(Array) && date_fields.all? { |f| known.include?(f) }
            raise InvalidDefinition.new(
              "date.fields",
              "must be an array of declared field names, got " \
              "#{date_fields.inspect}",
            )
          end

          # A calendar field folds into the shared Components::Date, whose
          # fields are string-kind — a numeric kind would flow an Integer
          # into the component (the numeric-kind boundary).
          numeric = fields.select { |f| f.kind == "integer" && date_fields.include?(f.name) }
          unless numeric.empty?
            raise InvalidDefinition.new(
              "date.fields",
              "a calendar field is string-kind (the shared Components::Date " \
              "fold), not numeric — #{numeric.map(&:name).inspect} declared " \
              "`kind: integer`",
            )
          end

          Definition::Date.new(fields: date_fields)
        end

        # The SUPPLEMENT WRAPPER machinery (pubid#706 phase 3, gap c): the
        # printed supplement run (`/A1/C1`) parses as a builder-only
        # capture, and the builder folds it into SYNTHESIZED wrapper
        # classes (Amendment/Corrigendum over the base standard — the
        # coded flavors' own shape), one per declared wrapper kind. The
        # compiler GENERATES the run grammar from the declaration, so the
        # run's shape and the fold can never drift apart, and it
        # registers the generated capture names as fields so the
        # templates reference them like any other segment.
        #
        #   supplements:
        #     run: supplements       # the builder-only capture
        #     item: supplement       # the run's item capture
        #     kind: supplement_kind  # the item's kind face capture
        #     number: supplement_number  # the item's ordinal capture
        #     wrappers:
        #       amendment:   { face: "A", tag: "pubid:etsi:amendment" }
        #       corrigendum: { face: "C", tag: "pubid:etsi:corrigendum" }
        def check_supplements(raw, fields)
          return [nil, fields] if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("supplements", "must be a map")
          end
          check_keys("supplements", raw,
                     %w[run item kind number wrappers number_kind
                        date consolidated fragment])
          names = %w[run item kind number].map do |key|
            value = raw[key]
            unless value.is_a?(String) && NAME.match?(value)
              raise InvalidDefinition.new("supplements.#{key}",
                                          "must be a lower-case capture name")
            end
            value
          end
          run_name, item_name, kind_name, number_name = names
          if names.uniq.size != names.size
            raise InvalidDefinition.new(
              "supplements",
              "the generated capture names (run, item, kind, number) must " \
              "be distinct — two of #{names.map(&:inspect).join(', ')} collide",
            )
          end
          number_kind = raw["number_kind"] || "integer"
          unless %w[integer string].include?(number_kind)
            raise InvalidDefinition.new(
              "supplements.number_kind",
              "unsupported ordinal kind #{number_kind.inspect} — known: " \
              "integer (etsi), string (cen)",
            )
          end
          date_columns = raw["date"] || []
          unless date_columns.is_a?(Array) && date_columns.all?(String)
            raise InvalidDefinition.new("supplements.date",
                                        "must be an array of column names")
          end
          date_columns.each do |column|
            unless %w[year month].include?(column)
              raise InvalidDefinition.new(
                "supplements.date",
                "unsupported wrapper date column #{column.inspect} — known: " \
                "year, month (the wrapper's own calendar columns)",
              )
            end
          end
          # The extended shape's generated capture names too: the run's
          # separator captures and the declared date columns.
          generated_names = names +
            date_columns.map { |c| "#{run_name}_#{c}" } +
            ["#{run_name}_slash", "#{run_name}_plus", "#{run_name}_suffix"]
          collides = fields.select do |field|
            generated_names.include?(field.name) || generated_names.include?(field.fold&.flag)
          end
          unless collides.empty?
            raise InvalidDefinition.new(
              "supplements",
              "the generated capture name(s) #{collides.map(&:name).map(&:inspect).join(', ')} " \
              "collide with declared fields — the run grammar's names must be free",
            )
          end

          wrappers = raw["wrappers"]
          unless wrappers.is_a?(Hash) && !wrappers.empty?
            raise InvalidDefinition.new("supplements.wrappers",
                                        "at least one wrapper kind is required")
          end

          faces = {}
          tags = {}
          rows = wrappers.map do |name, body|
            unless name.is_a?(String) && NAME.match?(name)
              raise InvalidDefinition.new("supplements.wrappers.#{name}",
                                          "wrapper name must be snake_case")
            end
            check_keys("supplements.wrappers.#{name}", body,
                       %w[face tag title fields number_optional mr urn suffix])
            wrapper_number_optional = body["number_optional"] || false
            unless [true, false].include?(wrapper_number_optional)
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.number_optional",
                "must be a boolean",
              )
            end
            face = body["face"]
            # The flat shape dispatches single-letter faces; the extended
            # shape (issue #121 feature 3) takes the cen word faces ("AC").
            face_shape = extended_shape?(number_kind,
                                         date_columns, raw["consolidated"],
                                         raw["fragment"]) ? /\A[A-Z]+\z/ : /\A[A-Z]\z/
            unless face.is_a?(String) && face.match?(face_shape)
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.face",
                "must be a single upper-case kind face letter, got #{face.inspect}",
              )
            end
            if faces.key?(face)
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.face",
                "ambiguity: face #{face.inspect} is already claimed by wrapper " \
                "#{faces[face].inspect} — the run grammar cannot dispatch two " \
                "kinds on one face",
              )
            end
            faces[face] = name
            tag = body["tag"]
            unless tag.is_a?(String) && TAG.match?(tag)
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.tag",
                "must match pubid:<flavor>:<type>, got #{tag.inspect}",
              )
            end
            if tags.key?(tag)
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.tag",
                "ambiguity: wire tag #{tag.inspect} already claimed",
              )
            end
            tags[tag] = name
            wrapper_fields = body["fields"] || []
            unless wrapper_fields.is_a?(Array) && wrapper_fields.all?(String) &&
                wrapper_fields.all? { |f| %w[year month].include?(f) }
              raise InvalidDefinition.new(
                "supplements.wrappers.#{name}.fields",
                "must be an array of the wrapper's own calendar columns " \
                "(year, month), got #{wrapper_fields.inspect}",
              )
            end
            Definition::Wrapper.new(
              name: name, face: face, tag: tag,
              title: body["title"] || name.capitalize,
              fields: wrapper_fields.freeze,
              number_optional: wrapper_number_optional,
              mr: check_wrapper_segments("supplements.wrappers.#{name}.mr",
                                         body["mr"], wrapper_fields),
              urn: check_wrapper_segments("supplements.wrappers.#{name}.urn",
                                          body["urn"], wrapper_fields),
              suffix: check_wrapper_suffix("supplements.wrappers.#{name}.suffix",
                                           body["suffix"], face, number_kind,
                                           date_columns, raw["consolidated"],
                                           raw["fragment"]),
            )
          end

          consolidated = check_consolidated(raw["consolidated"], tags)
          fragment = check_fragment(raw["fragment"], tags)

          wrapper = Definition::Supplements.new(
            run: run_name, item: item_name, kind: kind_name, number: number_name,
            wrappers: rows.freeze,
            number_kind: number_kind,
            date: date_columns.freeze,
            consolidated: consolidated,
            fragment: fragment,
          )

          # The generated capture names join the field list: the run as the
          # builder-only list the fold consumes, the item/kind/number (and
          # the declared date columns) as the generated grammar's internal
          # captures (never model columns, never render faces — the
          # templates may reference the run). The flat shape renders its
          # notations behind the "/" glue; the extended shape's items carry
          # their own separator (the cen "/A1:2005" / "+AC:2016-11").
          run_glue = extended_shape?(number_kind, date_columns,
                                     raw["consolidated"], raw["fragment"]) ? "" : "/"
          generated = [
            Definition::Field.new(
              name: run_name,
              pattern: generated_run_pattern(wrapper),
              kind: "list",
              item: item_name,
              render: Definition::ListRender.new(glue: run_glue, style: "prefix"),
              builder_only: true,
            ),
            Definition::Field.new(name: item_name, pattern: "", kind: "string",
                                  builder_only: true),
            Definition::Field.new(name: kind_name, pattern: generated_kind_pattern(wrapper),
                                  kind: "string", builder_only: true),
            Definition::Field.new(name: number_name, pattern: "1*digit",
                                  kind: "string", builder_only: true),
            *date_columns.map do |column|
              Definition::Field.new(name: generated_date_name(wrapper, column),
                                    pattern: date_column_pattern(column),
                                    kind: "string", builder_only: true)
            end,
          ]
          [wrapper, fields + generated]
        end

        # The wrapper's date capture name: the run-internal
        # `supplement_year` / `supplement_month`.
        def generated_date_name(wrapper, column)
          "#{wrapper.run}_#{column}"
        end

        # The lexical tail of a wrapper date column inside the run.
        def date_column_pattern(column)
          case column
          when "year" then "4digit"
          when "month" then "2digit"
          end
        end

        # The wrapper's suffix segments (MR or URN): lowercase kind words
        # ("amd") alternate with the column refs the wrapper carries —
        # `number`, the declared date columns, and `date` (the year-month
        # composition). Anything else is a literal segment word.
        def check_wrapper_segments(rule, segments, wrapper_fields)
          return nil if segments.nil?

          unless segments.is_a?(Array) && !segments.empty? && segments.all?(String)
            raise InvalidDefinition.new(rule,
                                        "must be a non-empty array of segment tokens")
          end
          columns = (%w[number date] + wrapper_fields).flatten
          segments.each_with_index do |segment, i|
            next if columns.include?(segment)
            next if segment.match?(/\A[a-z][a-z0-9_]*\z/)

            raise InvalidDefinition.new("#{rule}[#{i}]",
                                        "must be a column ref or a lower-case " \
                                        "word, got #{segment.inspect}")
          end
          segments.freeze
        end

        # supplements.wrappers.<name>.suffix: {word:, flag:} — the keyword
        # suffix face on a wrapper item (" AMD2" / " AMD AA"). The word
        # must open with the wrapper's own face (the grammar captures the
        # face as the kind and the rest as the suffix marker); the flag is
        # the boolean column the wrapper carries for a suffix item.
        def check_wrapper_suffix(rule, raw, face, number_kind, date_columns,
                                 consolidated, fragment)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new(rule, "must be a map")
          end
          check_keys(rule, raw, %w[word flag])
          word = raw["word"]
          unless word.is_a?(String) && word.match?(/\A[A-Z]+\z/) && word.length > face.length &&
              word.start_with?(face)
            raise InvalidDefinition.new(
              "#{rule}.word",
              "must be an upper-case word opening with the wrapper face " \
              "#{face.inspect}, got #{word.inspect}",
            )
          end
          flag = raw["flag"]
          unless flag.is_a?(String) && NAME.match?(flag)
            raise InvalidDefinition.new("#{rule}.flag",
                                        "must be a lower-case column name, got #{flag.inspect}")
          end
          unless extended_shape?(number_kind, date_columns, consolidated, fragment)
            raise InvalidDefinition.new(
              rule,
              "the suffix face needs the extended wrapper shape (string " \
              "number_kind or consolidated/fragment).",
            )
          end
          Definition::Suffix.new(word: word, flag: flag)
        end

        # The consolidated (plus-run) bundle class: its wire tag, unique
        # against the wrappers'. `marker` is the URN word marking each
        # member — `none` is the coded-BSI shape (the members' segments
        # append directly, the member suffixes drop from the MR slug, the
        # members carry the bundle's base document); the default is
        # "plus" (the cen shape).
        def check_consolidated(raw, tags)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("supplements.consolidated", "must be a map")
          end
          check_keys("supplements.consolidated", raw, %w[tag title marker])
          tag = raw["tag"]
          unless tag.is_a?(String) && TAG.match?(tag)
            raise InvalidDefinition.new("supplements.consolidated.tag",
                                        "must match pubid:<flavor>:<type>, got #{tag.inspect}")
          end
          if tags.key?(tag)
            raise InvalidDefinition.new("supplements.consolidated.tag",
                                        "ambiguity: wire tag #{tag.inspect} already claimed")
          end
          marker = raw.fetch("marker", "plus")
          unless marker == "none" || (marker.is_a?(String) && NAME.match?(marker))
            raise InvalidDefinition.new("supplements.consolidated.marker",
                                        "must be `none` or a lower-case marker word, " \
                                        "got #{marker.inspect}")
          end

          Definition::Consolidated.new(
            tag: tag, title: raw["title"] || "Consolidated identifier",
            marker: marker == "none" ? nil : marker,
          )
        end

        # The fragment wrapper: the printed FRAG face, its wire tag.
        def check_fragment(raw, tags)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("supplements.fragment", "must be a map")
          end
          check_keys("supplements.fragment", raw, %w[face tag title field mr urn])
          face = raw["face"]
          unless face.is_a?(String) && face.match?(/\A[A-Z]{2,}\z/)
            raise InvalidDefinition.new("supplements.fragment.face",
                                        "must be an upper-case kind face word, got #{face.inspect}")
          end
          tag = raw["tag"]
          unless tag.is_a?(String) && TAG.match?(tag)
            raise InvalidDefinition.new("supplements.fragment.tag",
                                        "must match pubid:<flavor>:<type>, got #{tag.inspect}")
          end
          if tags.key?(tag)
            raise InvalidDefinition.new("supplements.fragment.tag",
                                        "ambiguity: wire tag #{tag.inspect} already claimed")
          end

          field = raw["field"]
          unless field.is_a?(String) && field.match?(NAME)
            raise InvalidDefinition.new("supplements.fragment.field",
                                        "must name the builder-only capture " \
                                        "carrying the fragment ordinal")
          end
          wrapper_fields = raw["fields"] || []
          Definition::Fragment.new(name: "fragment", face: face, tag: tag,
                                   title: raw["title"] || "Fragment",
                                   field: field,
                                   mr: check_wrapper_segments("supplements.fragment.mr",
                                                              raw["mr"], []),
                                   urn: check_wrapper_segments("supplements.fragment.urn",
                                                               raw["urn"], []))
        end

        # The extended run shape (issue #121 feature 3): any of the cen
        # wrapper declarations present.
        def extended_shape?(number_kind, date_columns, consolidated, fragment)
          number_kind == "string" ||
            !date_columns.empty? || consolidated || fragment
        end

        # The run pattern the compiler generates from the wrapper faces:
        # `1*( "/" ("A" / "C") 1*digit )`-shaped, in declared face order.
        def generated_run_pattern(wrapper)
          inner = "(\"/\" #{wrapper.wrappers.map { |w| "\"#{w.face}\"" }.join(' / ')}) " \
                  "1*digit"
          "1*(#{inner})"
        end

        # The kind face alternation the item rule captures.
        def generated_kind_pattern(wrapper)
          wrapper.wrappers.map { |w| "\"#{w.face}\"" }.join(" / ")
        end

        # The MR-slug hooks (`mr:`): a map of MR segment name → hook
        # declaration over the declared fields. The shared MrString
        # renderer reads the hooks off the model in its fixed segment
        # order; the declared hooks REPLACE the base hooks for their
        # segments (an undeclared segment keeps the shared model's
        # answer). The charset sanitize is the generated method's job
        # (lowercase, [a-z0-9-], runs collapsed) — the declaration only
        # says WHICH fields feed the segment.
        def check_mr(raw, fields)
          return nil if raw.nil?

          unless raw.is_a?(Hash)
            raise InvalidDefinition.new("mr", "must be a map of segment → hook")
          end
          known = fields.map(&:name)
          segments = raw.map do |segment, hook|
            unless MR_SEGMENTS.include?(segment.to_s)
              raise InvalidDefinition.new(
                "mr.#{segment}",
                "unknown MR segment — the shared renderer's hookable " \
                "segments are: #{MR_SEGMENTS.join(', ')} (publisher and the " \
                "supplement suffix are the shared model's)",
              )
            end
            unless hook.is_a?(Hash)
              raise InvalidDefinition.new("mr.#{segment}", "must be a map")
            end
            check_keys("mr.#{segment}", hook, %w[field join glue])
            if hook.key?("field")
              name = hook["field"]
              unless known.include?(name)
                raise InvalidDefinition.new("mr.#{segment}.field",
                                            "unknown field #{name.inspect}")
              end
              [segment, Definition::MrField.new(field: name)]
            else
              join = hook["join"]
              glue = hook["glue"] || "-"
              unless join.is_a?(Array) && !join.empty? && join.all? do |f|
                known.include?(f) || list_fields(fields).include?(f)
              end
                raise InvalidDefinition.new(
                  "mr.#{segment}.join",
                  "must be a non-empty array of known field names, got " \
                  "#{join.inspect}",
                )
              end
              unless glue.is_a?(String) && !glue.empty?
                raise InvalidDefinition.new("mr.#{segment}.glue",
                                            "must be a separator string")
              end
              [segment, Definition::MrJoin.new(join: join, glue: glue)]
            end
          end
          if segments.map(&:first).uniq.size != segments.size
            raise InvalidDefinition.new("mr", "a segment is declared twice")
          end
          Definition::Mr.new(segments: segments.to_h)
        end

        def list_fields(fields)
          fields.select { |f| f.kind == "list" }.map(&:name)
        end

        # The OFFICIAL URN's ordered segments (`urn.official`): the scheme's
        # registered form (`urn:calconnect:<series>:<number>:<date>`) is the
        # generator's composition, declared — not inherited from a base
        # template that knows nothing of the scheme. A segment is a field
        # name (omitted when the field did not capture) or a fused
        # `{date: [fields...]}` group (the fields joined with `-`, the
        # group omitted when none captured). A definition without
        # `official:` keeps the shared base generator (doi's shape).
        # The OFFICIAL URN's ordered segments (`urn.official`): the scheme's
        # registered form is the generator's composition, declared — not
        # inherited from a base template that knows nothing of the scheme.
        # A segment is a field name (omitted when it did not capture), a
        # `{field:, lower:, affix:, edition_affix:}` row (lower downcases,
        # affix prefixes the value, edition_affix replaces the affix while
        # the fold flag holds), a fused `{date: [fields]}` group (the
        # fields joined with `-`), or a `{compose: [...]}` code (ordered
        # slots, each glued before the previously rendered). A definition
        # without `official:` keeps the shared base generator (doi's shape).
        def check_urn_official(official, fields, adopted)
          unless official.is_a?(Array)
            raise InvalidDefinition.new("urn.official",
                                        "must be an array of ordered segments")
          end
          # The wrapper-owned columns the adoption declares are segment
          # sources too ("edition" — the adoption face's own ordinal); so
          # is `subpart`, the shared model's column (a wrapper's
          # root-through read reaches it through the delegated document).
          known = fields.map(&:name) + ["subpart"]
          known << "edition" if adopted&.edition
          fold_targets = fields.select { |f| f.fold }.map { |f| f.fold.into }
          stage_fields = fields.select { |f| f.urn.is_a?(Hash) }.map(&:name)
          official.map.with_index do |segment, i|
            rule = "urn.official[#{i}]"
            case segment
            when String
              unless known.include?(segment)
                raise InvalidDefinition.new(rule, "unknown field #{segment.inspect}")
              end
              Definition::UrnField.new(name: segment)
            when Hash
              check_keys(rule, segment,
                         %w[field date compose lower affix edition_affix
                            pub_group stage_code type_abbr adopted_mr word guard])
              if segment.key?("guard") && !segment.key?("word")
                raise InvalidDefinition.new(
                  "#{rule}.guard",
                  "is only declared on a {word:, guard:} segment",
                )
              end
              if segment.key?("word")
                check_keys(rule, segment, %w[word guard])
                word = segment["word"]
                unless word.is_a?(String) && !word.empty?
                  raise InvalidDefinition.new("#{rule}.word",
                                              "must be a non-empty literal word")
                end
                guard = segment["guard"]
                unless guard.is_a?(String) && known.include?(guard)
                  raise InvalidDefinition.new(
                    "#{rule}.guard",
                    "must name a declared field — the word emits while it captured, " \
                    "got #{guard.inspect}",
                  )
                end
                Definition::UrnWord.new(word: word, guard: guard)
              elsif segment.key?("type_abbr")
                spec = segment["type_abbr"]
                unless spec.is_a?(Hash)
                  raise InvalidDefinition.new(
                    "#{rule}.type_abbr",
                    "must be {skip:} — the type abbr downcased, skipped " \
                    "when it spells the skip token",
                  )
                end
                check_keys("#{rule}.type_abbr", spec, %w[skip])
                skip = spec["skip"]
                unless skip.is_a?(String) && !skip.empty?
                  raise InvalidDefinition.new(
                    "#{rule}.type_abbr.skip",
                    "must be the abbr token the segment skips, got #{skip.inspect}",
                  )
                end
                Definition::UrnTypeAbbr.new(skip: skip)
              elsif segment.key?("field")
                name = segment["field"]
                unless known.include?(name)
                  raise InvalidDefinition.new(rule, "unknown field #{name.inspect}")
                end
                edition_affix = segment["edition_affix"]
                if edition_affix && !fold_targets.include?(name)
                  raise InvalidDefinition.new(
                    "#{rule}.edition_affix",
                    "the segment field #{name.inspect} carries no fold — an " \
                    "edition affix replaces the affix only where a fold flag " \
                    "decides the face",
                  )
                end
                Definition::UrnField.new(
                  name: name,
                  lower: segment["lower"] || false,
                  affix: segment["affix"],
                  edition_affix: edition_affix,
                )
              elsif segment.key?("pub_group")
                glue = segment["pub_group"]
                unless glue.is_a?(Hash) && glue.key?("glue") &&
                    glue["glue"].is_a?(String) && !glue["glue"].empty?
                  raise InvalidDefinition.new(
                    "#{rule}.pub_group",
                    "must be {glue:} — the separator fusing the publisher " \
                    "column and the copublishers list (\"cen-clc-etsi\")",
                  )
                end
                check_keys("#{rule}.pub_group", glue, %w[glue lower])
                Definition::UrnPubGroup.new(
                  glue: glue["glue"], lower: glue.fetch("lower", true),
                )
              elsif segment.key?("stage_code")
                spec = segment["stage_code"]
                unless spec.is_a?(Hash)
                  raise InvalidDefinition.new(
                    "#{rule}.stage_code",
                    "must be {field:} or {published: true} — the draft-stage " \
                    "column carrying the declared URN map, or the typed trio's " \
                    "own stage segment",
                  )
                end
                if spec.key?("published")
                  # The typed trio's segment: reads the identifier's
                  # typed_stage directly and fires for published rows too
                  # (the coded generator's own comparison).
                  check_keys("#{rule}.stage_code", spec, %w[published marker])
                  unless spec["published"] == true
                    raise InvalidDefinition.new(
                      "#{rule}.stage_code.published",
                      "must be true — the segment fires for published rows too",
                    )
                  end
                  next Definition::UrnStageCode.new(
                    field: nil, marker: spec["marker"] || "stage.", published: true,
                  )
                end
                unless spec.key?("field")
                  raise InvalidDefinition.new(
                    "#{rule}.stage_code",
                    "must be {field:} — the draft-stage column carrying the " \
                    "declared URN map",
                  )
                end
                name = spec["field"]
                field = fields.find { |f| f.name == name }
                unless field && field.urn.is_a?(Hash)
                  raise InvalidDefinition.new(
                    "#{rule}.stage_code",
                    "the field #{name.inspect} carries no `urn:` map — the " \
                    "stage segment renders the declared stage code",
                  )
                end
                check_keys("#{rule}.stage_code", spec, %w[field marker])
                Definition::UrnStageCode.new(field: name,
                                             marker: spec["marker"] || "stage.",
                                             published: false)
              elsif segment.key?("adopted_mr")
                unless adopted
                  raise InvalidDefinition.new(
                    "#{rule}.adopted_mr",
                    "the definition declares no `adopted:` dispatch — the " \
                    "fused adopted-MR segment reads the hook-provided adoption",
                  )
                end
                Definition::UrnAdoptedMr.new(marker: true)
              elsif segment.key?("date")
                date_fields = segment["date"]
                unless date_fields.is_a?(Array) && !date_fields.empty? &&
                    date_fields.all? { |f| known.include?(f) }
                  raise InvalidDefinition.new(
                    "#{rule}.date",
                    "must be a non-empty array of known field names",
                  )
                end
                Definition::UrnDate.new(fields: date_fields)
              else
                slots = segment["compose"]
                unless slots.is_a?(Array) && !slots.empty?
                  raise InvalidDefinition.new(
                    "#{rule}.compose",
                    "must be a non-empty array of {field:, glue:, style:} slots",
                  )
                end
                Definition::UrnCompose.new(
                  slots: slots.map.with_index do |slot, j|
                    check_urn_compose_slot("#{rule}.compose[#{j}]", slot, known,
                                           first: j.zero?)
                  end,
                )
              end
            else
              raise InvalidDefinition.new(
                rule,
                "must be a field name, {field: ...}, {date: [fields]}, " \
                "{compose: [...]}, {pub_group: {glue:}}, {stage_code: " \
                "{field:}}, {type_abbr: {skip:}} or {adopted_mr: true}",
              )
            end
          end
        end

        # One compose slot: the field it reads, the glue rendered before it
        # (or before each of its items, under `style: prefix`), and the
        # join style (default prefix — the parts-run shape).
        def check_urn_compose_slot(rule, slot, known, first: false)
          unless slot.is_a?(Hash)
            raise InvalidDefinition.new(rule, "must be a map")
          end
          check_keys(rule, slot, %w[field glue style])
          name = slot["field"]
          unless known.include?(name)
            raise InvalidDefinition.new(rule, "unknown field #{name.inspect}")
          end
          glue = slot["glue"]
          if first
            unless glue.nil?
              raise InvalidDefinition.new(
                "#{rule}.glue",
                "the first slot carries no glue — nothing renders before it",
              )
            end
          elsif !(glue.is_a?(String) && !glue.empty?)
            raise InvalidDefinition.new("#{rule}.glue", "must be a separator string")
          end
          style = slot["style"] || "prefix"
          unless LIST_RENDER_STYLES.include?(style)
            raise InvalidDefinition.new(
              "#{rule}.style",
              "unsupported style #{style.inspect} — known: " \
              "#{LIST_RENDER_STYLES.join(', ')}",
            )
          end
          Definition::UrnSlot.new(field: name, glue: glue, style: style)
        end

        def check_examples_shape(raw)
          examples = raw["examples"]
          unless examples.is_a?(Hash)
            raise InvalidDefinition.new("examples",
                                        "section is required — a definition without " \
                                        "examples does not compile (they are the " \
                                        "live test panel, not documentation)")
          end
          check_keys("examples", examples, %w[positives negatives])

          positives = examples["positives"]
          unless positives.is_a?(Array) && !positives.empty?
            raise InvalidDefinition.new("examples.positives",
                                        "at least one positive example is required")
          end

          positives = positives.map.with_index do |row, i|
            rule = "examples.positives[#{i}]"
            if row.is_a?(String)
              Definition::Positive.new(input: row, renders: nil)
            elsif row.is_a?(Hash)
              check_keys(rule, row, %w[input renders])
              input = row["input"]
              unless input.is_a?(String) && !input.empty?
                raise InvalidDefinition.new("#{rule}.input", "must be an identifier string")
              end
              renders = row["renders"]
              if renders && !renders.is_a?(String)
                raise InvalidDefinition.new("#{rule}.renders", "must be a string")
              end
              Definition::Positive.new(input: input, renders: renders)
            else
              raise InvalidDefinition.new(rule,
                                          "must be a string or {input:, renders:}")
            end
          end

          negatives = (examples["negatives"] || []).map do |input|
            unless input.is_a?(String) && !input.empty?
              raise InvalidDefinition.new("examples.negatives",
                                          "each negative must be an identifier string")
            end
            input
          end

          { positives: positives, negatives: negatives }
        end

        def check_reserved(rule, token)
          core = token.to_s.downcase.tr(":-_.", "")
          return unless RESERVED_TOKENS.include?(core)

          raise InvalidDefinition.new(
            rule,
            "reserved token #{token.inspect} — `ed`, `amd` and `cor` belong to " \
            "the edition/supplement machinery and cannot be claimed by a " \
            "definition",
          )
        end

        def single_line?(term)
          !term.include?("\n")
        end

        def balanced?(term)
          depth_paren = 0
          depth_bracket = 0
          quote = false
          term.each_char do |char|
            case char
            when '"' then quote = !quote
            when "(" then depth_paren += 1 unless quote
            when ")" then depth_paren -= 1 unless quote
            when "[" then depth_bracket += 1 unless quote
            when "]" then depth_bracket -= 1 unless quote
            end
            return false if depth_paren.negative? || depth_bracket.negative?
          end
          !quote && depth_paren.zero? && depth_bracket.zero?
        end

        def walk(template, &)
          template.sequences.each do |seq|
            seq.each do |item|
              yield item
              (Template::Opt === item || Template::Group === item) && walk(item.inner, &)
            end
          end
        end
      end
    end
  end
end
