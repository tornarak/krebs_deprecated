defmodule Rekto.CppString do
  @moduledoc """
  Visual C++ [std::string](https://www.cplusplus.com/reference/string/string/).
  """

  defmodule Short do
    @moduledoc """
    Visual C++ [std::string](https://www.cplusplus.com/reference/string/string/)
    with a length under 16 characters. The string data is stored in an internal buffer.
    """

    use Rekto.Schema

    alias Rekto.CppString.Short

    sanity(:right_length)

    @type t :: %__MODULE__{
            string_data: [byte],
            length: 0..15,
            capacity: 15
          }

    schema do
      field(:string_data, {:byte, 16})
      field(:length, :u32, constraints: [non_null: true, range: {0, 15}])
      field(:capacity, :u32, constraints: [non_null: true, const: 15])
    end

    @impl Schema
    def custom_mask(%{length: len}) do
      String.duplicate(<<0xFF>>, len) <>
        String.duplicate(<<0x00>>, 16 - len) <>
        String.duplicate(<<0xFF>>, 8)
    end

    @impl Schema
    def custom_mask(%{}) do
      String.duplicate(<<0xFF>>, Rekto.Serialization.get_type_size!(__MODULE__))
    end

    @doc """
    A sanity check.

    Ensures that there are no premature null terminators.
    """
    @spec right_length(Rekto.CppString.Short.t()) :: :ok | {:error, <<_::64, _::_*8>>}
    def right_length(%{length: len} = short_str) do
      if short_str |> to_charlist |> Enum.all?(fn x -> x != 0 end) do
        :ok
      else
        {:error, "Null terminator prior to position #{len} (encoded length)"}
      end
    end

    defimpl Inspect do
      import Inspect.Algebra

      def inspect(%Rekto.CppString.Short{__meta__: meta} = str, _) do
        concat([
          "#Rekto.CppString.Short<",
          ~s|"#{to_string(str)}"|,
          " | ",
          "__meta__: #{inspect(meta)}",
          ">"
        ])
      end
    end

    defimpl List.Chars do
      @spec to_charlist(Rekto.CppString.Short.t()) :: charlist
      def to_charlist(%{} = str) do
        str |> Kernel.to_string() |> :erlang.binary_to_list()
      end
    end

    defimpl String.Chars do
      @spec to_string(%Short{:length => integer(), :string_data => binary()}) :: binary()
      def to_string(%{string_data: str_bin, length: len}) do
        str_bin |> binary_part(0, len) |> Kernel.to_string()
      end
    end
  end

  defmodule Long do
    @moduledoc """
    Visual C++ [std::string](https://www.cplusplus.com/reference/string/string/)
    with a length greater than or equal to 16 characters. The string data is stored
    on the heap, and the `std::string` itself contains a pointer to this data.
    """

    use Rekto.Schema

    alias Rekto.CppString.Long

    @alloc_sizes [
      0x1F,
      0x2F,
      0x46,
      0x69,
      0x9D,
      0xEB,
      0x160,
      0x210,
      0x318,
      0x4A4,
      0x6F6,
      0xA71,
      0xFA9,
      0x17A4,
      0x2362,
      0x34FF,
      0x4F6B,
      0x770D,
      0xB280,
      0x10BAC,
      0x1916E,
      0x25A11,
      0x38706,
      0x54A75,
      0x7EF9C,
      0xBE756,
      0x11DAED
    ]

    sanity(:valid_capacity)
    transform(:buffer_length)

    schema do
      # Rekto.Placeholder is a special type for pointers whose types are dynamically
      # decided (more on that later). Attempting to preload one will raise an exception.
      # The default type for a pointer is :u32.
      points_to(:string_buffer, Rekto.Placeholder)
      field(:length, :u32, offset: 16, constraints: [range: {16, List.last(@alloc_sizes) - 1}])
      field(:capacity, :u32, constraints: [in: @alloc_sizes])
    end

    @doc """
    A transformation.

    Changes the buffer association into an array of `{:byte, length}`.
    """
    def buffer_length(
          %Long{length: len, string_buffer: %Rekto.Association.NotLoaded{} = buf_assoc} = str
        ) do
      # Update the `string_buffer` association to be the correct length
      %Long{str | string_buffer: %Rekto.Association.NotLoaded{buf_assoc | type: {:byte, len}}}
    end

    @doc """
    Gets the `:capacity` value for a string of the given length.

    Returns nil if `len` is greater than or equal to `0x11DAED`.
    """
    @spec get_capacity(pos_integer) :: pos_integer | nil
    def get_capacity(len) do
      Enum.find(@alloc_sizes, nil, fn cap -> cap > len end)
    end

    @doc """
    A sanity check.

    Ensures that the capacity is valid (greater than or equal to the length).
    """
    def valid_capacity(%Long{length: len, capacity: cap}) do
      if cap == get_capacity(len) do
        :ok
      else
        {:error, "Capacity not in valid capacity list"}
      end
    end

    defimpl List.Chars do
      def to_charlist(%Long{} = long_str) do
        long_str |> to_string() |> :erlang.binary_to_list()
      end
    end

    defimpl String.Chars do
      def to_string(%Long{string_buffer: %Rekto.Association.Primitive{value: str_buf}}) do
        str_buf
      end
    end
  end

  use Rekto.Schema

  alias Rekto.CppString

  transform(:determine_type)

  schema do
    field(:unk, {:byte, 16})
    field(:length, :u32, offset: 16, constraints: [range: {0, 1_000_000}])
    field(:capacity, :u32, constraints: [range: {15, 1_000_000}])
  end

  @doc """
  A transformation.

  Converts the string to a `Rekto.CppString.Short` if its length is less than 16.
  Otherwise, converts it to a `Rekto.CppString.Long`.
  """
  @spec determine_type(%CppString{}) :: Short.t() | Long.t()
  def determine_type(%CppString{length: len} = str) do
    str_result =
      if len < 16 do
        str
        |> CppString.to_binary()
        |> Short.from_binary(str.__meta__)
      else
        str
        |> CppString.to_binary()
        |> Long.from_binary(str.__meta__)
      end

    with {:ok, str} <- str_result do
      str
    end
  end
end
