# frozen_string_literal: true

# Lines through the styling stations, in grid units.
class Profile
  def initialize(*points)
    @points = points.each_slice(2).to_a
  end

  def [](x)
    i = @points.bsearch_index { |station, _| station >= x }
    return @points.last.last unless i
    return @points.first.last if i.zero?

    a, low = @points[i - 1]
    b, high = @points[i]
    low + (high - low) * (x - a).fdiv(b - a)
  end
end

class Coupe
  RED = 0xf01826
  FIRE = 0xff4950
  WINE = 0x92091b
  SHADE = 0xbd0b1c
  SEAM = 0x580e1a
  BLACK = 0x090d14
  CARBON = 0x1c222c
  SLATE = 0x384353
  LED = 0xedffff

  WIDTH = Profile.new(0, 13, 4, 19, 10, 22, 18, 23.8, 29, 23.6, 43, 21.8,
                      59, 21.8, 77, 24.7, 95, 24.7, 105, 23, 111, 18)
  BONNET = Profile.new(0, 13, 6, 16, 20, 19, 33, 21, 60, 21, 81, 24, 98, 22, 111, 23)
  SHOULDER = Profile.new(0, 13, 6, 18, 13, 23, 19, 25.7, 25, 26, 31, 24, 39, 21,
                         55, 21, 68, 23, 81, 26, 90, 27, 98, 25, 106, 23, 111, 23)
  ROOF = Profile.new(28, 20, 44, 32, 51, 35.8, 58, 37, 66, 36.6, 73, 35,
                     82, 30, 94, 24, 100, 22)
  GLASS = Profile.new(27, 16, 40, 20, 62, 20, 80, 18, 98, 12)

  def initialize
    @grid = Array.new(112 * 38 * 52, 0)
  end

  # Draw both halves together. The centre plane lies between cells.
  def put(x, y, d, color)
    center = (y * 52 + 25) * 112 + x
    @grid[center - d * 112] = @grid[center + (d + 1) * 112] = color
  end

  def build
    112.times do |x|
      25.times { |d| section(x, d) }
    end
    trim
    mirrors
    [22, 88].each { |x| wheel(x) }
    @grid.pack('V*')
  end

  private

  def section(x, d)
    width = WIDTH[x]
    edge = width - d
    return if edge.negative?

    blend = ((d - 9) / 9.0).clamp(0, 1)
    crown = BONNET[x] * (1 - blend) + SHOULDER[x] * blend
    top = (crown - [2 - edge, 0].max * 0.9).round
    axle = x < 55 ? 22 : 88
    bottom = x > 98 ? 5 + (x - 98) / 4 : 4
    (bottom..top).each do |y|
      radius = Math.hypot(x - axle, [y - 11.5, 0].max)
      if d >= 13 && radius < 13.3
        put(x, y, d, BLACK) if d <= 17
        next
      end

      inset = [(16 - y) * 0.16, 0].max
      inset += (1 - (x - 55).abs / 20.0).clamp(0, 1) * 1.6 if y < 16
      next if y > 5 && edge < inset && radius > 14.6

      color = paint(x, y, d, edge, top, radius)
      color = nose(x, y, d, color) if x < 14
      color = tail(y, d, color) if x >= 104
      next unless color
      next if color == BLACK && x.between?(52, 73) && edge < inset + 1.5
      put(x, y, d, color)
    end
    canopy(x, d, top) if x.between?(30, 95)
  end

  def paint(x, y, d, edge, top, radius)
    return y == 5 ? SLATE : CARBON if y <= 5 && (edge < 3 || x < 10)
    if edge < 3 && radius < 14.7
      return radius < 13.9 ? SEAM : FIRE
    end
    if y == top
      if x.between?(84, 95) && d.between?(14, 16)
        return x % 3 == 2 ? SHADE : BLACK
      end
      if x.between?(12, 31)
        ridge = 6 + (x - 12) * 0.28
        return FIRE if d == ridge.round
        if x.between?(17, 26) && d.between?(4, ridge - 2)
          return x % 3 == 0 ? SLATE : BLACK
        end
      end
      return SHADE if d.between?(10, 12) && x.between?(10, 29)
      return FIRE if edge.between?(1, 2)
      return SHADE if edge < 1
      return RED
    end
    return side(x, y, top) if edge < 6 && x.between?(34, 76)
    return WINE if y < 9
    return SHADE if y < 15 || edge < 1
    RED
  end

  def side(x, y, top)
    # A rising blade feeds the air scoop ahead of the rear wheel.
    low = 7 + (x - 52) * 0.27
    high = 8 + (x - 52) * 0.67
    if x.between?(52, 73) && x < 68 + (y - 10) * 0.52
      return BLACK if y.between?(low, high)
      return FIRE if y == low.floor
    end
    return SEAM if x == 39 - (y - 12) / 6 || (x.between?(39, 58) && y == 7)
    return SEAM if x == 60 + (y - 12) / 3 && y >= 9
    return CARBON if x.between?(55, 59) && y == 19
    return FIRE if y == top - 1
    return RED if y >= 16
    return SHADE if y >= 9 + (x - 38) * 0.15
    WINE
  end

  def nose(x, y, d, color)
    if x <= 10 && d.between?(12, 20)
      start = 2 + (d - 12) * 0.65
      t = x - start.round
      if t.between?(0, 5) && y >= 14
        return LED if t == 1 || (t == 3 && d >= 14) || (d == 18 && t == 2)
        return 0x85d5ff if d == 18 && t < 5
        return BLACK
      end
    end
    return color if x > 8 || y < 6
    if y <= 11 && d <= 8 + (11 - y) * 0.6
      return SLATE if y == 6
      return x < 2 ? nil : BLACK
    end
    if d.between?(13, 19) && y <= 12
      return y == 8 || y == 11 ? SLATE : BLACK
    end
    color
  end

  def tail(y, d, color)
    return SHADE if y == 23
    if y.between?(14, 20) && d <= 20
      return 0xff3040 if y == 18 || (d >= 7 && y == 16) || (d == 20 && y == 17)
      return 0xff9682 if y == 19 && d.between?(8, 19)
      return BLACK
    end
    return d % 5 == 2 ? SLATE : CARBON if y <= 12
    color
  end

  def canopy(x, d, base)
    height = ROOF[x] - 0.013 * d * d
    height = [height, 21 + (GLASS[x] - d) * 2.35].min
    (base + 1..height.round).each do |y|
      # Curved screen edges, then a narrow A pillar and a tapered quarter window.
      front = x < 49 - 0.021 * d * d
      back = x > 71 + 0.024 * d * d
      side = d >= 13 && x > 36 + (y - 21) * 1.11 && x < 78 - (y - 24) * 0.82
      color = RED
      if front && d < 18 - (y - 21) * 0.43
        color = glass(x, y, d)
      elsif back && d < 12 && x < 95
        color = glass(x, y, d)
        color = CARBON if x >= 80 && x % 4 == 0
      elsif side && y <= ROOF[x] - 4
        color = x.between?(62, 63) ? BLACK : glass(x, y, d)
      end
      put(x, y, d, color)
    end
  end

  def glass(x, y, d)
    light = y - d * 0.27 + x * 0.04
    return 0x101928 if light < 22
    return 0x192b40 if light < 26
    return 0x254058 if light < 30
    return 0x365770 if light < 33
    0x6491b1
  end

  def trim
    # Front splitter and a kicked-up trailing edge.
    (0..10).each do |x|
      (0..WIDTH[x + 2].round).each do |d|
        put(x, 4, d, CARBON)
        put(x, 5, d, d >= WIDTH[x + 1] ? SLATE : BLACK)
      end
    end
    (0..20).each do |d|
      x = 111 - [d - 15, 0].max / 2
      put(x - 1, 23, d, FIRE)
      put(x, 23, d, RED)
      put(x, 24, d, CARBON)
      put(x - 1, 24, d, BLACK)
    end
    # Recessed diffuser fins and titanium exhaust surrounds.
    [2, 7, 11].each do |d|
      (103..110).each do |x|
        (6..9).each { |y| put(x, y, d, y == 6 ? SLATE : CARBON) }
      end
    end
    (13..17).each do |d|
      (7..12).each do |y|
        r = Math.hypot(d - 15, y - 9.5)
        next if r > 2.6
        put(110, y, d, r < 1.8 ? BLACK : SLATE)
        put(111, y, d, y > 9 ? 0xd7e3ed : 0x8795a7) if r >= 1.8
      end
    end
  end

  def mirrors
    (19..24).each { |d| put(40, 23, d, BLACK) }
    (38..41).each do |x|
      (22..25).each do |d|
        next if d == 25 && x == 38
        put(x, 24, d, x == 41 ? SLATE : SHADE)
        put(x, 25, d, x == 41 ? 0x87aebe : FIRE)
      end
    end
  end

  def wheel(center)
    (-12..12).each do |dx|
      24.times do |y|
        dy = y - 11.5
        r = Math.hypot(dx, dy)
        next if r > 12.1

        angle = Math.atan2(dy, dx)
        (14..23).each do |d|
          next if r > 11.3 && (d == 14 || d == 23)
          rubber = [16, 20].include?(d) ? BLACK : CARBON
          color = d >= 22 ? rim(r, angle, dy, d) : rubber
          put(center + dx, y, d, color) if color
        end
      end
    end
  end

  def rim(r, angle, dy, d)
    return BLACK if r > 11
    return r < 9.8 ? 0x272932 : 0x151720 if r > 9
    gold = dy > 0 ? 0xffedbf : 0xe59a50
    return gold if r > 8.0
    return BLACK if r < 1
    return 0xf6b651 if r < 2.1

    sector = (angle + 0.32) % (Math::PI * 0.4) - Math::PI * 0.2
    spoke = (sector.abs * r - (r - 3) * 0.37).abs
    return gold if spoke < 0.55
    return 0x895126 if spoke < 0.8

    # The brake disc and caliper sit one cell behind the spokes.
    return if d == 23
    return RED if Math.cos(angle) > 0.86 && r.between?(5, 7.5)
    r < 6.3 ? 0x303443 : BLACK
  end
end

STDOUT.binmode.write(Coupe.new.build)
