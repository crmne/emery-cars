# frozen_string_literal: true

# Model one half, measuring s in blocks out from the centreline.
class Coupe
  LENGTH = 112
  HEIGHT = 38
  HALF = 26
  AXLES = [23, 87].freeze

  SCARLET = 0xed1826
  LIGHT = 0xff4040
  FIRE = 0xff2630
  RED = 0xcf0d20
  RUBY = 0xa0071b
  SHADE = 0x680c1b
  SEAM = 0x460f1a
  BLACK = 0x090d16
  CARBON = 0x191f2a
  EDGE = 0x36404d
  LED = 0xf3ffff
  ICE = 0x94eaff

  def initialize
    @cells = Array.new(LENGTH * HEIGHT * HALF * 2, 0)
  end

  def write(io)
    LENGTH.times do |x|
      body(x)
      cabin(x)
    end
    spoiler
    mirrors
    AXLES.each { |x| wheel(x) }
    io.binmode.write(@cells.pack('V*'))
  end

  private

  def put(x, y, s, color)
    centre = (y * HALF * 2 + HALF) * LENGTH + x
    @cells[centre + s * LENGTH] = @cells[centre - (s + 1) * LENGTH] = color
  end

  # Linear loft between design stations.
  def curve(t, *stations)
    stations.each_cons(2) do |(a, u), (b, v)|
      return u + (v - u) * (t - a).fdiv(b - a) if t <= b
    end
    stations.last.last
  end

  def body(x)
    width = curve(x, [0, 17], [5, 22], [15, 24], [27, 24], [42, 22],
                  [59, 22], [80, 25], [94, 25], [108, 23], [111, 18])
    deck = curve(x, [0, 13], [7, 15], [25, 19], [40, 21], [65, 22],
                 [86, 24], [103, 22], [111, 24])
    crest = curve(x, [0, 13], [9, 18], [17, 23], [23, 24], [30, 23],
                  [42, 21], [56, 21], [76, 24], [87, 26], [102, 24], [111, 25])
    dx = AXLES.map { |a| (x - a).abs }.min
    0.upto(width.round) do |s|
      inset = width - s
      rise = ((s - 10) / 8.0).clamp(0, 1)
      top = (deck + (crest - deck) * rise - [2 - inset, 0].max * 0.85).round
      front = ((s / 10.0)**2).round
      rear = 111 - ((s / 12.0)**2).round
      next unless x.between?(front, rear)

      4.upto(top) do |y|
        radius = Math.hypot(dx, y - 10.5)
        if s >= 14 && radius < 11.9
          put(x, y, s, BLACK) if s == 14 && y >= 9
          next
        end

        paint = side(x, y, inset, crest, radius)
        next unless paint
        paint = bonnet(x, s, inset, paint) if y == top
        paint = nose(x, y, s, top, x - front, paint) if x <= 14
        paint = tail(y, s, rear - x, paint) if x >= 100
        put(x, y, s, paint) if paint
      end
    end
  end

  def side(x, y, inset, crest, radius)
    if radius < 13.0 && inset < 3
      return y < 7 ? SHADE : FIRE
    end

    if x.between?(35, 75)
      return EDGE if y == 4
      return BLACK if y == 5
      sill = 6 + [x - 57, 0].max * 0.22
      return RUBY if y < sill
      return FIRE if y < sill + 1
      # Swept intake ahead of the rear haunch
      if x > 53 && y < 21 && y > sill
        lip = 53 + (y - 8) * 1.38
        back = 71 + (y - 12) * 0.27
        if x.between?(lip, back)
          return nil if inset < 1.4
          return x > back - 2 ? CARBON : BLACK
        end
        return FIRE if x.between?(lip - 2, lip)
      end
      if inset < 2 && y >= 8
        return SEAM if x == (38 + (y - 14)**2 * 0.045).round ||
                       x == (63 + (y - 18) * 0.82).round ||
                       (y == 8 && x.between?(40, 58))
        return SEAM if y == 18 && x.between?(58, 62)
        return LIGHT if y == 19 && x.between?(59, 62)
      end
    end
    return CARBON if y == 4
    return RUBY if y < 8
    return RED if y < crest - 6
    return FIRE if y >= crest - 3
    SCARLET
  end

  def bonnet(x, s, inset, paint)
    return paint if inset < 1
    return LIGHT if inset < 3 && x > 12
    if x.between?(9, 33)
      line = (7 + x * 0.21).round
      return RUBY if s == line
      return LIGHT if s == line + 1
      if x.between?(16, 25) && s.between?(4 + (x - 16) / 3, 8 + (x - 16) / 4)
        return x % 3 == 0 ? EDGE : BLACK
      end
    end
    return RUBY if x == 9 && s < 9
    return RED if s.between?(11, 14)
    SCARLET
  end

  def nose(x, y, s, top, d, paint)
    return d == 0 ? EDGE : BLACK if y == 4
    return nil if d == 0
    if d <= 3 && y.between?(6, 11)
      grille = s <= 12 - (y - 6) * 0.6
      duct = s.between?(15, 19) && y <= 10
      if grille || duct
        return nil if d == 1
        return EDGE if duct && y == 8
        return (y + s).even? ? BLACK : CARBON
      end
    end
    if s.between?(11, 20) && y >= top - 2
      rake = x - 4 - (s - 11) / 2
      return LED if rake.between?(0, 1) && s < 20 && y >= top - 1
      return ICE if rake == 3 && s.between?(13, 18) && y == top
      return BLACK if rake.between?(-1, 4)
      return 0xff952d if s == 20 && rake == 5
    end
    paint
  end

  def tail(y, s, d, paint)
    if y <= 6 && s < 20
      return EDGE if s % 4 == 1 && s < 11
      return nil if d < 2
      return BLACK
    end
    return nil if d == 0 && y <= 14 && !y.between?(6, 10)
    return nil if d == 0 && y <= 10 && !s.between?(11, 20)
    return nil if d == 0 && y.between?(15, 20) && s <= 21
    if d <= 2
      if y.between?(15, 20)
        return 0xff2135 if y == 19 && s < 10
        return 0xff6153 if [17, 19].include?(y) && s.between?(10, 20)
        return 0xee001c if s == 21 && y.between?(17, 19)
        return BLACK
      end
      if y <= 11
        pipe = Math.hypot((s - 15.5).abs - 2.5, y - 8)
        return BLACK if pipe < 1.4
        return y > 8 ? 0xd5dfe6 : 0x8492a1 if pipe <= 2.2
        return EDGE if s % 4 == 1 && s < 11 && y < 8
        return CARBON
      end
    end
    return SHADE if y == 21 && d == 0
    paint
  end

  def cabin(x)
    return unless x.between?(29, 100)
    roof = curve(x, [29, 19], [48, 34], [54, 36], [66, 36], [72, 35],
                 [80, 31], [100, 23])
    belt = (21 + [x - 57, 0].max * 0.13).round
    21.times do |s|
      height = roof - (s / 13.0)**3 * 2.8
      # Each cooling louvre stands one block proud of the engine cover.
      height += 1 if x.between?(76, 92) && x % 4 == 0 && s < 11
      19.upto(height.round) do |y|
        next if y < belt && x > 35
        edge = (20 - (y - 21) * 0.45).round
        next if s > edge
        color = glazing(x, y, s, edge, belt)
        put(x, y, s, color)
      end
    end
  end

  def glazing(x, y, s, edge, belt)
    if s >= edge - 1
      start = 35 + (y - 21) * 1.32
      finish = 80 - (y - 24) * 0.95
      return FIRE unless x.between?(start, finish) && y < 34
      return BLACK if y <= belt + 1 || y == 33 || x >= finish - 2 || x == 65
      return 0x182439 if x > 65
      return 0x425d76 if (x + y).between?(76, 80)
      return y > 28 ? 0x30465f : 0x1e3048
    end
    if x < 52
      return RED if s >= edge - 2
      return BLACK if x >= 50 || y <= 21 || s >= edge - 3
      return 0x5b7994 if (x - s * 0.3).between?(40, 42)
      return 0x4c6984 if (x - s * 0.3).between?(36, 40)
      return y >= 30 ? 0x39536f : 0x273b54
    end
    if x >= 71 && s < 12
      return CARBON if s == 11 || x < 74
      return x % 4 == 0 ? EDGE : BLACK
    end
    s > 10 ? LIGHT : FIRE
  end

  def spoiler
    22.times do |s|
      106.upto(110) do |x|
        if s < 19 && x <= 109
          put(x, 24, s, SCARLET)
          put(x, 25, s, RED)
        end
        put(x, 26, s, x < 109 ? CARBON : EDGE) if x >= 107
      end
    end
  end

  def mirrors
    40.upto(45) do |x|
      19.upto(25) do |s|
        put(x, 23, s, BLACK) if x == 43 && s <= 23
        next if s < 21 || (x == 40 && s != 23)
        put(x, 24, s, CARBON)
        put(x, 25, s, x == 45 ? 0x9abcce : SCARLET)
        put(x, 26, s, FIRE) if s.between?(22, 24) && x.between?(41, 44)
      end
    end
  end

  def wheel(axle)
    (-11..11).each do |dx|
      22.times do |y|
        dy = y - 10.5
        r = Math.hypot(dx, dy)
        next if r > 11
        15.upto(24) do |s|
          next if r > 10.45 && [15, 24].include?(s)
          color = wheel_face(dx, dy, r, s)
          put(axle + dx, y, s, color) if color
        end
      end
    end
  end

  def wheel_face(dx, dy, r, s)
    return (dx + dy.floor) % 4 == 0 ? CARBON : 0x262935 if r > 10.4
    return r > 9.5 ? 0x181923 : 0x0d1017 if r > 8.55
    return dy > 0 ? 0xdde8f2 : 0x91a1b3 if r >= 7.7
    return BLACK if s < 22
    return (r > 6 ? BLACK : 0x343b47) if s == 22
    return SCARLET if s == 23 && dx.between?(4, 6) && dy.abs < 4
    return r < 1 ? RED : CARBON if r < 2

    # Fold the wheel into five sectors and sweep the spokes back at the rim.
    angle = Math.atan2(dx, dy) - 0.05 * r
    sector = (angle * 5 / Math::PI + 1) % 2 - 1
    spoke = sector.abs * r
    return 0xe6edf3 if spoke < 1.16
    return 0x8394a5 if spoke < 1.95
    nil
  end
end

Coupe.new.write($stdout)
