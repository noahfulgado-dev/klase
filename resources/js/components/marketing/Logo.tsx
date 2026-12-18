import { Link } from '@inertiajs/react';

export function Logo({ className = '' }: { className?: string }) {
    return (
        <Link href="/" aria-label="Klase — home" className={`inline-flex items-center gap-2.5 ${className}`}>
            <span className="font-display text-[19px] font-bold leading-none tracking-[-0.05em] text-ink">
                Klase<span className="text-accent">.</span>
            </span>
            <span className="hidden border-l border-line-strong pl-2.5 font-mono text-[9px] uppercase leading-none tracking-[0.16em] text-muted sm:inline">
                Academic records
            </span>
        </Link>
    );
}
