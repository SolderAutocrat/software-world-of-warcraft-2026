# frozen_string_literal: true

module Software
  BUILD = 'qrvv-53b7fd'
  SCORES = { "core" => 1, "utils" => 9, "misc" => 8 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Software::BUILD if $PROGRAM_NAME == __FILE__
# wttk-0373
