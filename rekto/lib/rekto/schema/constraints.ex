defmodule Rekto.Schema.Constraints do
  @moduledoc """
  <span style = "color:#789922;">&gt;tfw you accidentally reinvent lisp</span>
  """

  @type valid_return :: true | false | :ok | :error | {:ok, any} | {:error, any}
  @type field_constraint ::
          :non_null
          | {:const, any}
          | {:not_const, any}
          | {:range, {number, number}}
          | {:func, (any -> valid_return)}
          | {:not, field_constraint}
          | {:and, {field_constraint, field_constraint}}
          | {:or, {field_constraint, field_constraint}}
          | {:xor, {field_constraint, field_constraint}}

  @doc """
  Returns `:ok` if the given value matches the constraint, and `{:error, reason}` otherwise.

  ## Examples

      iex> check_field_constraint(:non_null, 0)
      {:error, "Expected non-null value"}
      iex> check_field_constraint(:non_null, 1)
      :ok

      iex> check_field_constraint({:const, 20}, 20)
      :ok
      iex> check_field_constraint({:const, 20}, 21)
      {:error, "Expected 20, got 21"}

      iex> check_field_constraint({:not_const, 20}, 21)
      :ok
      iex> check_field_constraint({:not_const, 20}, 20)
      {:error, "Field must not have value 20"}

      iex> check_field_constraint({:in, [1, 2, 3]}, 2)
      :ok
      iex> check_field_constraint({:in, [1, 2, 3]}, 4)
      {:error, "4 not in [1, 2, 3]"}

      iex> check_field_constraint({:range, {20, 100}}, 20)
      :ok
      iex> check_field_constraint({:range, {20, 100}}, 60)
      :ok
      iex> check_field_constraint({:range, {20, 100}}, 100)
      :ok
      iex> check_field_constraint({:range, {20, 100}}, 101)
      {:error, "Expected value in range [20, 100]"}

      iex> check_field_constraint({:func, &String.printable?/1}, "Hello")
      :ok
      iex> check_field_constraint({:func, &String.printable?/1}, <<?H, ?e, 0, ?l, ?l, ?o>>)
      {:error,
       "Function call &String.printable?/1(<<72, 101, 0, 108, 108, 111>>) returned false"}

      iex> check_field_constraint({:not, {:const, 32}}, 20)
      :ok
      iex> check_field_constraint({:not, {:const, 32}}, 32)
      {:error, "Field must not meet constraint {:const, 32}"}

      iex> compound_expression = {
      ...>   {:range, {20, 40}},
      ...>   {:range, {30, 50}}
      ...> }
      {{:range, {20, 40}}, {:range, {30, 50}}}
      iex> check_field_constraint({:and, compound_expression}, 32)
      :ok
      iex> check_field_constraint({:and, compound_expression}, 50)
      {:error, "{:error, \\"Expected value in range [20, 40]\\"} && ok"}
      iex> check_field_constraint({:and, compound_expression}, 23)
      {:error, "ok && {:error, \\"Expected value in range [30, 50]\\"}"}
      iex> check_field_constraint({:or, compound_expression}, 23)
      :ok
      iex> check_field_constraint({:or, compound_expression}, 47)
      :ok
      iex> check_field_constraint({:or, compound_expression}, 60)
      {:error,
       "{:error, \\"Expected value in range [20, 40]\\"} || {:error, \\"Expected value in range [30, 50]\\"}"}
      iex> check_field_constraint({:xor, compound_expression}, 23)
      :ok
      iex> check_field_constraint({:xor, compound_expression}, 47)
      :ok
      iex> check_field_constraint({:xor, compound_expression}, 33)
      {:error, ":ok ^ :ok"}
      iex> check_field_constraint({:xor, compound_expression}, 60)
      {:error,
       "{:error, \\"Expected value in range [20, 40]\\"} ^ {:error, \\"Expected value in range [30, 50]\\"}"}

  """
  @spec check_field_constraint(field_constraint, any) :: :ok | {:error, any}
  def check_field_constraint(:non_null, 0), do: {:error, "Expected non-null value"}
  def check_field_constraint(:non_null, nil), do: {:error, "Expected non-null value"}
  def check_field_constraint(:non_null, _), do: :ok

  def check_field_constraint({:const, expected}, value) do
    case value do
      ^expected -> :ok
      _ -> {:error, "Expected #{inspect(expected)}, got #{inspect(value)}"}
    end
  end

  def check_field_constraint({:not_const, haram}, value) do
    case value do
      ^haram -> {:error, "Field must not have value #{inspect(haram)}"}
      _ -> :ok
    end
  end

  def check_field_constraint({:in, list}, value) when is_list(list) do
    if value in list do
      :ok
    else
      {:error, "#{inspect(value)} not in #{inspect(list)}"}
    end
  end

  def check_field_constraint({:not, subconst}, value) do
    case check_field_constraint(subconst, value) do
      :ok -> {:error, "Field must not meet constraint #{inspect(subconst)}"}
      {:error, _} -> :ok
      # Apparently this will never run - Thanks, Dialyzer!
      # Still finna keep it, because I'm retarded
      _ -> raise ArgumentError, "Constraint #{inspect(subconst)} does not return valid status"
    end
  end

  def check_field_constraint({:and, {sub0, sub1}}, value) do
    case {check_field_constraint(sub0, value), check_field_constraint(sub1, value)} do
      {:ok, :ok} -> :ok
      {:ok, sub1_fail} -> {:error, "ok && #{inspect(sub1_fail)}"}
      {sub0_fail, :ok} -> {:error, "#{inspect(sub0_fail)} && ok"}
      {sub0_fail, sub1_fail} -> {:error, "#{inspect(sub0_fail)} && #{inspect(sub1_fail)}"}
    end
  end

  def check_field_constraint({:or, {sub0, sub1}}, value) do
    case {check_field_constraint(sub0, value), check_field_constraint(sub1, value)} do
      {:ok, :ok} -> :ok
      {:ok, _} -> :ok
      {_, :ok} -> :ok
      {sub0_fail, sub1_fail} -> {:error, "#{inspect(sub0_fail)} || #{inspect(sub1_fail)}"}
    end
  end

  def check_field_constraint({:xor, {sub0, sub1}}, value) do
    case {check_field_constraint(sub0, value), check_field_constraint(sub1, value)} do
      {:ok, :ok} -> {:error, ":ok ^ :ok"}
      {:ok, _} -> :ok
      {_, :ok} -> :ok
      {sub0_fail, sub1_fail} -> {:error, "#{inspect(sub0_fail)} ^ #{inspect(sub1_fail)}"}
    end
  end

  def check_field_constraint({:range, {min, max}}, value) when min <= max do
    if value >= min and value <= max do
      :ok
    else
      {:error, "Expected value in range [#{inspect(min)}, #{inspect(max)}]"}
    end
  end

  def check_field_constraint({:range, {min, max}}, _),
    do: raise(ArgumentError, "min (#{min}) must be <= max (#{max})")

  def check_field_constraint({:func, fnc}, value) when is_function(fnc, 1) do
    call = fnc.(value)

    case call do
      true ->
        :ok

      :ok ->
        :ok

      {:ok, _ok_msg} ->
        :ok

      false ->
        {:error, "Function call #{inspect(fnc)}(#{inspect(value)}) returned false"}

      :error ->
        {:error, "Function call #{inspect(fnc)}(#{inspect(value)}) returned :error"}

      {:error, err_msg} ->
        {:error,
         "Function call #{inspect(fnc)}(#{inspect(value)}) returned error: #{inspect(err_msg)}"}

      _ ->
        raise ArgumentError,
              "Supplied function must return a boolean, :ok, :error, or {:ok | :error, message}"
    end
  end

  # def check_field_constraint(field_constraint, _),
  #   do:
  #     raise(
  #       ArgumentError,
  #       "Invalid constraint #{inspect(field_constraint)} not found (constraints are of the form {:field_constraint_name, true_args_or_fn})"
  #     )
end
