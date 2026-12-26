# The two body halves share a mould. Depth is measured out from the centre seam.
class Coupe
  LENGTH = 112
  HEIGHT = 38
  WIDTH = 52
  AXLES = [23, 87].freeze

  # Linear sections through the coachwork, with level ends.
  def self.profile(*points)
    lambda do |position|
      right = points.index { |x, _| x >= position }
      next points.last.last unless right
      next points.first.last if right.zero?

      x, a = points[right - 1]
      stop, b = points[right]
      a + (b - a) * (position - x).fdiv(stop - x)
    end
  end

  WIDTH_LINE = profile([0, 15], [5, 21], [13, 23], [23, 24], [41, 22],
                       [59, 22], [79, 24], [94, 24], [105, 23], [111, 18])
  DECK = profile([1, 13], [7, 15], [21, 18], [34, 20], [56, 20],
                 [78, 22], [98, 21], [106, 22], [110, 23])
  FENDER = profile([1, 13], [8, 19], [16, 24], [23, 25], [30, 24],
                   [40, 20], [54, 20], [67, 22], [80, 25], [88, 26],
                   [96, 25], [105, 22], [110, 23])
  WAIST = profile([4, 0], [6, 1], [10, 2], [17, 0], [21, 0], [26, 3])
  WINDSCREEN = profile([18, 26], [24, 33], [31, 44], [33, 49], [34, 54])
  FASTBACK = profile([18, 99], [22, 94], [28, 79], [32, 69], [34, 63])
  GLASS_WIDTH = profile([18, 21], [24, 19], [31, 16], [34, 13])

  LIP = 0xff5442
  RED = 0xec1926
  SHADE = 0xb70b20
  SEAM = 0x660c1a
  BLACK = 0x0c1018
  CARBON = 0x222836
  ICE = 0xe9ffff

  def build
    @cells = Array.new(LENGTH * HEIGHT * WIDTH, 0)
    LENGTH.times do |x|
      cabin(x)
      body(x)
      wheels(x)
    end
    mirrors
    @cells.pack('V*')
  end

  private

  def put(x, y, depth, color)
    row = y * WIDTH + WIDTH / 2
    @cells[(row + depth) * LENGTH + x] = color
    @cells[(row - depth - 1) * LENGTH + x] = color
  end

  def cabin(x)
    18.upto(34) do |y|
      width = GLASS_WIDTH[y].round
      0.upto(width) do |d|
        bow = (d / 9.0)**2
        front = x - (WINDSCREEN[y] + bow).round
        back = (FASTBACK[y] - bow).round - x
        next if front.negative? || back.negative?

        edge = width - d
        color = if y >= 33 || (y >= 31 && edge.zero?)
                  edge.zero? ? LIP : RED
                elsif edge <= 3 && (front < 3 || x > 96 - y)
                  edge.zero? ? RED : SHADE
                elsif edge < 2
                  side_window(x, y, front)
                elsif back < 3 && d >= 12
                  RED
                elsif y == 32
                  SHADE
                elsif back < front
                  y.even? && y < 28 ? CARBON : 0x162335
                else
                  case d + y * 2
                  when 55..58 then 0x456880
                  when 59..65 then 0x35546a
                  when 66.. then 0x25394f
                  else 0x1c3147
                  end
                end
        put(x, y, d, color)
      end
    end
  end

  def side_window(x, y, front)
    return RED if y == 32
    return BLACK if front == 3 || y >= 31 || y <= 21 || (62..63).cover?(x)
    return 0x182233 if x > 63

    case x + y
    when 71..74 then 0x39536b
    when 75..83 then 0x253a50
    else 0x152338
    end
  end

  def body(x)
    width = WIDTH_LINE[x].round
    axle = AXLES.map { |a| (x - a).abs }.min
    0.upto(width) do |d|
      blend = ((d - 9) / 10.0).clamp(0, 1)
      crown = DECK[x] + (FENDER[x] - DECK[x]) * blend
      top = (crown - [d - 20, 0].max * 0.55).round
      3.upto(top) do |y|
        radius = Math.hypot(axle, y - 11)
        next if d >= 14 && radius < 12.7

        color = if x <= 10
                  fascia(x, y, d, top)
                elsif x >= 102
                  rear(x, y, d, top)
                else
                  panel(x, y, d, top, width, radius)
                end
        put(x, y, d, color) if color
      end
    end
  end

  def panel(x, y, d, top, width, radius)
    return if y == 3 && !x.between?(35, 75)
    inset = radius < 14 ? 0 : WAIST[y].round
    inset += 2 if intake?(x, y) && x >= blade(y) + 2
    return if d > width - inset
    return deck(x, d, width) if y == top
    return BLACK if d < 14
    return y > 16 ? LIP : RED if radius < 14

    flank(x, y, top)
  end

  def deck(x, d, width)
    if x < 35
      # Twin heat extractors, flared toward the windscreen.
      if x.between?(14, 21) && d.between?(3, 6 + (x - 14) / 3)
        return x % 3 == 0 ? SHADE : BLACK
      end
      line = (8 + x * 0.21).round
      return SHADE if d == line
      return LIP if d == line + 1
      return CARBON if (20..28).cover?(x) && (16..18).cover?(d) && x % 3 != 2
    end
    return LIP if d == width - 2
    return SHADE if d == width
    return 0xff3432 if d >= 18

    RED
  end

  # Leading edge of the scoop ahead of the rear wheel.
  def blade(y)
    49 + (y - 6) * 1.65
  end

  def intake?(x, y)
    y.between?(7, 20) && x.between?(blade(y), 73)
  end

  def flank(x, y, top)
    return BLACK if y == 3
    return CARBON if y == 4
    return RED if y == 5
    return LIP if y == top - 1

    if (36..74).cover?(x)
      if intake?(x, y)
        return LIP if x < blade(y) + 1.5
        return x > 69 ? BLACK : CARBON
      end
      return SEAM if x == 38 + (20 - y) / 5 || x == 64 - (19 - y) / 3 || (y == 7 && x.between?(40, 59))
      return CARBON if y == 18 && x.between?(58, 62)
    end
    return 0x980b1c if y <= 9
    return SHADE if y <= 13
    return 0xff3432 if y >= 18

    RED
  end

  def fascia(x, y, d, top)
    nose = 1 + ((d / 9.0)**2).round
    return if x < nose - (y <= 5 ? 1 : 0)
    return if y >= 12 && d <= 10 && x == nose && y == top

    return y == 3 ? BLACK : CARBON if y <= 4
    return RED if y == 5
    if y >= top - 2 && d.between?(12, 20) && x.between?(d - 11, d - 4)
      return ICE if x == d - 9 || x == d - 8 || d == 19 && x >= 9
      return 0x94dff8 if x == d - 6 && d < 18

      return BLACK
    end
    if y.between?(6, 11)
      if d <= 13 - (y - 6) / 2
        return if x < nose + 2 && d % 6 != 0
        return d % 5 == 2 || y == 11 ? CARBON : BLACK
      end
      if d.between?(15, 19)
        return if x == nose
        return y.even? ? CARBON : BLACK
      end
    end
    return LIP if y == top && d >= 11

    y < 13 ? SHADE : RED
  end

  def rear(x, y, d, top)
    tail = 110 - ((d / 12.0)**2).round
    return diffuser(x, y, d, tail) if y <= 9
    return if x > tail + (y >= 22 ? 1 : 0)
    return y == top && x > tail ? LIP : RED if y >= 21

    if y.between?(13, 19) && d < 21
      ring = Math.hypot([(d - 9).abs, (d - 17).abs].min, y - 16)
      return 0xff9271 if ring.between?(2.1, 2.6)
      return 0xff182c if ring.between?(1.6, 3.2)
      return BLACK if x < tail

      return
    end

    y < 13 ? SHADE : RED
  end

  def diffuser(x, y, d, tail)
    if d <= 12
      return CARBON if d % 4 == 2 && x <= tail
      return BLACK if y >= 4 && x <= 107

      return
    end

    pipe = Math.hypot(d - 16, y - 7)
    return BLACK if pipe < 1.6 && x <= 109
    return y >= 7 ? 0xc3cfda : 0x798495 if pipe.between?(1.6, 2.5) && x <= 110
    return CARBON if y >= 4 && x <= [tail, 106 + (y - 4) / 2].min
  end

  # Work outward from the axle stub to the tire, liner and painted lip.
  def wheels(x)
    AXLES.each do |axle|
      dx = x - axle
      next if dx.abs > 13

      0.upto(24) do |y|
        dy = y - 11
        radius = Math.hypot(dx, dy)
        if radius <= 11.55
          put(x, y, 14, BLACK) if radius < 4
          15.upto(23) do |d|
            tread = (d == 17 || d == 21) ? BLACK : 0x20232b
            put(x, y, d, tread)
          end
          put(x, y, 24, wheel_face(dx, dy, radius))
        elsif radius <= 13.7 && y >= 6
          width = WIDTH_LINE[x].round
          14.upto(width - 1) { |d| put(x, y, d, BLACK) } if radius < 12.6
          if radius >= 12.6
            (width - 2).upto(width) { |d| put(x, y, d, y > 18 ? LIP : RED) }
          end
        end
      end
    end
  end

  def wheel_face(dx, dy, radius)
    case radius
    when 10.6.. then 0x151720
    when 9.5.. then 0x30313a
    when 8.6.. then BLACK
    when 7.7.. then 0xffdc98
    when 0..1 then 0x37303a
    when 1..2.3 then 0xda9141
    else
      angle = Math.atan2(dx, dy)
      spoke = Math.cos(5 * angle + radius * 0.10)
      return 0xffce73 if spoke > 0.87
      return 0xb97732 if spoke > 0.48
      return RED if dx > 4 && dy.abs <= 3

      radius > 6.8 ? BLACK : 0x323845
    end
  end

  def mirrors
    38.upto(42) do |x|
      18.upto(25) do |d|
        put(x, 22, d, BLACK) if d <= 23 && x.between?(39, 40)
        next if d < 21 || (x == 38 && d == 25)

        put(x, 23, d, CARBON)
        put(x, 24, d, x == 42 ? 0x91aec1 : RED)
        put(x, 25, d, LIP) if x.between?(39, 41) && d < 25
      end
    end
  end
end

STDOUT.binmode.write(Coupe.new.build)
