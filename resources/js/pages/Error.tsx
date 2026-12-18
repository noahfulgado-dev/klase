import { Head } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={`${error.status} — ${error.message}`} />

            <main className="flex min-h-screen flex-col items-center justify-center bg-paper px-6 text-center">
                <p className="font-mono text-[10.5px] uppercase tracking-[0.18em] text-accent">{error.status}</p>
                <h1 className="mt-4 font-display text-[32px] font-semibold tracking-[-0.035em] text-ink">
                    {error.message}
                </h1>
                <p className="mt-3 max-w-[40ch] text-[14px] leading-[1.7] text-muted">
                    The page you are looking for does not exist or has been moved.
                </p>
                <a
                    href="/"
                    className="mt-6 inline-flex h-10 items-center rounded-[6px] bg-accent px-5 text-[13.5px] font-medium text-white transition-colors duration-150 hover:bg-[#3d5f4c]"
                >
                    Back to home
                </a>
            </main>
        </>
    );
}
