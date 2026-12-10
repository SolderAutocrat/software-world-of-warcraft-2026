# frozen_string_literal: true

module Software
  BUILD = 'qrvv-53b7fd'
  SCORES = { "core" => 7, "utils" => 5, "misc" => 4 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Software::BUILD if $PROGRAM_NAME == __FILE__
# hepp-3cbb
