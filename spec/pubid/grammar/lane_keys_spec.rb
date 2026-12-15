# frozen_string_literal: true

require 'spec_helper'

require 'json'
require 'parsanol/parg'

RSpec.shared_context 'with the lane key artifacts' do
  def artifact(flavor)
    @artifact ||= {}
    @artifact[flavor] ||= Parsanol::PARG::Artifact.new(
      JSON.parse(File.read(File.join(PFS_REPO_ROOT, "artifacts/#{flavor}.json"))),
      nil,
      File.join(PFS_REPO_ROOT, 'tables'),
      imports_dir: File.join(PFS_REPO_ROOT, 'grammars')
    )
  end

  def bound(flavor, input)
    flavor_artifact = artifact(flavor)
    entry = flavor_artifact.envelope['default_entry'] || flavor_artifact.entries.first
    JSON.parse(JSON.generate(flavor_artifact.apply_bindings(entry, flavor_artifact.parse(entry, input))))
  end
end

RSpec.describe 'the CSA bundle lane key' do
  include_context 'with the lane key artifacts'

  it 'binds the amendment year to the amendment, not to the base' do
    expect(bound('csa', 'CSA C22.2-60601-1 + A2:22')['csa_code_part']).to eq(
      [
        { 'part_code' => 'C22.2-60601-1', 'part_has_publisher' => 'CSA ' },
        { 'part_code' => 'A2', 'part_year' => '22', 'part_colon_format' => ':' }
      ]
    )
  end

  it 'keeps the dated bundle map' do
    expect(bound('csa', 'CSA C22.2 NO. 60601-1:14 + A2:22')['csa_code_part']).to eq(
      [
        { 'part_code' => 'C22.2', 'part_year' => '14', 'part_colon_format' => ':',
          'part_no_notation' => 'NO.', 'part_no_number' => '60601-1',
          'part_has_publisher' => 'CSA ' },
        { 'part_code' => 'A2', 'part_year' => '22', 'part_colon_format' => ':' }
      ]
    )
  end
end

RSpec.describe 'the BSI committee document lane key' do
  include_context 'with the lane key artifacts'

  it 'parses without the YY/ prefix' do
    map = bound('bsi', '30300822 DC')
    expect(map).to include('document_number' => '30300822')
    expect(map).not_to have_key('year')
  end

  it 'keeps the dated map' do
    expect(bound('bsi', '14/30300822 DC'))
      .to include('year' => '14', 'document_number' => '30300822')
  end
end

RSpec.describe 'the CIE identical adoption lane key' do
  include_context 'with the lane key artifacts'

  it 'parses a bare language marker' do
    expect(bound('cie', 'CIE S 011/E (ISO 15469:2004(E))')).to eq(
      'number' => '011', 'lang_code' => 'E', 's_prefix' => 'S ',
      'iso_reference' => '15469:2004(E)'
    )
  end

  it 'keeps the dated map' do
    expect(bound('cie', 'CIE S 011/E:2003 (ISO 15469:2004(E))'))
      .to include('lang_code' => 'E', 'lang_colon' => ':', 'year' => '2003')
  end
end

RSpec.describe 'the OIML amendment lane key' do
  include_context 'with the lane key artifacts'

  it 'parses without the (YYYY)' do
    map = bound('oiml', 'Amendment to OIML D 2 (E)')
    expect(map).to include('publisher' => 'OIML', 'type' => 'D', 'language' => 'E')
    expect(map).to have_key('base')
    expect(map).not_to have_key('year')
  end

  it 'keeps the dated map' do
    expect(bound('oiml', 'Amendment (2004) to OIML D 2 (E)')).to include('year' => '2004')
  end
end

RSpec.describe 'the IEEE and CSA dual-published lane keys' do
  include_context 'with the lane key artifacts'

  it 'parses the undated key' do
    expect(bound('ieee', 'IEEE Std 844.1/CSA C22.2 NO. 293.1'))
      .to include('number' => '844', 'part' => '.1', 'csa_portion' => 'C22.2 NO. 293.1')
  end

  it 'parses the all-parts key without its suffix' do
    expect(bound('ieee', 'IEEE Std 844/CSA C22.2 NO. 293.1'))
      .to include('number' => '844', 'csa_portion' => 'C22.2 NO. 293.1')
  end

  it 'keeps the dated map' do
    expect(bound('ieee', 'IEEE Std 844.1-2017/CSA C22.2 No. 293.1-17'))
      .to include('year' => '2017', 'csa_portion' => 'C22.2 No. 293.1-17')
  end
end
