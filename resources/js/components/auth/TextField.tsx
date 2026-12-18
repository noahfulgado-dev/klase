import { Eye, EyeOff } from 'lucide-react';
import { useId, useState } from 'react';
import type { InputHTMLAttributes } from 'react';

interface TextFieldProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'id' | 'className'> {
    label: string;
    error?: string;
    hint?: string;
}

export function TextField({ label, error, hint, type = 'text', ...props }: TextFieldProps) {
    const id = useId();
    const [visible, setVisible] = useState(false);
    const isPassword = type === 'password';
    const inputType = isPassword && visible ? 'text' : type;
    const errorId = `${id}-error`;
    const hintId = `${id}-hint`;

    return (
        <div>
            <label htmlFor={id} className="block text-[12.5px] font-medium text-ink-soft">
                {label}
            </label>
            <div className="relative mt-1.5">
                <input
                    id={id}
                    type={inputType}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={error ? errorId : hint ? hintId : undefined}
                    className={`h-11 w-full rounded-[6px] border bg-white px-3 text-[14px] text-ink placeholder:text-muted/60 transition-colors duration-150 focus:outline-none focus:ring-2 disabled:cursor-not-allowed disabled:bg-[#fafaf7] ${
                        error
                            ? 'border-[#c98177] focus:border-danger focus:ring-danger/15'
                            : 'border-line-strong focus:border-accent focus:ring-accent/15'
                    } ${isPassword ? 'pr-11' : ''}`}
                    {...props}
                />
                {isPassword ? (
                    <button
                        type="button"
                        onClick={() => setVisible((current) => !current)}
                        aria-label={visible ? 'Hide password' : 'Show password'}
                        className="absolute inset-y-0 right-0 flex w-10 items-center justify-center rounded-r-[6px] text-muted transition-colors duration-150 hover:text-ink"
                    >
                        {visible ? (
                            <EyeOff className="size-4" strokeWidth={1.75} />
                        ) : (
                            <Eye className="size-4" strokeWidth={1.75} />
                        )}
                    </button>
                ) : null}
            </div>
            {error ? (
                <p id={errorId} className="mt-1.5 text-[12.5px] leading-snug text-danger">
                    {error}
                </p>
            ) : hint ? (
                <p id={hintId} className="mt-1.5 text-[12px] leading-snug text-muted">
                    {hint}
                </p>
            ) : null}
        </div>
    );
}
