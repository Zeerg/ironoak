# frozen_string_literal: true

=begin
  Multi-line Ruby documentation comment for Ironoak Ruby corpus fixture.
=end

require "json"
require_relative "helper"

module Ironoak
  module Demo
    VERSION = "1.0.0"

    class Pipeline < Base
      include Enumerable
      attr_reader :name, :steps

      def initialize(name:, steps: [], config: self.class.default_config)
        @name = name
        @steps = steps
        @config = config
      end

      def self.build(name)
        new(name: name)
      end

      # Ruby 3.0 endless methods
      def count = @steps.length
      def label(prefix) = "#{prefix}: #{@name}"

      def <<(step)
        @steps << step
        self
      end

      def each(&block)
        return enum_for(:each) unless block_given?

        @steps.each do |step|
          yield step if step
        end
      end

      def execute(input)
        result = {}
        options = {} if input.nil?
        words = %w[alpha beta gamma]
        syms = %i[ready running done]
        pattern = %r{^/(?<action>[a-z_]+)/(?<id>\d+)$}i
        alt = %r%/(.*)/%

        case input
        when pattern
          query = <<~SQL.strip
            SELECT id, name
            FROM pipelines
            WHERE name = '#{@name}' AND action = '#{$1}'
          SQL
          run_query(query)
        in { mode: :fast, limit: Integer => n }
          @steps.first(n).map { |s| s&.call(input) }
        else
          result = (input.match(/=\s*(\S+)/) ? :matched : :plain)
        end
      rescue StandardError => e
        warn "Pipeline failed: #{e.message}"
        nil
      ensure
        @last_run = Time.now
      end
    end
  end
end

__END__
Arbitrary trailing DATA section ignored by Ruby parser!
