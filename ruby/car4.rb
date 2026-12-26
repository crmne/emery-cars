# frozen_string_literal: true

class Coupe
  LENGTH = 112
  HEIGHT = 38
  WIDTH = 52
  AXLES = [22, 89].freeze

  SCARLET = 0xed1724
  FLARE = 0xff3740
  CRIMSON = 0xc40920
  RUBY_RED = 0x900e23
  SEAM = 0x560f20
  BLACK = 0x0b1019
  CARBON = 0x202838
  GRAPHITE = 0x394252
  SILVER = 0xc6d4df
  LED = 0xe9ffff

  def initialize
    @cells = Array.new(LENGTH * HEIGHT * WIDTH, 0)
  end

  def build
    LENGTH.times do |x|
      section = cross_section(x)
      (0..section.width).each do |d|
        top = surface(section, d)
        body(section, d, top)
        cabin(x, d, top)
        lamps(x, d, top)
        spoiler(x, d)
      end
    end
    mirrors
    exhausts
    AXLES.each { |x| wheel(x) }
    @cells.pack('V*')
  end

  private

  # Work in half-sections. The two innermost rows straddle the centre plane.
  def put(x, y, d, color)
    i = (y * WIDTH + WIDTH / 2) * LENGTH + x
    @cells[i + d * LENGTH] = @cells[i - (d + 1) * LENGTH] = color
  end

  def profile(x, points)
    points.each_cons(2) do |(a, low), (b, high)|
      return low + (high - low) * (x - a).fdiv(b - a) if x <= b
    end
    points.last.last
  end

  PLAN = { 0 => 10, 3 => 18, 8 => 22, 16 => 23, 30 => 23, 43 => 21,
           59 => 21, 78 => 23, 99 => 23, 106 => 22, 109 => 19, 111 => 10 }.freeze
  DECK = { 0 => 13, 5 => 15, 17 => 17, 33 => 20, 50 => 21, 70 => 22,
           86 => 23, 100 => 22, 107 => 23, 111 => 21 }.freeze
  SHOULDER = { 0 => 13, 7 => 18, 14 => 23, 20 => 25, 25 => 25, 34 => 22,
               46 => 21, 57 => 21, 69 => 23, 81 => 26, 93 => 26, 104 => 23,
               111 => 21 }.freeze

  Section = Data.define(:x, :width, :deck, :ridge, :dx, :arch)

  def cross_section(x)
    dx = AXLES.map { |axle| (x - axle).abs }.min
    arch = dx <= 12 ? 11 + Math.sqrt(12.6**2 - dx**2).floor : -1
    Section.new(x, profile(x, PLAN).round, profile(x, DECK), profile(x, SHOULDER), dx, arch)
  end

  # Blend the centre deck into the fender ridge, then roll off the outer edge.
  def surface(section, d)
    x, deck, ridge = section.x, section.deck, section.ridge
    crease = x < 36 ? 8 + x * 0.13 : 13
    blend = ((d - crease) / (19 - crease)).clamp(0, 1)
    height = (deck + (ridge - deck) * blend - [d - 20, 0].max * 0.78).round
    d.between?(16, 21) ? [height, section.arch + 1].max : height
  end

  def body(section, d, top)
    x, width, dx, arch = section.x, section.width, section.dx, section.arch

    # A dark inner liner closes the gap between the tire and the arch.
    if d == 15
      (5..arch).each { |y| put(x, y, d, BLACK) }
    end
    (3..top).each do |y|
      next if d >= 15 && y <= arch
      next if d > width - inset(x, y, dx)
      next if x == 0 && y > 4 && y < 11

      paint = enamel(y, d, top)
      if d >= width - 1 && y >= 10 && dx <= 13
        radius = Math.hypot(dx, y - 11)
        paint = y >= 19 ? FLARE : SCARLET if radius.between?(12.6, 13.8)
      end
      paint = side(x, y, top, paint) if d >= width - 4 && x.between?(35, 76)
      paint = front(y, d, paint) if x <= 8
      paint = rear(x, y, d, paint) if x >= 103
      paint = hood(x, d, paint) if x < 34 && y == top
      if y == top && x.between?(93, 102) && d.between?(2, 12)
        paint = x % 3 == 0 ? GRAPHITE : BLACK
      end
      put(x, y, d, paint)
    end
  end

  def enamel(y, d, top)
    case y
    when 3 then BLACK
    when 4 then CARBON
    when 5..7 then RUBY_RED
    when 8..14 then CRIMSON
    when top then d.between?(17, 20) ? FLARE : SCARLET
    when top - 2 then 0xff2630
    else SCARLET
    end
  end

  def inset(x, y, dx)
    depth = y.between?(5, 10) || (y.between?(11, 15) && dx > 14) ? 1 : 0
    depth += (x - 52) / 8 if x.between?(54, 72) && y.between?(9, intake_edge(x))
    depth
  end

  def intake_edge(x)
    [8 + (x - 52) * 0.66, 20].min.floor
  end

  def side(x, y, top, paint)
    return paint if y < 4
    return SCARLET if y == 5 || (y == 6 && x > 58)
    return CARBON if y == 4 && x > 40
    return SEAM if (x == 39 + (19 - y) / 5 && y.between?(7, 19)) ||
                   (y == 7 && x.between?(41, 63)) ||
                   (x == 65 + (y - 10) / 3 && y.between?(7, 20))
    return SEAM if x.between?(59, 63) && y == 18
    return FLARE if x.between?(59, 63) && y == 19

    # A rising blade surrounds the intake ahead of the rear wheel.
    if x.between?(52, 75)
      low = 7 + (x - 52) / 8
      high = intake_edge(x)
      return FLARE if y == high + 1
      return CRIMSON if y == high + 2
      return RUBY_RED if y.between?(low, high) && x < 65
      return x == 74 || y == high ? CARBON : BLACK if y.between?(low, high) && x <= 74
    end
    y == top - 3 ? 0xff3035 : paint
  end

  def front(y, d, paint)
    return 0xff4b46 if y == 12 && d.between?(10, 19)
    return paint unless y.between?(5, 11)
    if d <= 12 - (y - 5) * 0.55 || (d >= 14 && d <= 20 && y <= 10)
      return GRAPHITE if d >= 14 && [6, 9].include?(y)
      return (y + d).even? ? BLACK : 0x171d28
    end
    SCARLET
  end

  def rear(x, y, d, paint)
    return d % 5 == 2 ? GRAPHITE : BLACK if y <= 8 && d <= 19
    return RUBY_RED if y == 9
    return CARBON if y == 23 && x >= 106
    return paint unless y.between?(13, 19)
    return BLACK if d >= 22
    return 0xff3442 if y == 18 || (y == 16 && d >= 10)
    return 0xffce97 if y == 17 && d.between?(8, 19)
    return 0xff1829 if y == 17
    y == 14 && d.odd? ? CARBON : BLACK
  end

  def hood(x, d, paint)
    return paint unless x.between?(6, 32)
    return CRIMSON if d == (7 + x * 0.17).round
    if x.between?(17, 26) && d.between?(4 + (x - 17) / 4, 8)
      return x % 3 == 0 ? GRAPHITE : BLACK
    end
    paint
  end

  def lamps(x, d, top)
    return unless d.between?(12, 20)
    start = 3 + (d - 12) * 0.65
    offset = x - start.round
    return unless offset.between?(0, 3 + (d - 12) / 3)
    color = case offset
            when 0, 1 then LED
            when 3 then d >= 14 ? 0xa2e6ff : CARBON
            else CARBON
            end
    height = top + 1
    put(x, height - 2, d, CARBON) if offset.zero?
    put(x, height - 1, d, color)
    put(x, height, d, color)
  end

  ROOFLINE = { 28 => 19, 34 => 22, 48 => 32, 54 => 34, 65 => 34,
               71 => 33, 80 => 29, 94 => 23 }.freeze

  def cabin(x, d, sill)
    return unless x.between?(28, 94) && d <= 19
    crown = profile(x, ROOFLINE) - (d / 14.0)**3
    top = [crown, 21 + (19 - d) * 2.45].min.round
    (sill + 1..top).each do |y|
      side = d >= 19 - (y - 21) / 2.45 - 1.1
      color = if side && x >= 36 + (y - 21) * 1.4 && x <= 89 - (y - 21) * 1.25
                side_window(x, y)
              elsif x < 52 - (d / 8.0)**2
                glass(x + d / 3, y, d)
              elsif x > 72 + d / 4 && d < 13 && x < 92 - d / 3
                glass(x, y, d)
              else
                d == 13 ? FLARE : SCARLET
              end
      put(x, y, d, color)
    end
  end

  def glass(x, y, d)
    return SCARLET if d >= 17
    return BLACK if d >= 15 || y <= 21
    return 0x597c98 if x.between?(38, 40) || x.between?(84, 85)
    return 0x426380 if x.between?(41, 42) || x.between?(86, 87)
    return 0x314962 if y < 26
    y < 30 ? 0x23374e : 0x17263b
  end

  def side_window(x, y)
    left = 37 + (y - 21) * 1.52
    right = 83 - (y - 21) * 1.45
    return SCARLET unless y.between?(22, 32) && x.between?(left, right)
    return BLACK if y == 22 || y == 32 || x < left + 2 || x > right - 2 ||
                    x.between?(68, 69)
    return 0x38536b if (x + y).between?(78, 82)
    y < 26 ? 0x21344a : 0x142338
  end

  def mirrors
    (19..25).each do |d|
      (41..46).each do |x|
        if d < 22
          put(x, 22, d, BLACK) if x.between?(43, 44)
        elsif (x - 44)**2 + (d - 23)**2 <= 9
          put(x, 22, d, CARBON)
          put(x, 23, d, x == 46 ? SILVER : SCARLET)
          put(x, 24, d, FLARE) if x.between?(43, 45)
        end
      end
    end
  end

  def spoiler(x, d)
    return unless d <= 21
    edge = 111 - ((d / 10.0)**2).round
    return unless x.between?(edge - 3, edge)
    put(x, 24, d, BLACK)
    put(x, 25, d, CARBON)
    put(x, 23, d, RUBY_RED) if x < edge
  end

  def exhausts
    [11, 17].each do |center|
      (-2..2).each do |u|
        (-2..2).each do |v|
          r = u * u + v * v
          next if r > 5
          chrome = v < 0 ? 0x718298 : SILVER
          (104..111).each { |x| put(x, 6 + v, center + u, r <= 2 ? BLACK : chrome) }
        end
      end
    end
  end

  def wheel(center)
    (-11..11).each do |u|
      (-11..11).each do |v|
        radius = Math.hypot(u, v)
        next if radius > 11.5
        angle = Math.atan2(u, v)
        (15..23).each do |d|
          next if radius > 11 && [15, 23].include?(d)
          color = if radius > 8.6
                    radius > 10.4 ? BLACK : 0x1d212b
                  elsif d < 23
                    u < -3 && v.abs <= 3 ? 0xffb414 : CARBON
                  else
                    rim(radius, angle)
                  end
          put(center + u, 11 + v, d, color) if color
        end
      end
    end
  end

  def rim(radius, angle)
    return SILVER if radius > 7.95
    return BLACK if radius < 1.3
    return SILVER if radius < 2.4
    # Fold each sector around its centre to draw a pair of diverging spokes.
    pitch = 2 * Math::PI / 5
    delta = ((angle + pitch / 2) % pitch - pitch / 2).abs
    distance = (delta * radius - (radius - 2) * 0.28).abs
    return 0xe7eef4 if distance < 0.36
    return 0x8795a7 if distance < 0.74
    nil
  end
end

STDOUT.binmode.write(Coupe.new.build)
