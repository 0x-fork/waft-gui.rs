import Link from 'next/link';
import { AppWindow, ArrowUpRight, ClipboardCopy, Film, Layers } from 'lucide-react';

type CapabilityId = 'media' | 'compositing' | 'windowing' | 'data';

interface Capability {
  id: CapabilityId;
  title: string;
  detail: string;
  types: string[];
}

const CAPABILITIES: Capability[] = [
  {
    id: 'media',
    title: 'Hardware media',
    detail:
      'Play and decode video, capture and record the camera, draw subtitle cues, and read a decoded frame.',
    types: ['Players', 'Cameras', 'VideoFrameReaders', 'Cue'],
  },
  {
    id: 'compositing',
    title: 'Zero-copy compositing',
    detail:
      'Put a hardware buffer on an overlay plane, or bind it as a GPU texture, without a CPU copy of the pixels.',
    types: ['Compositor', 'CompositionLayer', 'HardwareBuffer'],
  },
  {
    id: 'windowing',
    title: 'Desktop shell',
    detail: 'Open another window, set the menu bar and tray icon, pick a file, and post a notification.',
    types: ['WindowConfig', 'MenuBar', 'TrayIcons', 'FileDialogs', 'Notifications'],
  },
  {
    id: 'data',
    title: 'Clipboard, files, and HTTP',
    detail: 'Read and write the clipboard, accept an OS drop, stream an HTTP body, and read or write files.',
    types: ['Clipboard', 'DraggedItems', 'HttpClient', 'Files'],
  },
];

function Chip({ children }: { children: string }) {
  return (
    <span
      className="rounded-md border px-2 py-0.5 font-mono text-[11px]"
      style={{
        background: 'var(--site-card)',
        borderColor: 'var(--site-hairline-strong)',
        color: 'var(--site-ink)',
      }}
    >
      {children}
    </span>
  );
}

function SchematicHeader({ id }: { id: CapabilityId }) {
  const icon =
    id === 'media' ? (
      <Film className="size-3.5" />
    ) : id === 'compositing' ? (
      <Layers className="size-3.5" />
    ) : id === 'windowing' ? (
      <AppWindow className="size-3.5" />
    ) : (
      <ClipboardCopy className="size-3.5" />
    );
  const chips =
    id === 'media'
      ? 'AVPlayer / Media3 / WMF / WebCodecs'
      : id === 'compositing'
        ? 'IOSurface / AHardwareBuffer / dmabuf'
        : id === 'windowing'
          ? 'NSMenu / IFileDialog / ToastNotification'
          : 'NSPasteboard / NSURLSession / fetch';

  return (
    <div
      className="flex flex-wrap items-center gap-2 rounded-xl border px-3.5 py-3"
      style={{
        background: 'var(--site-surface)',
        borderColor: 'var(--site-hairline)',
      }}
    >
      <span
        className="inline-flex size-7 shrink-0 items-center justify-center rounded-lg"
        style={{ background: 'var(--site-accent-soft)', color: 'var(--site-accent)' }}
      >
        {icon}
      </span>
      <Chip>{chips}</Chip>
    </div>
  );
}

export function RichInterfaces() {
  return (
    <section
      className="border-b px-4 py-16 sm:px-6 sm:py-20"
      style={{
        background: 'var(--site-bg)',
        borderColor: 'var(--site-hairline)',
      }}
    >
      <div className="mx-auto max-w-[1160px]">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <h2
            className="text-[32px] leading-[1.08] font-semibold tracking-[-0.03em] sm:text-[42px]"
            style={{ color: 'var(--site-ink)' }}
          >
            Media, zero-copy compositing, and desktop APIs built in.
            <br />
            <span style={{ color: 'var(--site-muted)' }}>No third-party plugin maze.</span>
          </h2>

          <Link
            href="/docs/embedder"
            className="inline-flex items-center gap-1.5 rounded-full border px-4 py-2 text-[13px] font-medium transition hover:opacity-80"
            style={{
              background: 'var(--site-card)',
              borderColor: 'var(--site-hairline-strong)',
              color: 'var(--site-ink)',
            }}
          >
            Embedder spec
            <ArrowUpRight className="size-3.5" />
          </Link>
        </div>

        <div className="mt-10 grid grid-cols-1 gap-5 lg:grid-cols-2">
          {CAPABILITIES.map((cap) => (
            <div
              key={cap.id}
              className="rounded-2xl border p-5"
              style={{
                background: 'var(--site-card)',
                borderColor: 'var(--site-hairline-strong)',
              }}
            >
              <SchematicHeader id={cap.id} />
              <h3
                className="mt-4 text-[17px] font-semibold tracking-[-0.015em]"
                style={{ color: 'var(--site-ink)' }}
              >
                {cap.title}
              </h3>
              <p className="mt-1.5 text-[14px] leading-[1.55]" style={{ color: 'var(--site-muted)' }}>
                {cap.detail}
              </p>
              <div className="mt-4 flex flex-wrap gap-1.5">
                {cap.types.map((typeName) => (
                  <span
                    key={typeName}
                    className="rounded-md px-2 py-0.5 font-mono text-[11px]"
                    style={{ background: 'var(--site-surface)', color: 'var(--site-muted)' }}
                  >
                    {typeName}
                  </span>
                ))}
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
