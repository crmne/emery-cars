# frozen_string_literal: true

# Draws the voxel cars with nothing but Ruby. Run bench.rb first, it leaves the
# output of every program in build/.
#
#   ruby draw.rb                               all 30 cars, in cars.png
#   ruby draw.rb build/emery1.bin emery1.png   one car, twice as large
require "zlib"

LENGTH, HEIGHT, WIDTH = 112, 38, 52 # x, y, z
PAPER = 0xf4f5f7
INK = 0x20242c

# A voxel is a stamp of 8 by 10 pixels: a top, a front and a side. Each pixel of
# the stamp is [across, down].
TOP = (0..7).flat_map { |a| a.between?(2, 5) ? [[a, 0], [a, 1], [a, 2]] : [[a, 1]] }
FRONT = (0..3).flat_map { |a| (0..4).map { |d| [a, d + 2 + a / 2] } }
SIDE = FRONT.map { |a, d| [7 - a, d] }

LETTERS = {
  "A" => %w[01110 10001 10001 11111 10001 10001 10001], "D" => %w[11110 10001 10001 10001 10001 10001 11110],
  "L" => %w[10000 10000 10000 10000 10000 10000 11111], "O" => %w[01110 10001 10001 10001 10001 10001 01110],
  "B" => %w[11110 10001 10001 11110 10001 10001 11110], "E" => %w[11111 10000 10000 11110 10000 10000 11111],
  "M" => %w[10001 11011 10101 10101 10001 10001 10001], "R" => %w[11110 10001 10001 11110 10100 10010 10001],
  "S" => %w[01111 10000 10000 01110 00001 00001 11110], "T" => %w[11111 00100 00100 00100 00100 00100 00100],
  "U" => %w[10001 10001 10001 10001 10001 10001 01110], "Y" => %w[10001 10001 01010 00100 00100 00100 00100]
}.freeze

class Picture
  attr_reader :width, :height

  def initialize(width, height)
    @width, @height = width, height
    @pixels = Array.new(width * height, PAPER)
  end

  def [](x, y) = @pixels[y * @width + x]
  def []=(x, y, color)
    @pixels[y * @width + x] = color
  end

  # Looks at the nose and the near side from above. The farthest voxels come first.
  def self.car(voxels)
    picture = new((LENGTH + WIDTH) * 4 + 4, (LENGTH + WIDTH) * 2 + HEIGHT * 5 + 4)
    (LENGTH - 1).downto(0) do |x|
      (WIDTH - 1).downto(0) do |z|
        HEIGHT.times do |y|
          at = (y * WIDTH + z) * LENGTH + x
          next if (color = voxels[at]).zero?

          left = (x + WIDTH - 1 - z) * 4
          top = (LENGTH + WIDTH - 2 - x - z) * 2 + (HEIGHT - 1 - y) * 5
          picture.stamp(TOP, left, top, color, 100) if y == HEIGHT - 1 || voxels[at + WIDTH * LENGTH].zero?
          picture.stamp(FRONT, left, top, color, 74) if x.zero? || voxels[at - 1].zero?
          picture.stamp(SIDE, left, top, color, 88) if z.zero? || voxels[at - LENGTH].zero?
        end
      end
    end
    picture
  end

  def stamp(shape, left, top, color, light)
    color = [16, 8, 0].sum { |bits| ((color >> bits & 255) * light / 100) << bits }
    shape.each { |across, down| self[left + across, top + down] = color }
  end

  def half
    small = Picture.new(@width / 2, @height / 2)
    small.height.times do |y|
      small.width.times do |x|
        four = [self[2 * x, 2 * y], self[2 * x + 1, 2 * y], self[2 * x, 2 * y + 1], self[2 * x + 1, 2 * y + 1]]
        small[x, y] = [16, 8, 0].sum { |bits| four.sum { |color| color >> bits & 255 } / 4 << bits }
      end
    end
    small
  end

  def paste(other, left, top)
    other.height.times { |y| other.width.times { |x| self[left + x, top + y] = other[x, y] } }
  end

  def write_word(word, left, top, size)
    word.each_char.with_index do |letter, i|
      LETTERS.fetch(letter).each_with_index do |row, y|
        row.each_char.with_index do |dot, x|
          next if dot == "0"

          size.times { |a| size.times { |b| self[left + (i * 6 + x) * size + a, top + y * size + b] = INK } }
        end
      end
    end
  end

  def save(path)
    rows = @pixels.each_slice(@width).map { |row| "\0".b + row.pack("N*").b.gsub(/\0(...)/mn, '\1') }
    chunk = ->(type, data) { [data.bytesize].pack("N") + type + data + [Zlib.crc32(type + data)].pack("N") }
    File.binwrite(path, "\x89PNG\r\n\x1a\n".b + chunk["IHDR", [@width, @height, 8, 2, 0, 0, 0].pack("NNC5")] +
                        chunk["IDAT", Zlib.deflate(rows.join, 9)] + chunk["IEND", "".b])
    puts "#{path}: #{@width} x #{@height}"
  end
end

def grid(path)
  abort("#{path} is missing. Run bench.rb first.") unless File.exist?(path)
  File.binread(path).unpack("V*")
end

if ARGV.size == 2
  Picture.car(grid(ARGV[0])).save(ARGV[1])
else
  Dir.chdir(__dir__)
  sheet = nil
  languages = %w[emery rust rattle blood ruby]
  languages.each_with_index do |language, row|
    6.times do |column|
      car = Picture.car(grid("build/#{language}#{column + 1}.bin")).half
      sheet ||= Picture.new(car.width * 6 + 40, (car.height + 20) * languages.size + 20)
      sheet.paste(car, 20 + column * car.width, 20 + row * (car.height + 20))
    end
    sheet.write_word(language.upcase, 24, 24 + row * (sheet.height - 20) / languages.size, 4)
  end
  sheet.save("cars.png")
end
