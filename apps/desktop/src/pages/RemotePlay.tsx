import { useState, useEffect } from 'react';
import { openRemotePlayWindow, openRemotePlay, getRemotePlayUrl } from '../api/tauri';
import { GameArtworkImage } from '../components/GameArtworkImage';

const SUPPORT_URL =
  'https://support.xbox.com/en-US/help/games-apps/game-setup-and-play/how-to-set-up-remote-play';
const TROUBLESHOOT_URL =
  'https://support.xbox.com/en-US/help/games-apps/troubleshooting/troubleshoot-remote-play-gaming';
const CONTROLLERS_URL =
  'https://support.xbox.com/en-US/help/hardware-network/controller/cloud-connect';

const SETUP_STEPS = [
  {
    title: 'Prepare your Xbox console',
    detail:
      'Press the Xbox button, open Settings. Go to General > Power options and choose Sleep so the console can wake remotely.',
  },
  {
    title: 'Enable Remote Features',
    detail:
      'Go to Devices & connections > Remote features and turn remote features on. Run the built-in connection test.',
  },
  {
    title: 'Connect a controller',
    detail:
      'Pair an Xbox Wireless Controller to this PC over Bluetooth or USB. Most modern controllers are supported.',
  },
  {
    title: 'Sign in and select your console',
    detail:
      'Click Launch Remote Play, sign in with the same Microsoft account used on your console, then pick your console.',
  },
  {
    title: 'Launch a game',
    detail:
      'From the streamed console home, launch any game installed on your Xbox — including titles not in Game Pass.',
  },
];

const REQUIREMENTS = [
  { label: 'Console', value: 'Xbox Series X|S or Xbox One' },
  { label: 'Account', value: 'Microsoft account with Xbox profile' },
  { label: 'Connection', value: '10 Mbps+ (5 GHz Wi-Fi or Ethernet)' },
  { label: 'Controller', value: 'Xbox Wireless Controller (BT/USB)' },
  { label: 'Console power', value: 'Sleep mode + Remote Features on' },
];

