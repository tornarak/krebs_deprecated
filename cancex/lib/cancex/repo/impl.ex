defmodule Cancex.Repo.Impl do
  @moduledoc false

  alias Libkrebs.{Scanner, ScanMatch, ScanPattern}
  alias Rekto.Query
  alias Rekto.Schema.Helpers

  alias Libkrebs.Scanner

  require IEx

  @type offset :: non_neg_integer

  @dude_wtf "You're looking for... nothing. bruh"

  # Why isn't this in the standard library?

  @spec first_index!(list, any) :: offset
  defp first_index!(list, value) do
    first_index!(list, value, 0)
  end

  defp first_index!([first | rest], value, acc) do
    if first == value do
      acc
    else
      first_index!(rest, value, acc + 1)
    end
  end

  defp first_index!([], _, _), do: raise(ArgumentError, @dude_wtf)

  @spec last_index!(list, any) :: offset
  defp last_index!(list, value) do
    backwards_world =
      list
      |> Enum.reverse()
      |> first_index!(value)

    length(list) - backwards_world - 1
  end

  @doc """
  Auto-optimization: Remove any leading and trailing space.

  Smaller pattern = faster scan
  """
  @spec truncate_significant_bytes(binary, binary) :: {binary, binary, offset}
  def truncate_significant_bytes(as_bytes, mask) do
    mask_as_list = :erlang.binary_to_list(mask)
    first_needed = first_index!(mask_as_list, 0xFF)
    last_needed = last_index!(mask_as_list, 0xFF)
    len = last_needed - first_needed + 1

    {binary_part(as_bytes, first_needed, len), binary_part(mask, first_needed, len), first_needed}
  end

  @spec query_to_scan_pattern(Query.t()) :: {ScanPattern.t(), offset}
  def query_to_scan_pattern(%Query{schema: schema, where: where}) do
    {as_bytes, mask_bytes} = Helpers.to_masked_bytes(schema, where)

    {bytes, trunc_mask, offset} = truncate_significant_bytes(as_bytes, mask_bytes)

    mask =
      unless Enum.all?(:erlang.binary_to_list(trunc_mask), fn x -> x != 0 end) do
        trunc_mask
      else
        nil
      end

    {ScanPattern.new(bytes, mask), offset}
  end

  # Simple accumulator process
  def save_matches(acc \\ []) do
    receive do
      %ScanMatch{} = match -> save_matches([match | acc])
      {:done, _count} -> {:ok, acc}
      {:error, _err} = t -> t
    after
      20_000 ->
        acc
    end
  end

  def execute_query(%Query{} = query, opts \\ []) do
    # Task to accumulate the matches
    acc_task = Task.async(__MODULE__, :save_matches, [[]])
    %Task{pid: acc_pid} = acc_task

    {query_as_pattern, pattern_offset} = query_to_scan_pattern(query)
    Scanner.scan(query_as_pattern, acc_pid, opts)

    with {:ok, matches} <- Task.await(acc_task, 20_000) do
      matches
      |> Enum.map(fn %ScanMatch{addr: addr} ->
        addr - pattern_offset
      end)
    end
  end
end
