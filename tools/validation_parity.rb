require "logger"
require "json"
require "active_support/core_ext/object/inclusion"

reference_lib = ENV["ACTIVE_MODEL_REFERENCE_LIB"]
$LOAD_PATH.unshift(reference_lib) if reference_lib && !reference_lib.empty?
require "active_model"

class ValidationParityRecord
  include ActiveModel::Model

  attr_accessor :presence_field, :absence_field, :accepted_field, :format_field,
    :included_field, :excluded_field, :length_field, :number_field,
    :email_field, :email_field_confirmation, :format_without_field,
    :inclusion_range_field, :exclusion_range_field, :length_max_field,
    :number_string_field, :integer_string_field, :comparison_field,
    :number_greater_than_field, :number_equal_to_field, :number_lte_field,
    :number_other_than_field, :number_range_field, :nil_allowed_field,
    :blank_allowed_field, :number_gte_field, :number_less_than_field,
    :number_even_field, :number_exclusive_range_field, :number_only_numeric_field,
    :length_exact_field, :length_range_field, :custom_presence_field,
    :custom_format_field, :custom_length_field, :when_field, :when_skipped_field,
    :unless_field, :unless_skipped_field, :dynamic_comparison_field,
    :comparison_floor, :dynamic_numericality_field, :number_floor

  validates :presence_field, presence: true
  validates :custom_presence_field, presence: { message: "must be supplied" }
  validates :absence_field, absence: true
  validates :accepted_field, acceptance: true
  validates :format_field, format: { with: /\A[a-z]+@[a-z]+\z/ }
  validates :custom_format_field, format: { with: /\A[a-z]+\z/, message: "must contain lowercase letters only" }
  validates :included_field, inclusion: { in: ["known"] }
  validates :excluded_field, exclusion: { in: ["root"] }
  validates :length_field, length: { minimum: 3 }
  validates :number_field, numericality: { odd: true }
  validates :email_field, confirmation: true
  validates :format_without_field, format: { without: /root/ }
  validates :inclusion_range_field, inclusion: { in: 1..10 }
  validates :exclusion_range_field, exclusion: { in: 1..10 }
  validates :length_max_field, length: { maximum: 5 }
  validates :length_exact_field, length: { is: 4 }
  validates :length_range_field, length: { in: 3..5 }
  validates :custom_length_field, length: { minimum: 3, too_short: "needs %{count} characters" }
  validates :number_string_field, numericality: true
  validates :integer_string_field, numericality: { only_integer: true }
  validates :comparison_field, comparison: { greater_than: 10 }
  validates :number_greater_than_field, numericality: { greater_than: 3 }
  validates :number_equal_to_field, numericality: { equal_to: 3 }
  validates :number_lte_field, numericality: { less_than_or_equal_to: 3 }
  validates :number_other_than_field, numericality: { other_than: 3 }
  validates :number_range_field, numericality: { in: 1..10 }
  validates :number_gte_field, numericality: { greater_than_or_equal_to: 3 }
  validates :number_less_than_field, numericality: { less_than: 3 }
  validates :number_even_field, numericality: { even: true }
  validates :number_exclusive_range_field, numericality: { in: 1...10 }
  validates :number_only_numeric_field, numericality: { only_numeric: true }
  validates :nil_allowed_field, presence: true, allow_nil: true
  validates :blank_allowed_field, presence: true, allow_blank: true
  validates :when_field, presence: true, if: :when_enabled?
  validates :when_skipped_field, presence: true, if: :when_skipped?
  validates :unless_field, presence: true, unless: :unless_skipped?
  validates :unless_skipped_field, presence: true, unless: :always_skip?
  validates :dynamic_comparison_field, comparison: { greater_than: :comparison_floor }
  validates :dynamic_numericality_field, numericality: { greater_than: :number_floor }

  def when_enabled? = true
  def when_skipped? = false
  def unless_skipped? = false
  def always_skip? = true
end

record = ValidationParityRecord.new(
  presence_field: "",
  absence_field: "present",
  accepted_field: false,
  format_field: "invalid",
  included_field: "unknown",
  excluded_field: "root",
  length_field: "ab",
  number_field: 2,
  email_field: "person@example.test",
  email_field_confirmation: "wrong@example.test",
  format_without_field: "root",
  inclusion_range_field: 11,
  exclusion_range_field: 5,
  length_max_field: "abcdef",
  number_string_field: "not-a-number",
  integer_string_field: "2.5",
  comparison_field: 10,
  number_greater_than_field: 3,
  number_equal_to_field: 4,
  number_lte_field: 4,
  number_other_than_field: 3,
  number_range_field: 11,
  nil_allowed_field: nil,
  blank_allowed_field: "",
  number_gte_field: 2,
  number_less_than_field: 3,
  number_even_field: 3,
  number_exclusive_range_field: 10,
  number_only_numeric_field: "3",
  length_exact_field: "abc",
  length_range_field: "abcdef",
  custom_presence_field: "",
  custom_format_field: "invalid",
  custom_length_field: "a",
  when_field: "",
  when_skipped_field: "",
  unless_field: "",
  unless_skipped_field: "",
  dynamic_comparison_field: 5,
  comparison_floor: 6,
  dynamic_numericality_field: 3,
  number_floor: 4
)
record.valid?
cases = record.errors.details.flat_map do |attribute, details|
  messages = record.errors.messages.fetch(attribute)
  details.each_with_index.map do |detail, index|
    {
      "attribute" => attribute.to_s,
      "kind" => detail.fetch(:error).to_s,
      "message" => messages.fetch(index)
    }
  end
end
class ContextParityRecord
  include ActiveModel::Model

  attr_accessor :context_field
  validates :context_field, presence: true, on: :publish
end

context_record = ContextParityRecord.new(context_field: "")
context_record.valid?(:publish)
context_details = context_record.errors.details.flat_map do |attribute, details|
  messages = context_record.errors.messages.fetch(attribute)
  details.each_with_index.map do |detail, index|
    {
      "attribute" => attribute.to_s,
      "kind" => detail.fetch(:error).to_s,
      "message" => messages.fetch(index)
    }
  end
end
cases.concat(context_details)
class StrictParityRecord
  include ActiveModel::Model

  attr_accessor :strict_field
  validates :strict_field, presence: { strict: true }
end

begin
  StrictParityRecord.new(strict_field: "").valid?
rescue ActiveModel::StrictValidationFailed => error
  strict_message = error.message.delete_prefix("Strict field ")
  cases << { "attribute" => "strict_field", "kind" => "blank", "message" => strict_message }
end
puts JSON.generate(cases.sort_by { |item| [item["attribute"], item["kind"], item["message"]] })
