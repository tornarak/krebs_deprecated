defmodule Cancex.HexDump do
  alias Rekto.Serialization

  @type dump_type :: Serialization.datatype() | :inference

  @infer ~w[u32 i32 f32 heap module]a

  @spec zip_with_offsets([binary], pos_integer) :: [{binary, pos_integer}]
  defp zip_with_offsets(bin_list, bin_size) do
    offset_list =
      0..(Enum.count(bin_list) - 1)
      |> Enum.map(&(&1 * bin_size))

    Enum.zip(bin_list, offset_list)
  end

  @spec bytes_to_str(String.t(), String.t()) :: String.t()
  defp bytes_to_str(bytes, sep \\ " ") when is_binary(bytes) do
    bytes
    |> :erlang.binary_to_list()
    |> Enum.map(&Integer.to_string(&1, 16))
    |> Enum.map(&String.pad_leading(&1, 2, "0"))
    |> Enum.join(sep)
  end

  # The most frustrating bug of my entire career so far
  # was in this function right here.
  #
  # I dumped a string which contained a carriage return.
  #
  # This set the cursor back to the beginning of the line
  # and overwrote half the dump.
  #
  # I just spent a solid fucking hour printing the same string
  # over and over again, wondering why half of it wouldn't display.
  @spec chars_to_str(binary, String.t()) :: String.t()
  defp chars_to_str(bytes, sep \\ "") when is_binary(bytes) do
    bytes
    |> :erlang.binary_to_list()
    |> Enum.map(&if &1 in 32..126, do: <<&1>>, else: ".")
    |> Enum.join(sep)
  end

  @spec pad_offset(non_neg_integer, pos_integer) :: String.t()
  defp pad_offset(offset, width) do
    offset
    |> Integer.to_string(16)
    |> String.pad_leading(width, "0")
  end

  @spec plausible_inference({Serialization.datatype(), any}) :: boolean
  defp plausible_inference({:i32, sint}) when is_integer(sint), do: abs(sint) in 1..10000
  defp plausible_inference({:u32, uint}) when is_integer(uint), do: uint in 1..10000

  defp plausible_inference({:f32, float}) when is_float(float) do
    f_abs = abs(float)

    f_abs >= 0.1 && f_abs <= 100_000.0
  end

  defp plausible_inference({:heap, addr}), do: Libkrebs.Scanner.in_memory?(addr, :heap)
  defp plausible_inference({:module, addr}), do: Libkrebs.Scanner.in_memory?(addr, :module)
  defp plausible_inference(_), do: true

  @spec infer_type(binary, Serialization.datatype()) :: {Serialization.datatype(), any}
  defp infer_type(bytes, :heap) do
    {:ok, addr} = Serialization.from_bytes(bytes, :u32)

    {:heap, addr}
  end

  defp infer_type(bytes, :module) do
    {:ok, addr} = Serialization.from_bytes(bytes, :u32)

    {:module, addr}
  end

  defp infer_type(bytes, type) do
    {
      type,
      with {:ok, type_v} <- Serialization.from_bytes(bytes, type) do
        type_v
      else
        _ ->
          :error
      end
    }
  end

  def print_dump(bytes_and_offset, base_addr, type \\ :inference)

  def print_dump({bytes, _} = t, base_addr, :inference) do
    b_size = byte_size(bytes)

    inference_values =
      for type <- @infer,
          type in [:module, :heap] or Serialization.get_type_size!(type) == b_size do
        infer_type(bytes, type)
      end
      |> Enum.filter(&plausible_inference/1)

    print_dump(t, base_addr, inference_values)
  end

  def print_dump({bytes, _} = t, base_addr, type) when is_atom(type) do
    type_value = [infer_type(bytes, type)]

    print_dump(t, base_addr, type_value)
  end

  def print_dump({bytes, offset}, base_addr, type_values) when is_list(type_values) do
    [
      IEx.color(:light_white, Rekto.Schema.Helpers.print_ptr(base_addr + offset)),
      "  ",
      IEx.color(:light_green, pad_offset(offset, 4)),
      "  ",
      IEx.color(:white, bytes_to_str(bytes)),
      "  ",
      IEx.color(:green, chars_to_str(bytes)),
      "\t",
      if type_values == [] do
        IEx.color(:light_black, "N/A")
      else
        IEx.color(:cyan, inspect(type_values))
      end
    ]
  end

  @spec hex_dump(Libkrebs.Scanner.addr(), pos_integer, 4 | 8) ::
          :"do not show this result in output"
  def hex_dump(addr, n_bytes, word_size \\ 4) when rem(n_bytes, 4) == 0 do
    {:ok, bytes} = Cancex.Repo.read_bytes(addr, n_bytes)

    bytes
    |> :erlang.binary_to_list()
    |> Enum.chunk_every(word_size)
    |> Enum.map(&:erlang.list_to_binary/1)
    |> zip_with_offsets(word_size)
    |> Enum.map(&print_dump(&1, addr))
    |> Enum.map(&IO.puts/1)

    :"do not show this result in output"
  end

  @spec type_dump(Libkrebs.Scanner.addr(), pos_integer, Serialization.datatype()) ::
          :"do not show this result in output"
  def type_dump(addr, n_bytes, type) do
    type_size = Serialization.get_type_size!(type)

    unless rem(n_bytes, type_size) == 0,
      do:
        raise(
          ArgumentError,
          "number of bytes must be a multiple of type size (#{type_size} does not fit evenly into #{
            n_bytes
          })"
        )

    {:ok, bytes} = Cancex.Repo.read_bytes(addr, n_bytes)

    bytes
    |> :erlang.binary_to_list()
    |> Enum.chunk_every(type_size)
    |> Enum.map(&:erlang.list_to_binary/1)
    |> zip_with_offsets(type_size)
    |> Enum.map(&print_dump(&1, addr, type))
    |> Enum.map(&IO.puts/1)

    :"do not show this result in output"
  end
end
