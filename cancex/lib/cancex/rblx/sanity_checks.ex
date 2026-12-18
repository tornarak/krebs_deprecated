defmodule Cancex.Rblx.SanityChecks do
  alias Rekto.Schema.Helpers
  alias Libkrebs.Scanner

  defp map_to_errors(list, predicate, desc) do
    errs =
      Enum.map(list, fn {name, value} ->
        if predicate.(value) do
          :ok
        else
          {name, "not #{desc}"}
        end
      end)
      |> Enum.filter(fn
        :ok -> false
        _ -> true
      end)

    case errs do
      [] -> :ok
      err_list -> {:error, err_list}
    end
  end

  @spec module_before_heap(Rekto.Schema.schema_struct()) :: :ok | {:error, String.t()}
  def module_before_heap(%{} = struct) do
    # descending order
    exe_ptrs =
      struct
      |> Helpers.get_fields_with_opt(:in_module)
      |> Enum.map(fn {name, _, value} -> {name, value} end)
      |> Enum.sort_by(fn {_, value} -> value end, :desc)
      |> Enum.filter(fn {_, v} -> v != 0 end)

    # ascending order
    heap_ptrs =
      struct
      |> Helpers.get_fields_with_opt(:in_heap)
      |> Enum.map(fn {name, _, value} -> {name, value} end)
      |> Enum.sort_by(fn {_, value} -> value end, :asc)
      |> Enum.filter(fn {_, v} -> v != 0 end)

    case {exe_ptrs, heap_ptrs} do
      {[_ | _], [_ | _]} ->
        # You were wrong!
        # Heaps can be allocated before the main module is leaded!
        #        if biggest_exe <= smallest_heap do
        with :ok <- map_to_errors(heap_ptrs, &Scanner.in_memory?(&1, :heap), "in heap"),
             :ok <- map_to_errors(exe_ptrs, &Scanner.in_memory?(&1, :module), "in module") do
          :ok
        end

      #       else
      #           {:error,
      #            "largest executable pointer #{be_name} (#{Helpers.print_ptr(biggest_exe)}) > smallest heap pointer #{sh_name} (#{
      #              Helpers.print_ptr(smallest_heap)
      #            })"}
      #       end

      _ ->
        # One or both lists are empty
        :ok
    end
  end
end