export function RemotePlay() {
  const [url, setUrl] = useState('https://xbox.com/remoteplay');
  const [opening, setOpening] = useState(false);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getRemotePlayUrl()
      .then(setUrl)
      .catch(() => {});
  }, []);

  const handleOpen = async () => {
    setOpening(true);
    setError(null);
    setMessage(null);
    try {
      // Prefer the native Electron in-app Chromium view when running under Electron.
      if (typeof window !== 'undefined' && window.remotePlay) {
        const opened = await window.remotePlay.open();
        setMessage(`Opened in-app Remote Play view (${opened}).`);
      } else {
        // Tauri: open the app-owned window, fall back to system browser.
        try {
          const opened = await openRemotePlayWindow();
          setMessage(`Opened in-app Remote Play window (${opened}).`);
        } catch {
          const opened = await openRemotePlay();
          setMessage(`Opened ${opened} in your default browser.`);
        }
      }
    } catch (err) {
      setError(
        err instanceof Error
          ? `Could not open Remote Play: ${err.message}`
          : 'Could not open Remote Play.'
      );
    } finally {
      setOpening(false);
    }
  };

  return (
    <div className="space-y-6 animate-in">
      {/* Hero */}
      <div className="card relative overflow-hidden">
        <div className="absolute inset-0">
          <GameArtworkImage gameId="gta6" variant="hero" className="w-full h-full" />
          <div className="absolute inset-0 bg-gradient-to-r from-dark-bg via-dark-bg/85 to-dark-bg/30" />
        </div>
        <div className="relative p-6 md:p-10 min-h-[320px] flex flex-col justify-center max-w-2xl">
          <div className="flex items-center gap-2 mb-3">
            <span className="badge badge-accent">Beta</span>
            <span className="badge badge-outline">In-App Window</span>
            <span className="badge badge-outline">Linux Unsupported</span>
          </div>
          <h1 className="font-display text-4xl md:text-6xl text-dark-text tracking-wide leading-none">
            Grand Theft Auto VI
          </h1>
          <p className="font-display text-xl md:text-2xl text-dark-accent mt-1 tracking-wide">
            Xbox Remote Play
          </p>
          <p className="text-dark-muted mt-3 max-w-lg">
            Stream games from your own Xbox Series X|S or Xbox One console directly inside GTA
            Universal. Remote Play runs the game on your console and streams it to an in-app
            window — no external browser, no local install required.
          </p>
          <div className="flex items-center gap-3 mt-6 flex-wrap">
            <button
              className="btn-primary text-base px-6 py-3"
              onClick={handleOpen}
              disabled={opening}
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M14 3h7m0 0v7m0-7L10 14m-2-2v6a2 2 0 002 2h6a2 2 0 002-2v-6"
                />
              </svg>
              {opening ? 'Opening...' : 'Launch Xbox Remote Play'}
            </button>
            <a
              href={SUPPORT_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="btn-secondary text-base px-6 py-3"
            >
              Setup Guide
            </a>
          </div>
          <p className="text-xs text-dark-muted font-mono mt-3 break-all">{url}</p>
        </div>
      </div>

      {(message || error) && (
        <div className="card p-4 flex items-center justify-between animate-in">
          <span className={error ? 'text-red-400' : 'text-green-400'}>{error || message}</span>
          <button
            onClick={() => {
              setMessage(null);
              setError(null);
            }}
            className="btn-ghost text-sm"
          >
            Dismiss
          </button>
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        {/* Setup guide */}
        <div className="lg:col-span-2 card">
          <div className="p-6 border-b border-dark-border">
            <h2 className="font-display text-lg text-dark-text">Setup Guide</h2>
          </div>
          <div className="p-6 space-y-4">
            {SETUP_STEPS.map((step, i) => (
              <div key={step.title} className="flex gap-4">
                <div className="flex-shrink-0 w-8 h-8 rounded-full bg-dark-accent/15 text-dark-accent font-display flex items-center justify-center">
                  {i + 1}
                </div>
                <div className="min-w-0">
                  <h3 className="font-medium text-dark-text">{step.title}</h3>
                  <p className="text-sm text-dark-muted mt-0.5">{step.detail}</p>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Requirements */}
        <div className="card">
          <div className="p-6 border-b border-dark-border">
            <h2 className="font-display text-lg text-dark-text">Requirements</h2>
          </div>
          <div className="p-6 space-y-3">
            {REQUIREMENTS.map((req) => (
              <div key={req.label} className="flex items-start justify-between gap-3">
                <span className="text-xs text-dark-muted uppercase tracking-wide">
                  {req.label}
                </span>
                <span className="text-sm text-dark-text text-right">{req.value}</span>
              </div>
            ))}
          </div>
        </div>
      </div>

      {/* Compatibility + Troubleshooting */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div className="card p-6 border-yellow-600/40 space-y-3">
          <h4 className="font-medium text-dark-text flex items-center gap-2">
            <svg className="w-5 h-5 text-yellow-500" fill="currentColor" viewBox="0 0 20 20">
              <path
                fillRule="evenodd"
                d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z"
                clipRule="evenodd"
              />
            </svg>
            Compatibility &amp; Linux Limitations
          </h4>
          <ul className="space-y-1 text-sm text-dark-muted list-disc list-inside">
            <li>
              Microsoft does <strong>not</strong> officially support Linux for Remote Play.
            </li>
            <li>
              It may work in a Chromium-based browser (Chrome/Edge) but can break without
              notice.
            </li>
            <li>Firefox is not supported by the Xbox web player.</li>
            <li>
              This is an in-app window integration — GTA Universal opens the official Remote Play
              page in an app-owned window, not the system browser.
            </li>
            <li>
              No authentication, DRM, anti-cheat, or platform restrictions are bypassed.
            </li>
          </ul>
        </div>

        <div className="card">
          <div className="p-6 border-b border-dark-border flex items-center justify-between">
            <h2 className="font-display text-lg text-dark-text">Troubleshooting</h2>
            <a
              href={TROUBLESHOOT_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="text-xs text-dark-accent hover:underline"
            >
              Full guide →
            </a>
          </div>
          <div className="p-6">
            <ul className="space-y-2 text-sm text-dark-muted list-disc list-inside">
              <li>Check Xbox Live status before changing settings.</li>
              <li>Confirm the same Microsoft account is on console and browser.</li>
              <li>Set console power to Sleep and re-enable Remote Features.</li>
              <li>Use a 5 GHz Wi-Fi or wired connection (10 Mbps+).</li>
              <li>Update your browser and pair the controller first.</li>
              <li>Restart both the console and this PC, then retry.</li>
            </ul>
          </div>
        </div>
      </div>

      {/* Useful links */}
      <div className="card">
        <div className="p-6 border-b border-dark-border">
          <h2 className="font-display text-lg text-dark-text">Official Resources</h2>
        </div>
        <div className="p-6 grid grid-cols-1 sm:grid-cols-3 gap-3">
          <a
            href={SUPPORT_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="btn-secondary justify-start"
          >
            Setup Guide
          </a>
          <a
            href={TROUBLESHOOT_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="btn-secondary justify-start"
          >
            Troubleshooting
          </a>
          <a
            href={CONTROLLERS_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="btn-secondary justify-start"
          >
            Controller Support
          </a>
        </div>
      </div>

      <p className="text-xs text-dark-muted">
        Remote Play is provided by Microsoft and rendered in an in-app window. GTA Universal does
        not display connection or streaming status. On Linux, the WebKitGTK engine may not decode
        the stream (missing WebRTC/H.264); a guaranteed in-app stream requires a Chromium-class
        runtime.
      </p>
    </div>
  );
}