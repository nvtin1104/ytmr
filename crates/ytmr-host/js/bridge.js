// Runs inside music.youtube.com. Everything that depends on the page's
// internals lives in this file. Cookies are used here and never sent to the host.
(() => {
  'use strict';
  if (location.hostname !== 'music.youtube.com' || window !== window.top) return;

  const host = window.chrome.webview;
  const send = (event, data = {}) => host.postMessage({ event, ...data });

  const player = () => document.getElementById('movie_player');
  const video = () => document.querySelector('video');

  // ---- account data -------------------------------------------------------

  const cookie = (name) =>
    document.cookie.split('; ').find((c) => c.startsWith(name + '='))?.slice(name.length + 1);

  async function authorization() {
    const sid = cookie('SAPISID') ?? cookie('__Secure-3PAPISID');
    if (!sid) return {};
    const now = Math.floor(Date.now() / 1000);
    const bytes = new TextEncoder().encode(`${now} ${sid} ${location.origin}`);
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-1', bytes));
    const hex = [...digest].map((b) => b.toString(16).padStart(2, '0')).join('');
    return { Authorization: `SAPISIDHASH ${now}_${hex}` };
  }

  async function api(endpoint, body) {
    const cfg = window.ytcfg;
    const response = await fetch(`/youtubei/v1/${endpoint}?prettyPrint=false`, {
      method: 'POST',
      credentials: 'include',
      headers: {
        'Content-Type': 'application/json',
        'X-Origin': location.origin,
        'X-Goog-AuthUser': String(cfg.get('SESSION_INDEX') ?? 0),
        ...(await authorization()),
      },
      body: JSON.stringify({ context: cfg.get('INNERTUBE_CONTEXT'), ...body }),
    });
    if (!response.ok) throw new Error(`${endpoint}: HTTP ${response.status}`);
    return response.json();
  }

  // ---- sound --------------------------------------------------------------

  const BANDS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  let chain = null;

  // A media element can be routed into Web Audio only once, and from then on it
  // is silent outside the graph. Build it lazily and keep it for the element.
  function audioChain() {
    const element = video();
    if (!element) throw new Error('no player yet');
    if (chain?.element === element) return chain;
    const context = chain?.context ?? new AudioContext({ latencyHint: 'playback' });
    const source = context.createMediaElementSource(element);
    const filters = BANDS.map((frequency) =>
      new BiquadFilterNode(context, { type: 'peaking', frequency, Q: 1.41, gain: 0 }));
    [source, ...filters, context.destination].reduce((a, b) => (a.connect(b), b));
    chain = { element, context, filters };
    return chain;
  }

  async function setEq(gains) {
    const { context, filters } = audioChain();
    filters.forEach((f, i) => { f.gain.value = Number(gains[i] ?? 0); });
    await context.resume();
    return { context: context.state };
  }

  // ---- playback -----------------------------------------------------------

  function state() {
    const p = player(), v = video();
    const data = p?.getVideoData?.() ?? {};
    return {
      videoId: data.video_id ?? null,
      title: data.title ?? null,
      artist: data.author ?? null,
      position: v?.currentTime ?? 0,
      duration: Number.isFinite(v?.duration) ? v.duration : 0,
      // readyState < 3 means it is still buffering, whatever `paused` says.
      playing: !!v && !v.paused && !v.ended && v.readyState >= 3,
      ad: !!p?.classList.contains('ad-showing'),
      signedIn: !!window.ytcfg?.get?.('LOGGED_IN'),
    };
  }

  // Navigating through the app keeps the page's own queue, radio and history.
  function play({ videoId, playlistId }) {
    const app = document.querySelector('ytmusic-app');
    if (!app) throw new Error('page is still loading');
    app.dispatchEvent(new CustomEvent('yt-navigate', {
      bubbles: true,
      composed: true,
      detail: { endpoint: { watchEndpoint: { videoId, playlistId } } },
    }));
  }

  const commands = {
    state,
    play,
    resume: () => player().playVideo(),
    pause: () => player().pauseVideo(),
    next: () => player().nextVideo(),
    previous: () => player().previousVideo(),
    seek: ({ position }) => player().seekTo(position, true),
    volume: ({ value }) => player().setVolume(value),
    eq: ({ gains }) => setEq(gains),
    api: ({ endpoint, body }) => api(endpoint, body),
  };

  host.addEventListener('message', async ({ data }) => {
    const { cmd, id = null } = data;
    try {
      if (!Object.hasOwn(commands, cmd)) throw new Error(`unknown command: ${cmd}`);
      send('reply', { id, result: (await commands[cmd](data)) ?? null });
    } catch (error) {
      send('reply', { id, error: String(error?.message ?? error) });
    }
  });

  // Media events do not bubble, but they can be captured at the document.
  for (const type of ['playing', 'pause', 'ended', 'loadedmetadata', 'seeked', 'error']) {
    document.addEventListener(type, (e) => {
      if (e.target === video()) send('state', { cause: type, state: state() });
    }, true);
  }

  addEventListener('load', () => send('ready', { state: state() }));
})();
