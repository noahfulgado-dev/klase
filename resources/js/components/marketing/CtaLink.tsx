import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

type Variant = 'primary' | 'secondary' | 'inverse';

const variants: Record<Variant, string> = {
    primary: 'bg-accent text-white hover:bg-[#3d5f4c] focus-visible:outline-accent',
    secondary: 'border border-line-strong bg-white text-ink hover:border-[#c4cabd] hover:bg-[#fcfcfa]',
    inverse: 'bg-white text-accent-deep hover:bg-[#eef2ec] focus-visible:outline-white',
};

interface CtaLinkProps {
    href: string;
    variant?: Variant;
    className?: string;
    children: ReactNode;
}

export function CtaLink({ href, variant = 'primary', className = '', children }: CtaLinkProps) {
    const classes = `inline-flex h-10 items-center justify-center gap-2 rounded-[6px] px-5 text-[13.5px] font-medium tracking-[-0.01em] transition-colors duration-150 ${variants[variant]} ${className}`;

    if (href.startsWith('/')) {
        return (
            <Link href={href} className={classes}>
                {children}
            </Link>
        );
    }

    return (
        <a href={href} className={classes}>
            {children}
        </a>
    );
}
