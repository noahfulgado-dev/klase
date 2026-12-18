import type { ReactNode } from 'react';

interface SectionHeadingProps {
    label: string;
    title: ReactNode;
    description?: ReactNode;
    className?: string;
    titleClassName?: string;
}

export function SectionHeading({
    label,
    title,
    description,
    className = '',
    titleClassName = '',
}: SectionHeadingProps) {
    return (
        <div className={`flex flex-col gap-6 lg:flex-row lg:items-end lg:justify-between lg:gap-16 ${className}`}>
            <div className="max-w-[38ch]">
                <p className="flex items-center gap-2.5 font-mono text-[10.5px] uppercase tracking-[0.18em] text-accent">
                    <span aria-hidden="true" className="h-px w-5 bg-accent/40" />
                    {label}
                </p>
                <h2
                    className={`mt-4 text-balance font-display text-[30px] font-semibold leading-[1.1] tracking-[-0.035em] sm:text-[36px] ${titleClassName}`}
                >
                    {title}
                </h2>
            </div>
            {description ? (
                <p className="max-w-[40ch] text-[14.5px] leading-[1.7] text-muted lg:pb-1">{description}</p>
            ) : null}
        </div>
    );
}
