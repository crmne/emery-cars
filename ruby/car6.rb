# Cross sections run from the centreline out to the driver's side.
# Each profile is a set of stations along one axis, joined by straight lines.
class Coupe
  LENGTH = 112
  HEIGHT = 38
  WIDTH = 52
  AXLES = [22, 88].freeze
  CARBON = 0x141923
  SHADOW = 0x080c14
  TRIM = 0x343e4c
  SEAM = 0x700d1c
  RED = 0xe51624
  LIGHT = 0xff3940

  def initialize
    @grid = Array.new(LENGTH * HEIGHT * WIDTH, 0)
  end

  def build
    LENGTH.times do |x|
      dx = AXLES.map { |axle| (x - axle).abs }.min
      width = profile(x, 0 => 16, 5 => 21, 14 => 23, 23 => 23.6, 43 => 21.6,
                         59 => 21, 80 => 24, 93 => 24, 105 => 22.6, 111 => 18)
      deck = profile(x, 0 => 13, 6 => 16, 19 => 19, 34 => 21, 54 => 21,
                        75 => 22, 94 => 23, 104 => 22, 111 => 23)
      shoulder = profile(x, 0 => 12, 6 => 16, 13 => 22, 19 => 25, 25 => 25,
                            35 => 22, 55 => 21, 66 => 22, 82 => 26, 91 => 26,
                            101 => 23, 111 => 21)
      25.times do |d|
        body(x, d, dx, width, deck, shoulder)
        canopy(x, d)
        wheel(x, d, dx) if dx <= 11 && d >= 15
      end
    end
    AXLES.each do |x|
      (9..13).each { |y| put(x, y, 14, CARBON) }
    end
    mirrors
    exhausts
    spoiler
    @grid.pack('V*')
  end

  private

  def put(x, y, d, colour)
    row = y * WIDTH + WIDTH / 2
    @grid[(row + d) * LENGTH + x] = colour
    @grid[(row - 1 - d) * LENGTH + x] = colour
  end

  def profile(t, points)
    a, first = points.first
    return first if t <= a

    points.each do |b, last|
      return first + (last - first) * (t - a).fdiv(b - a) if t <= b

      a, first = b, last
    end
    first
  end

  def body(x, d, dx, width, deck, shoulder)
    nose = (d / 10.0)**2 + 0.6
    tail = 110 - ([d - 17, 0].max / 3.0)**2
    ridge = width - 5
    top = profile(d, 0 => deck, 10 => deck - 0.6, ridge => shoulder,
                     width - 2 => shoulder - 0.6, width => shoulder - 3).round

    if d >= 14 && d <= width.round && dx <= 13
      top = [top, 11 + Math.sqrt(196 - dx * dx).round].max
    end

    (3..top).each do |y|
      radius = Math.hypot(dx, [y - 11, 0].max)
      next if d >= 14 && radius < 12.6

      edge = width + profile(y, 3 => 0, 5 => 0, 7 => -1.6, 14 => -1, 19 => 0, 26 => 0)
      edge += 0.7 if radius < 14
      next if d > edge.round
      next if x < nose + (y == 3 ? -1 : (y - 11).abs * 0.13)
      next if x > tail + (y >= 21 ? 1 : 0) - [10 - y, 0].max * 0.47

      colour = paint(x, y, d, top, ridge, radius)
      colour = front(x, y, d, top, colour) if x <= 13
      colour = rear(x, y, d, colour) if x >= 101
      put(x, y, d, colour)
    end
  end

  def paint(x, y, d, top, ridge, radius)
    return CARBON if y == 3
    return SEAM if d >= 14 && radius < 13.2 && y < top
    return LIGHT if d >= 19 && radius < 14
    return flank(x, y) if d >= 17 && x.between?(36, 75) && y < top

    if y == top
      # Inset bonnet with a pair of tapered heat extractors.
      if x.between?(9, 29)
        cut = 8 + (x - 9) * 0.25
        return SEAM if d == cut.round
        if x.between?(15, 23) && d.between?(4 + (x - 15) / 3, cut - 2)
          return x % 3 == 0 ? TRIM : SHADOW
        end
      end
      return 0xff4340 if x.between?(11, 28) && d == 2 + (x - 11) / 6
      return LIGHT if (d - ridge).abs < 1
      return 0xc21021 if d.between?(10, ridge - 3)

      return 0xf7222d
    end
    case y
    when 4..6 then 0x900e21
    when 7..12 then 0xbb0d1d
    when 13..17 then 0xd9101e
    when 19 then LIGHT
    else RED
    end
  end

  def flank(x, y)
    # The crease along the door sweeps up into the radiator inlet.
    inlet = 60 + (y - 8) * 1.3
    if y.between?(7, 18) && x >= inlet && x <= 74
      return 0x920d19 if x < inlet + 1

      return x == 73 || (x % 4 == 0 && x > inlet + 2) ? TRIM : SHADOW
    end
    return SEAM if x == 38 + (19 - y) / 6 || x == 61 + (y - 8) / 2 || (y == 6 && x.between?(40, 60))
    return CARBON if y == 18 && x.between?(59, 63)
    return LIGHT if y == 19 || y == 5
    return 0x870d1d if y < 7
    return 0xb00d20 if y < 9 + (x - 38) * 0.19

    y < 16 ? 0xd30f21 : RED
  end

  def front(x, y, d, top, base)
    if y.between?(6, 11) && x < 8
      if d <= 12 - (y - 6) * 0.55 || d.between?(14, 19)
        return TRIM if d >= 14 && y % 3 == 1
        return 0x242932 if d < 10 && (d + y).even?

        return SHADOW
      end
    end
    if d.between?(12, 20) && y >= 13
      sweep = x - (d - 12) * 0.65
      if sweep.between?(1, 6) && (y >= top - 1 || x <= 6)
        return 0xff951c if d == 20
        return 0xf1ffff if sweep < 3 || d == 19
        return 0x9fd9f8 if sweep >= 5

        return CARBON
      end
    end
    base
  end

  def rear(x, y, d, base)
    return CARBON if y >= 22 && x >= 110 - ([d - 17, 0].max / 3.0)**2

    if y.between?(14, 20) && x >= 105 && d <= 20
      ring = Math.hypot((d - 13).abs - 4, y - 17)
      return 0xff7361 if ring.between?(1.9, 2.5)
      return 0xff3735 if ring.between?(1.5, 2.85)
      return 0x940f24 if ring < 1.5

      return CARBON
    end
    if y <= 10 && x >= 103
      return d % 4 == 2 && y < 7 ? TRIM : SHADOW
    end

    base
  end

  def canopy(x, d)
    return unless x.between?(28, 95) && d <= 19

    crown = profile(x, 28 => 20, 46 => 33, 52 => 35, 65 => 35, 72 => 33, 95 => 22)
    span = profile(x, 28 => 19, 54 => 18, 72 => 18, 95 => 16)
    roof = (crown - 2.0 * (d / 16.0)**4).round
    (21..roof).each do |y|
      edge = span - (y - 21) * 0.32
      next if d > edge.round

      frame = d >= edge - 2.0
      glass = if frame
                y >= 22 + [0, (x - 58) / 7].max && y <= 32 &&
                  x >= 35 + (y - 22) * 1.6 && x <= 81 - (y - 22) * 1.25
              else
                (x <= 47 || x >= 71) && d < edge - 2.8
              end
      colour = if glass
                 glazing(x, y, d, frame)
               elsif d >= edge - 1 || y == 35
                 LIGHT
               else
                 RED
               end
      put(x, y, d, colour)
    end
  end

  def glazing(x, y, d, side)
    if side
      return SHADOW if x.between?(65, 66) || y == 22 || y == 32
      return 0x304962 if (x + y).between?(78, 82)

      return y < 26 ? 0x101d30 : 0x20344b
    end
    return x % 4 == 0 ? TRIM : CARBON if x >= 75
    return CARBON if x <= 30 || x == 47
    return 0x52728c if (x + d).between?(51, 53)

    y < 26 ? 0x172b42 : 0x304962
  end

  def mirrors
    (18..23).each { |d| put(39, 23, d, CARBON) }
    (22..25).each do |d|
      (38..41).each do |x|
        put(x, 24, d, x == 41 ? 0x94adc2 : RED)
        put(x, 25, d, LIGHT) unless d == 25 || x == 41
      end
    end
  end

  def exhausts
    (103..110).each do |x|
      (11..17).each do |d|
        (5..11).each do |y|
          r = Math.hypot(d - 14, y - 8)
          next if r > 3.2

          metal = y > 8 ? 0xd5dee6 : 0x788494
          put(x, y, d, r < 2.2 ? SHADOW : metal)
        end
      end
    end
  end

  def spoiler
    (0..21).each do |d|
      x = 111 - ((d / 14.0)**2).round
      (22..25).each { |y| put(x - 2, y, d, CARBON) } if d.between?(12, 13)
      (x - 3..x).each do |lip|
        put(lip, 26, d, lip == x ? LIGHT : CARBON)
        put(lip, 25, d, RED) if d >= 20
      end
    end
  end

  def wheel(x, d, dx)
    (0..22).each do |y|
      dy = y - 11
      r = Math.hypot(dx, dy)
      next if r > 11.55

      colour = if r > 10.5
                 0x11131b
               elsif r > 8.6 || d < 22
                 0x222632
               elsif r > 7.7
                 0xdbe3e9
               else
                 alloy(x, dy, r)
               end
      put(x, y, d, colour)
    end
  end

  def alloy(x, dy, r)
    return CARBON if r < 1
    return 0xa2adba if r <= 2

    dx = x - AXLES.min_by { |a| (a - x).abs }
    angle = Math.atan2(dx, dy)
    spoke = Math.cos(5 * angle)
    return 0xf7fbff if spoke > 0.8
    return 0x8594a8 if spoke > 0.49
    return RED if dx.between?(5, 6) && dy.abs <= 2

    r < 6.5 ? TRIM : SHADOW
  end
end

STDOUT.binmode.write(Coupe.new.build)
