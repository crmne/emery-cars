# frozen_string_literal: true

# Model one half in longitudinal stations. Outboard distances start at
# zero on the two cells straddling the centre plane.
class Coupe
  LENGTH = 112
  HEIGHT = 38
  WIDTH = 52
  AXLES = [23, 88].freeze

  INK = 0x090d16
  CARBON = 0x1b202c
  STEEL = 0x465161
  CHERRY = 0x920d22
  RUBY_RED = 0xc81023
  VERMILION = 0xed1c26
  FLARE = 0xff4436

  def initialize
    @cells = Array.new(LENGTH * HEIGHT * WIDTH, 0)
  end

  def paint(x, y, d, color)
    offset = (y * WIDTH + WIDTH / 2) * LENGTH + x
    @cells[offset + d * LENGTH] = @cells[offset - (d + 1) * LENGTH] = color
  end

  def build
    LENGTH.times { |x| section(x) }
    glazing
    AXLES.each { |x| wheel(x) }
    mirrors
    @cells.pack('V*')
  end

  private

  def profile(x, stations)
    stations.each_cons(2) do |(a, low), (b, high)|
      return low + (high - low) * (x - a).fdiv(b - a) if x <= b
    end
    stations.values.last
  end

  def section(x)
    width = profile(x, 0 => 18, 11 => 23, 22 => 24, 35 => 23, 52 => 21,
                       65 => 22, 81 => 24, 95 => 24, 105 => 23, 110 => 20)
    deck = profile(x, 0 => 14, 8 => 16, 29 => 19, 43 => 20, 62 => 20,
                      82 => 22, 99 => 21, 110 => 22)
    crest = profile(x, 0 => 14, 10 => 19, 19 => 24, 26 => 24, 39 => 20,
                       56 => 20, 68 => 22, 81 => 25, 94 => 25, 108 => 21)
    (0..width.round).each { |d| body(x, d, width, deck, crest) }
  end

  def body(x, d, width, deck, crest)
    nose = 1 + (d / 10.0)**2
    tail = 110 - (d / 12.0)**2
    return unless x.between?(nose.round, tail.round)

    # Blend the central deck into raised haunches, then roll off the edge.
    ridge = (d - 9).fdiv(10).clamp(0, 1)
    top = (deck + (crest - deck) * ridge**2 - [d - width + 3, 0].max**2 * 0.28).round
    dx = AXLES.map { |axle| (x - axle).abs }.min
    # Keep a continuous skin over the wheel well, even where the hood
    # dips below the crown of the tire.
    if dx <= 12 && d >= 13
      crown = 10 + Math.sqrt(12.5**2 - dx**2)
      top = [top, crown.round].max
    end
    front = x - nose.round
    rear = tail.round - x

    (3..top).each do |y|
      arch = Math.hypot(dx, [y - 10, 0].max)
      next if d >= 14 && arch < 11.6

      inset = width - d
      inset -= (7 - y) * 0.45 if y.between?(4, 6)
      inset -= (y - 14).abs * 0.17 if y.between?(7, 14) && dx > 14
      next if inset < -0.5

      color = case y
              when 3 then CARBON
              when 4 then CHERRY
              when 5..10 then RUBY_RED
              when 11..15 then 0xda1222
              else VERMILION
              end
      color = FLARE if y == top && d >= 17
      color = 0xff302a if y == top && d < 9
      color = INK if arch < 11.6 && d == 13 && y < top
      color = side(x, y, arch, inset, color) if d >= 18
      color = bonnet(x, d, top - y, color) if x < 36 && y >= 13
      color = fascia(y, d, front, color) if front <= 3
      color = stern(y, d, rear, color) if rear <= 4
      paint(x, y, d, color) if color
    end
    paint(x - 1, 3, d, CARBON) if front.zero?
    paint(x + 1, 3, d, CARBON) if rear.zero?
    paint(x, top + 1, d, VERMILION) if rear <= 2 && d < 21
  end

  def side(x, y, arch, inset, color)
    return CHERRY if arch < 12.3
    return FLARE if arch < 13.1 && y >= 10
    return color unless x.between?(36, 76)
    return CARBON if y == 4
    return FLARE if y == 6
    return color if inset > 2
    # Door shut lines and flush pull
    return 0x710f20 if y.between?(7, 19) && [40 + (17 - y) / 5, 65 - (16 - y) / 4].include?(x)
    return 0x581222 if y == 7 && x.between?(42, 63)
    return CARBON if y == 17 && x.between?(59, 63)
    return STEEL if y == 18 && x.between?(60, 63)
    # Triangular side scoop
    if y.between?(8, 17) && x.between?(66 + (17 - y) / 2, 74)
      return x >= 73 ? CARBON : INK
    end
    return FLARE if y == 16 && x < 65
    color
  end

  def bonnet(x, d, depth, color)
    return color if depth > 1
    if d.between?(12, 21)
      sweep = x - 5 - (d - 12) / 2
      return 0xe7ffff if sweep.zero? || (sweep == 3 && d >= 15)
      return 0x90d9ff if d == 21 && sweep.between?(0, 3)
      return INK if sweep.between?(-1, 4)
    end
    return color unless depth.zero?
    return FLARE if d == 7 + x / 6 && x > 7
    return RUBY_RED if d == 8 + x / 6 && x > 7
    return CHERRY if x == 8 && d <= 8
    return x.even? ? CARBON : INK if x.between?(20, 27) && d.between?(6, 9)
    color
  end

  def fascia(y, d, depth, color)
    return color unless y.between?(5, 12)
    if d <= 12 - (y - 5) / 3 || (d.between?(15, 20) && y <= 11)
      return nil if depth < 2
      return y % 3 == 0 ? STEEL : CARBON if d >= 15
      return CARBON if (y + d).even?
      return INK
    end
    color
  end

  def stern(y, d, depth, color)
    if y.between?(15, 19)
      return 0xff2435 if y == 18
      return 0xff7255 if y == 17 && d >= 8
      return 0xff1837 if d.between?(17, 19) && y == 16
      return INK
    end
    return color if y > 11
    pipe = Math.hypot(y - 7, (d - 15.5).abs - 2.5)
    return 0x05060a if pipe < 1.5
    return y >= 7 ? 0xdde8ee : 0x89949f if pipe < 2.5
    return INK if y.between?(6, 9) && d < 11 && (y + d).even?
    return INK if depth < 3 && y <= 5 && d < 11 && d % 5 != 0
    y == 11 ? CHERRY : CARBON
  end

  def glazing
    (32..97).each do |x|
      height = profile(x, 32 => 19, 50 => 32, 56 => 34, 65 => 34,
                          72 => 33, 80 => 30, 97 => 21)
      base = profile(x, 32 => 19, 60 => 20, 72 => 21, 97 => 22).round
      20.times do |d|
        roof = (height - 0.012 * d**2 - 1.65 * [d - 13, 0].max).round
        (base..roof).each do |y|
          color = VERMILION
          if d <= 13 && (x < 51 || x >= 74) && x.between?(34, 93)
            color = glass(x, y, d) unless d == 13
          elsif d >= 14 && y > base && x > 35 + (y - 20) * 1.55 && x < 84 - (y - 20)
            color = glass(x, y, d)
            color = INK if y == base + 1 || x.between?(66, 67) || d == 14
          elsif d == 13
            color = FLARE
          end
          paint(x, y, d, color)
        end
      end
    end
  end

  def glass(x, y, d)
    reflection = d < 14 ? d + x / 3 : x + y
    return 0x537a92 if reflection.between?(21, 22) || reflection.between?(78, 80)
    return 0x38596f if y >= 29
    y >= 25 ? 0x233d55 : 0x152739
  end

  def mirrors
    (17..25).each do |d|
      x = 43 - (d - 19) / 3
      paint(x, 21, d, INK)
      next if d < 21
      (x - 1..x + 2).each do |a|
        paint(a, 22, d, CARBON)
        paint(a, 23, d, a == x + 2 ? 0x8cadbd : VERMILION)
        paint(a, 24, d, FLARE) if d.between?(22, 24) && a < x + 2
      end
    end
  end

  def wheel(axle)
    face = axle == AXLES.first ? 23 : 24
    (-10..10).each do |dx|
      (-10..10).each do |dy|
        radius = Math.hypot(dx, dy)
        next if radius > 10.65
        (14..face).each do |d|
          color = wheel_color(radius, dx, dy, face - d)
          paint(axle + dx, 10 + dy, d, color) if color
        end
      end
    end
  end

  def wheel_color(r, x, y, depth)
    if r > 7.6
      return nil if r > 10 && [0, 8].include?(depth)
      return 0x10111a if depth.zero? && r < 9
      return CARBON if depth.zero? || (depth == 1 && y > 0)
      return [3, 6].include?(depth) ? INK : 0x141721
    end
    gold = y.positive? ? 0xffda91 : 0xc88b48
    return 0xffedc2 if r >= 6.7 && y > 1
    return gold if r >= 6.7
    return INK if r < 1
    return 0xf3b65e if r <= 2
    angle = Math.atan2(x, y) * 5
    return gold if Math.cos(angle) > 0.78
    return nil if depth.zero?
    return VERMILION if x.between?(4, 5) && y.abs <= 2
    r < 5.3 ? 0x303443 : INK
  end
end

STDOUT.binmode.write(Coupe.new.build)
