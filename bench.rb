# frozen_string_literal: true

# Builds the 18 programs, checks that each one still draws its car, times them
# in turns, and writes the times to build/times.csv. It needs Ruby 3.2 and Rust
# 1.94, or newer ones, and takes about a minute:
#
#   ruby bench.rb
#
# --emery    first make the Rust again from the .ey files, with your own Emery
# --publish  also write the times to cars.csv
require "digest"
require "etc"
require "fileutils"
require "rbconfig"

Dir.chdir(__dir__)

ROUNDS = 15
RUNS = { "emery" => 5, "rust" => 5 }.freeze # in each round, and 1 for everything else
FLAGS = %w[--edition 2024 -C opt-level=3 -C codegen-units=1 -A warnings].freeze
CLEAN = { "RUBYOPT" => nil, "RUBY_YJIT_ENABLE" => nil }.freeze

def run!(*command) = system(*command) || abort("This failed: #{command.join(" ")}")
def middle(list) = list.sort.then { |sorted| (sorted[(sorted.size - 1) / 2] + sorted[sorted.size / 2]) / 2.0 }

# Builds a program and returns the command that runs it.
def build(name, source)
  return [RbConfig.ruby, source] if source.end_with?(".rb")

  rust = source.sub(/\.ey\z/, ".rs")
  if source.end_with?(".ey") && ARGV.include?("--emery")
    made = "build/#{name}.rs"
    run!("emery", "emit", source, "-o", made)
    puts "#{name}: your Emery writes other Rust than #{rust}" unless File.binread(made) == File.binread(rust)
    rust = made
  end
  run!("rustc", *FLAGS, "--crate-name", name, rust, "-o", "build/#{name}")
  ["build/#{name}"]
end

# The time of a whole program in milliseconds, from its start to its end.
def time(command)
  start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  Process.wait(spawn(CLEAN, *command, out: File::NULL))
  abort("This failed: #{command.join(" ")}") unless $?.success?
  (Process.clock_gettime(Process::CLOCK_MONOTONIC) - start) * 1000
end

header, *lines = File.readlines("cars.csv", chomp: true)
columns = header.split(",")
cars = lines.map { |line| columns.zip(line.split(",")).to_h }

FileUtils.mkdir_p("build")
puts `rustc --version`, RUBY_DESCRIPTION, "#{Etc.nprocessors} threads,#{`uptime`[/ load.*/]}"
puts "Building"
commands = cars.to_h { |car| [car["car"], build(car["car"], car["program"])] }

other = cars.reject do |car|
  voxels = IO.popen([CLEAN, *commands[car["car"]]], "rb", &:read)
  File.binwrite("build/#{car["car"]}.bin", voxels)
  Digest::SHA256.hexdigest(voxels) == car["output_sha256"]
end
if other.empty?
  puts "All 18 programs draw the cars of cars.csv."
else
  puts "These programs draw another car than the one in cars.csv: #{other.map { |car| car["car"] }.join(", ")}"
end

if system(CLEAN, RbConfig.ruby, "--yjit", "-e", "", err: File::NULL)
  cars.each { |car| commands["#{car["car"]} yjit"] = [RbConfig.ruby, "--yjit", car["program"]] if car["language"] == "ruby" }
end
commands["empty ruby"] = [RbConfig.ruby, "-e", ""]

puts "Timing"
times = Hash.new { |all, name| all[name] = [] }
ROUNDS.times do |round|
  commands.to_a.rotate(round * 5).each do |name, command|
    RUNS.fetch(name[/\A[a-z]+/], 1).times { times[name] << time(command) }
  end
end

rows = commands.keys.map { |name| [name, *[middle(times[name]), times[name].min].map { |ms| ms.round(2) }, times[name].size] }
File.write("build/times.csv", [%w[program middle_ms fastest_ms runs], *rows].map { |row| row.join(",") }.join("\n") + "\n")

ms = rows.to_h { |name, time, *| [name, time] }
groups = { "Emery" => /\Aemery/, "Rust" => /\Arust/, "Ruby" => /\Aruby\d\z/, "Ruby with YJIT" => /yjit/, "Ruby, empty program" => /empty/ }
groups = groups.transform_values { |pattern| ms.filter_map { |name, time| time if name.match?(pattern) } }.reject { |_, list| list.empty? }
ruby = middle(groups["Ruby"])
puts "", "| | Middle time | Fastest car | Slowest car | Ruby takes |", "| --- | ---: | ---: | ---: | ---: |"
groups.each do |name, list|
  puts format("| %s | %.2f ms | %.2f ms | %.2f ms | %.1f times as long |", name, middle(list), *list.minmax, ruby / middle(list))
end
puts "", "Every program is in build/times.csv."

if ARGV.include?("--publish")
  cars.each { |car| car["time_ms"] = ms[car["car"]] }
  File.write("cars.csv", [header, *cars.map { |car| car.values.join(",") }].join("\n") + "\n")
  short = %w[Emery Rust Ruby].map { |name| middle(groups[name]).then { |time| time < 100 ? time.round(1) : time.round } }
  puts "The times are in cars.csv too. For the README:", "| Time of the whole program | #{short.map { |time| "#{time} ms" }.join(" | ")} |"
end
exit other.empty?
