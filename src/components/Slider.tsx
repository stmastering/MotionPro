import { useEffect, useRef, useState } from "react";

type SliderProps = {
  label: string;
  min: number;
  max: number;
  step: number;
  value: number;
  defaultValue?: number;
  suffix?: string;
  formatValue?: (value: number) => string;
  onChange: (value: number) => void;
};

/**
 * MotionPro adapter for RapidRAW's Slider interaction model.
 * Keeps MotionPro's controlled adjustment state while reusing the upstream
 * reset, fine-wheel and direct-value-edit affordances.
 */
export default function Slider({
  label,
  min,
  max,
  step,
  value,
  defaultValue = 0,
  suffix = "",
  formatValue,
  onChange,
}: SliderProps) {
  const [editing, setEditing] = useState(false);
  const [inputValue, setInputValue] = useState(String(value));
  const inputRef = useRef<HTMLInputElement>(null);
  const cancelBlurCommitRef = useRef(false);
  const decimalPlaces = Math.max(0, (String(step).split(".")[1] ?? "").length);
  const clamp = (next: number) => {
    const snapped = Math.round((next - min) / step) * step + min;
    return Number(Math.max(min, Math.min(max, snapped)).toFixed(decimalPlaces));
  };
  const display = (next: number) => formatValue ? formatValue(next) : `${next.toFixed(decimalPlaces)}${suffix}`;

  useEffect(() => {
    if (!editing) setInputValue(String(value));
  }, [value, editing]);

  useEffect(() => {
    if (editing) inputRef.current?.focus();
  }, [editing]);

  const reset = () => {
    if (value !== defaultValue) onChange(defaultValue);
    setEditing(false);
    setInputValue(String(defaultValue));
  };

  const commit = () => {
    const parsed = Number(inputValue.trim().replace(",", "."));
    if (inputValue.trim() === "" || !Number.isFinite(parsed)) {
      setInputValue(String(value));
    } else {
      onChange(clamp(parsed));
    }
    setEditing(false);
  };

  return (
    <div
      className="slider-control rapidraw-slider"
      onWheel={(event) => {
        if (!event.shiftKey || editing) return;
        event.preventDefault();
        const direction = -Math.sign(event.deltaY || event.deltaX);
        if (direction !== 0) onChange(clamp(value + direction * step));
      }}
    >
      <div className="slider-label">
        <button
          type="button"
          className="slider-name"
          onClick={reset}
          onDoubleClick={reset}
          title="Click to reset"
        >
          {label}
        </button>
        {editing ? (
          <input
            ref={inputRef}
            className="slider-value-input"
            type="text"
            inputMode="decimal"
            value={inputValue}
            aria-label={`${label} value`}
            onChange={(event) => {
              const next = event.target.value;
              if (/^[0-9.,+-]*$/.test(next)) setInputValue(next);
            }}
            onBlur={() => {
              if (cancelBlurCommitRef.current) {
                cancelBlurCommitRef.current = false;
                return;
              }
              commit();
            }}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                commit();
              } else if (event.key === "Escape") {
                event.preventDefault();
                cancelBlurCommitRef.current = true;
                setInputValue(String(value));
                setEditing(false);
                event.currentTarget.blur();
              } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
                event.preventDefault();
                const current = Number(inputValue.replace(",", "."));
                const base = Number.isFinite(current) ? current : value;
                const next = clamp(base + (event.key === "ArrowUp" ? step : -step));
                setInputValue(String(next));
                onChange(next);
              }
            }}
          />
        ) : (
          <button
            type="button"
            className="slider-value"
            onClick={() => {
              setInputValue(String(value));
              setEditing(true);
            }}
            onDoubleClick={reset}
            title="Click to enter a value; double-click to reset"
            aria-label={`${label}: ${display(value)}. Click to edit`}
          >
            {display(value)}
          </button>
        )}
      </div>
      <input
        className="slider-input"
        type="range"
        min={min}
        max={max}
        step={step}
        value={value}
        aria-label={label}
        onChange={(event) => onChange(Number(event.target.value))}
        onDoubleClick={reset}
      />
    </div>
  );
}
