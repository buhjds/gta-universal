import { useState, useEffect, useRef, useCallback } from 'react';
import type { SystemMetrics } from '../types';
import { getSystemMetrics } from '../api/tauri';

interface Sample {
  cpu: number;
  mem: number;
}

export function Performance() {
  const [metrics, setMetrics] = useState<SystemMetrics | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [history, setHistory] = useState<Sample[]>([]);
  const [paused, setPaused] = useState(false);
  const timerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  const poll = useCallback(async () => {
    try {
      const m = await getSystemMetrics();
      setMetrics(m);
      setError(null);
      setHistory((prev) => {
        const next = [...prev, { cpu: m.cpuUsagePercent, mem: m.memoryUsagePercent }];
        return next.slice(-60);
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to read metrics');
    }
  }, []);

  useEffect(() => {
    poll();
    if (!paused) {
      timerRef.current = setInterval(poll, 1500);
    }
    return () => {
      if (timerRef.current) clearInterval(timerRef.current);
    };
  }, [paused, poll]);

  const formatBytes = (bytes: number) => {
    if (!bytes) return '0 B';
    const gb = bytes / (1024 * 1024 * 1024);
    if (gb >= 1) return `${gb.toFixed(2)} GB`;
    const mb = bytes / (1024 * 1024);
    return `${mb.toFixed(0)} MB`;
  };

  const cpuHistory = history.map((h) => h.cpu);
  const memHistory = history.map((h) => h.mem);

  return (
    <div className="space-y-6 animate-in">
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div>
          <h1 className="font-display text-3xl md:text-4xl text-dark-text tracking-wide">Performance</h1>
          <p className="text-dark-muted mt-1">Live system resource monitoring</p>
        </div>
        <button className="btn-secondary" onClick={() => setPaused(!paused)}>
          {paused ? (
            <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
          ) : (
            <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 24 24"><path d="M6 5h4v14H6zM14 5h4v14h-4z" /></svg>
          )}
          {paused ? 'Resume' : 'Pause'}
        </button>
      </div>

      {error && (
        <div className="card p-4 flex items-center justify-between">
          <span className="text-red-400">{error}</span>
          <button onClick={() => setError(null)} className="btn-ghost text-sm">Dismiss</button>
        </div>
      )}

      {!metrics?.available ? (
        <div className="card p-12 text-center">
          <svg className="mx-auto w-16 h-16 text-dark-muted mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z" />
          </svg>
          <h3 className="font-display text-xl text-dark-text mb-2">Metrics unavailable</h3>
          <p className="text-dark-muted">{metrics?.message ?? 'Loading...'}</p>
        </div>
      ) : (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <MetricCard
              label="CPU Usage"
              value={`${metrics.cpuUsagePercent.toFixed(1)}%`}
              percent={metrics.cpuUsagePercent}
              color="#3b82f6"
              history={cpuHistory}
            />
            <MetricCard
              label="Memory Usage"
              value={`${metrics.memoryUsagePercent.toFixed(1)}%`}
              percent={metrics.memoryUsagePercent}
              color="#22c55e"
              history={memHistory}
              subtitle={`${formatBytes(metrics.memoryUsedBytes)} / ${formatBytes(metrics.memoryTotalBytes)}`}
            />
          </div>

          <div className="card">
            <div className="p-6 border-b border-dark-border">
              <h2 className="font-display text-lg text-dark-text">Hardware</h2>
            </div>
            <div className="p-6 space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <div className="font-medium text-dark-text">GPU</div>
                  <div className="text-sm text-dark-muted">{metrics.gpuInfo ?? 'Not detected'}</div>
                </div>
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <div className="font-medium text-dark-text">In-game FPS</div>
                  <div className="text-sm text-dark-muted">
                    Not available — requires an in-game overlay which is not implemented.
                  </div>
                </div>
                <span className="badge badge-outline badge-xs">Unavailable</span>
              </div>
            </div>
          </div>

          <p className="text-xs text-dark-muted">
            Metrics are read from Linux /proc. In-game FPS telemetry is not collected; no values are fabricated.
          </p>
        </>
      )}
    </div>
  );
}

function MetricCard({
  label,
  value,
  percent,
  color,
  history,
  subtitle,
}: {
  label: string;
  value: string;
  percent: number;
  color: string;
  history: number[];
  subtitle?: string;
}) {
  return (
    <div className="card p-5">
      <div className="flex items-start justify-between mb-3">
        <div>
          <p className="text-sm font-medium text-dark-muted">{label}</p>
          <p className="font-display text-3xl font-bold mt-1" style={{ color }}>{value}</p>
          {subtitle && <p className="text-xs text-dark-muted mt-1">{subtitle}</p>}
        </div>
      </div>
      <div className="h-2 bg-dark-bg rounded-full overflow-hidden mb-3">
        <div
          className="h-full rounded-full transition-all duration-500"
          style={{ width: `${percent}%`, backgroundColor: color }}
        />
      </div>
      <Sparkline data={history} color={color} />
    </div>
  );
}

function Sparkline({ data, color }: { data: number[]; color: string }) {
  const width = 200;
  const height = 40;
  if (data.length < 2) {
    return <div className="h-10" />;
  }
  const points = data
    .map((v, i) => {
      const x = (i / (data.length - 1)) * width;
      const y = height - (v / 100) * height;
      return `${x},${y}`;
    })
    .join(' ');
  return (
    <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-10" preserveAspectRatio="none">
      <polyline points={points} fill="none" stroke={color} strokeWidth="2" />
    </svg>
  );
}