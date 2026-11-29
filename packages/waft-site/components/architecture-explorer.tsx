import Link from 'next/link';
import { ArrowUpRight, Box, Cpu, ExternalLink, Layers, Sparkles } from 'lucide-react';

interface CrateLink {
  name: string;
  href?: string;
}

interface LayerSpec {
  step: string;
  label: string;
  title: string;
  docsHref: string;
  docsLabel: string;
  icon: 'kits' | 'engine' | 'embedder' | 'gpu';
  crates: CrateLink[];
}

const LAYERS: LayerSpec[] = [
  {
    step: '01',
    label: 'KITS',
    title: 'Design System Kits',
    docsHref: '/docs/kits',
    docsLabel: 'UI kits guide',
    icon: 'kits',
    crates: [
      { name: 'waft-winui', href: 'https://docs.rs/waft-winui/latest/waft_winui/' },
      { name: 'waft-cupertino', href: 'https://docs.rs/waft-cupertino/latest/waft_cupertino/' },
      { name: 'waft-material', href: 'https://docs.rs/waft-material/latest/waft_material/' },
      { name: 'waft-markdown', href: 'https://docs.rs/waft-markdown/latest/waft_markdown/' },
    ],
  },
  {
    step: '02',
    label: 'ENGINE',
    title: 'Widget & Layout',
    docsHref: '/docs/architecture',
    docsLabel: 'Architecture guide',
    icon: 'engine',
    crates: [
      { name: 'waft-widgets', href: 'https://docs.rs/waft-widgets/latest/waft_widgets/' },
      { name: 'waft-rendering', href: 'https://docs.rs/waft-rendering/latest/waft_rendering/' },
      { name: 'waft-gestures', href: 'https://docs.rs/waft-gestures/latest/waft_gestures/' },
      { name: 'waft-foundation', href: 'https://docs.rs/waft-foundation/latest/waft_foundation/' },
    ],
  },
  {
    step: '03',
    label: 'BOUNDARY',
    title: 'Embedding',
    docsHref: '/docs/embedder',
    docsLabel: 'Embedder guide',
    icon: 'embedder',
    crates: [
      { name: 'waft-embedder', href: 'https://docs.rs/waft-embedder/latest/waft_embedder/' },
      { name: 'waft-shell', href: 'https://docs.rs/waft-shell/latest/waft_shell/' },
      { name: 'waft-test', href: 'https://docs.rs/waft-test/latest/waft_test/' },
    ],
  },
  {
    step: '04',
    label: 'GPU & HOSTS',
    title: 'GPU Compositor',
    docsHref: '/docs/reference',
    docsLabel: 'All crates',
    icon: 'gpu',
    crates: [
      { name: 'macOS / iOS (Metal)' },
      { name: 'Windows (DX12)' },
      { name: 'Linux / Android (Vulkan)' },
      { name: 'Web / WASI (WebGPU)' },
    ],
  },
];

function LayerIcon({ kind }: { kind: LayerSpec['icon'] }) {
  if (kind === 'kits') return <Sparkles className="size-4" />;
  if (kind === 'engine') return <Layers className="size-4" />;
  if (kind === 'embedder') return <Box className="size-4" />;
  return <Cpu className="size-4" />;
}

export function ArchitectureExplorer() {
  return (
    <section className="px-4 py-16 sm:px-6 sm:py-20">
      <div className="mx-auto max-w-[1160px]">
        <h2
          className="text-[32px] leading-[1.08] font-semibold tracking-[-0.03em] sm:text-[42px]"
          style={{ color: 'var(--site-ink)' }}
        >
          Ordinary Cargo crates.
          <br />
          Clean trait boundary.
        </h2>

        {/* Full-width 4-layer stack map — every layer visible at once, zero code walls */}
        <div className="mt-10 flex flex-col gap-3">
          {LAYERS.map((layer) => (
            <div
              key={layer.step}
              className="grid grid-cols-1 items-center gap-4 rounded-2xl border px-4 py-4 sm:px-5 lg:grid-cols-[minmax(220px,300px)_minmax(0,1fr)_auto] lg:gap-x-8 lg:py-4"
              style={{
                background: 'var(--site-card)',
                borderColor: 'var(--site-hairline-strong)',
              }}
            >
              <div className="flex items-center gap-3">
                <span
                  className="inline-flex size-9 shrink-0 items-center justify-center rounded-xl"
                  style={{
                    background: 'var(--site-accent-soft)',
                    color: 'var(--site-accent)',
                  }}
                >
                  <LayerIcon kind={layer.icon} />
                </span>
                <div className="min-w-0">
                  <div className="flex items-center gap-2 font-mono text-[11px] font-semibold tracking-[0.06em]">
                    <span style={{ color: 'var(--site-accent)' }}>{layer.step}</span>
                    <span style={{ color: 'var(--site-subtle)' }}>{layer.label}</span>
                  </div>
                  <h3
                    className="text-[16px] leading-snug font-semibold tracking-[-0.015em]"
                    style={{ color: 'var(--site-ink)' }}
                  >
                    {layer.title}
                  </h3>
                </div>
              </div>

              <div className="flex flex-wrap gap-2">
                {layer.crates.map((crate) =>
                  crate.href ? (
                    <a
                      key={crate.name}
                      href={crate.href}
                      target="_blank"
                      rel="noreferrer"
                      className="inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 font-mono text-[12px] font-medium transition hover:border-stone-400"
                      style={{
                        background: 'var(--site-surface)',
                        borderColor: 'var(--site-hairline-strong)',
                        color: 'var(--site-ink)',
                      }}
                    >
                      <span>{crate.name}</span>
                      <ExternalLink className="size-3" style={{ color: 'var(--site-subtle)' }} />
                    </a>
                  ) : (
                    <span
                      key={crate.name}
                      className="inline-flex items-center rounded-lg border px-3 py-1.5 font-mono text-[12px]"
                      style={{
                        background: 'var(--site-surface)',
                        borderColor: 'var(--site-hairline)',
                        color: 'var(--site-muted)',
                      }}
                    >
                      {crate.name}
                    </span>
                  ),
                )}
              </div>

              <Link
                href={layer.docsHref}
                className="inline-flex items-center gap-1 justify-self-start text-[13px] font-medium transition hover:opacity-75 lg:justify-self-end"
                style={{ color: 'var(--site-accent)' }}
              >
                {layer.docsLabel}
                <ArrowUpRight className="size-3.5" />
              </Link>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
