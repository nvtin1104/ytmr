// Runs inside music.youtube.com. Everything that depends on the page's
// internals lives in this file. Cookies are used here and never sent to the host.
(() => {
  'use strict';
  if (location.hostname !== 'music.youtube.com' || window !== window.top) return;

  const host = window.chrome?.webview ?? window.ymWrap;
  const send = (event, data = {}) => host.postMessage({ event, ...data });
  // Known problems are sent as codes; the host has the texts for them.
  const fail = (code) => { throw new Error(code); };
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

  const player = () => document.getElementById('movie_player');
  const video = () => document.querySelector('video');
  const bar = () => document.querySelector('ytmusic-player-bar');
  const store = () => bar()?.queue?.store?.store;
  const pageState = () => bar()?.getState?.();
  const adShowing = () => !!player()?.classList.contains('ad-showing');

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

  // Language of the app, for the titles and descriptions in what we ask for.
  let language = null;

  function requestContext() {
    const context = window.ytcfg.get('INNERTUBE_CONTEXT');
    return language ? { ...context, client: { ...context.client, hl: language } } : context;
  }

  async function api({ endpoint, body }) {
    const cfg = window.ytcfg;
    const channel = cfg.get('DELEGATED_SESSION_ID');
    const response = await fetch(`/youtubei/v1/${endpoint}?prettyPrint=false`, {
      method: 'POST',
      credentials: 'include',
      headers: {
        'Content-Type': 'application/json',
        'X-Origin': location.origin,
        'X-Goog-AuthUser': String(cfg.get('SESSION_INDEX') ?? 0),
        // Set while one of the account's other channels is in use.
        ...(channel ? { 'X-Goog-PageId': channel } : {}),
        ...(await authorization()),
      },
      body: JSON.stringify({ context: requestContext(), ...body }),
    });
    if (!response.ok) fail(`http:${response.status}`);
    return response.json();
  }

  async function lyrics({ videoId }) {
    const next = await api({ endpoint: 'next', body: { videoId, isAudioOnly: true } });
    const tabs = next.contents?.singleColumnMusicWatchNextResultsRenderer?.tabbedRenderer
      ?.watchNextTabbedResultsRenderer?.tabs ?? [];
    const browseId = tabs
      .map((t) => t.tabRenderer?.endpoint?.browseEndpoint?.browseId)
      .find((id) => id?.startsWith('MPLY'));
    return browseId ? api({ endpoint: 'browse', body: { browseId } }) : null;
  }

  const likes = new Map();

  async function like({ videoId, status }) {
    const action = { LIKE: 'like', DISLIKE: 'dislike', INDIFFERENT: 'removelike' }[status];
    await api({ endpoint: `like/${action}`, body: { target: { videoId } } });
    likes.set(videoId, status);
    sendState('like');
  }

  // ---- sound --------------------------------------------------------------

  const BANDS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  // Chromium stops a muted video in a hidden page, and ours is always hidden. So
  // for volume zero the video stays at 1% and our own chain silences it.
  const SILENT = 'ytmr-silent';
  let silent = localStorage.getItem(SILENT) === '1';

  let style = { speed: 1, fade: 0, radio: true, eq: [], bass: 0, normalize: false, keepPitch: true };
  let chain = null;

  const needsChain = () =>
    silent || style.fade > 0 || style.normalize || style.bass > 0 || style.eq.some((g) => g !== 0);

  // A media element can be routed into Web Audio only once, and from then on it
  // is silent outside the graph. Build it only when needed and keep it.
  function audioChain() {
    const element = video();
    if (!element || (!chain && !host.analyse && !needsChain())) return null;
    if (chain?.element === element) return chain;
    const context = chain?.context ?? new AudioContext({ latencyHint: 'playback' });
    const source = context.createMediaElementSource(element);
    const preamp = new GainNode(context);
    const bass = new BiquadFilterNode(context, { type: 'lowshelf', frequency: 110, gain: 0 });
    const filters = BANDS.map((frequency) =>
      new BiquadFilterNode(context, { type: 'peaking', frequency, Q: 1.41, gain: 0 }));
    const compressor = new DynamicsCompressorNode(context, { threshold: 0, ratio: 1 });
    const fader = new GainNode(context);
    const output = new GainNode(context, { gain: silent ? 0 : 1 });
    [source, preamp, bass, ...filters, compressor, fader, output, context.destination]
      .reduce((a, b) => (a.connect(b), b));
    host.analyse?.(context, output);
    chain = { element, context, preamp, bass, filters, compressor, fader, output };
    return chain;
  }

  function applySound() {
    const c = audioChain();
    if (c) {
      const gains = BANDS.map((_, i) => Number(style.eq[i] ?? 0));
      const now = c.context.currentTime;
      const set = (param, value) => param.setTargetAtTime(value, now, 0.03);
      gains.forEach((g, i) => set(c.filters[i].gain, g));
      set(c.bass.gain, style.bass);
      // Leave room for the loudest boost so it does not clip.
      const boost = Math.max(0, ...gains) + style.bass;
      set(c.preamp.gain, 10 ** (-boost / 20));
      set(c.compressor.threshold, style.normalize ? -30 : 0);
      set(c.compressor.ratio, style.normalize ? 4 : 1);
      if (!style.fade) set(c.fader.gain, 1);
      set(c.output.gain, silent ? 0 : 1);
      const v = video();
      if (v && !v.paused) c.context.resume();
    }
    applySpeed();
  }

  function applySpeed() {
    const v = video();
    if (!v) return;
    const speed = adShowing() ? 1 : style.speed;
    v.preservesPitch = style.keepPitch;
    if (v.playbackRate !== speed) v.playbackRate = speed;
  }

  function fadeTo(value, ms) {
    const c = audioChain();
    if (!c) return;
    const now = c.context.currentTime;
    c.fader.gain.cancelScheduledValues(now);
    c.fader.gain.setTargetAtTime(value, now, ms / 4000);
  }

  // The page can join tracks without a gap in one long stream. The media element
  // then counts from the first of them, but the player knows the track's own time.
  function times() {
    const v = video();
    const p = player();
    let position = v?.currentTime ?? 0;
    let duration = v?.duration ?? 0;
    if (!adShowing() && p?.getDuration?.() > 0) {
      position = p.getCurrentTime();
      duration = p.getDuration();
    }
    return { position, duration: Number.isFinite(duration) ? duration : 0 };
  }

  let fadingOut = false;

  function fadeNearEnd(v) {
    if (!style.fade || adShowing()) return;
    const { position, duration } = times();
    if (!duration) return;
    const left = ((duration - position) / v.playbackRate) * 1000;
    if (!fadingOut && left < style.fade) {
      fadingOut = true;
      fadeTo(0, left);
    } else if (fadingOut && left > style.fade + 500) {
      fadeIn(); // the user seeked back
    }
  }

  function fadeIn() {
    fadingOut = false;
    if (style.fade) fadeTo(1, style.fade);
  }

  // The page keeps "continue with similar songs" behind a switch in the queue.
  function applyRadio() {
    const autoplay = pageState()?.queue?.autoplay;
    if (autoplay === undefined || autoplay === style.radio) return;
    document.querySelector('ytmusic-player-page tp-yt-paper-toggle-button#automix')?.click();
  }

  // ---- state --------------------------------------------------------------

  const text = (t) => (t?.runs ?? []).map((r) => r.text).join('');

  function renderer(entry) {
    return entry?.playlistPanelVideoRenderer
      ?? entry?.playlistPanelVideoWrapperRenderer?.primaryRenderer?.playlistPanelVideoRenderer;
  }

  function toTrack(entry) {
    const r = renderer(entry);
    if (!r) return null;
    const images = r.thumbnail?.thumbnails ?? [];
    return {
      videoId: r.videoId,
      title: text(r.title),
      artist: text(r.shortBylineText) || text(r.longBylineText).split(' • ')[0],
      thumbnail: (images.find((i) => i.width >= 200) ?? images.at(-1))?.url ?? null,
      length: text(r.lengthText),
    };
  }

  // Up next, followed by the similar songs the page would continue with.
  function queueEntries() {
    const q = pageState()?.queue;
    if (!q) return { entries: [], manual: 0 };
    const automix = q.autoplay ? q.automixItems ?? [] : [];
    return { entries: [...q.items, ...automix], manual: q.items.length, current: q.selectedItemIndex };
  }

  function queue() {
    const { entries, current } = queueEntries();
    const tracks = entries.map((e) => toTrack(e) ?? { title: '?' });
    return { tracks, current: tracks.length && current >= 0 ? current : null };
  }

  function track() {
    const data = player()?.getVideoData?.() ?? {};
    if (!data.video_id) return null;
    const { entries, current } = queueEntries();
    const listed = toTrack(entries[current]);
    if (listed?.videoId === data.video_id) return listed;
    return {
      videoId: data.video_id,
      title: data.title ?? '',
      artist: data.author ?? '',
      thumbnail: `https://i.ytimg.com/vi/${data.video_id}/hqdefault.jpg`,
      length: '',
    };
  }

  // The address does not always name the list. The entry in the queue then does, but
  // for single songs it names the radio that follows them.
  function playlist() {
    const list = new URLSearchParams(location.search).get('list');
    if (list) return list;
    const { entries, current } = queueEntries();
    const own = renderer(entries[current])?.navigationEndpoint?.watchEndpoint?.playlistId;
    return own && !own.startsWith('RD') ? own : null;
  }

  function state() {
    const v = video();
    const s = pageState();
    const current = track();
    const signedIn = !!window.ytcfg?.get?.('LOGGED_IN');
    return {
      signedIn,
      account: signedIn ? String(window.ytcfg.get('DATASYNC_ID') ?? '') : '',
      ready: true,
      track: current,
      playlistId: playlist(),
      ...times(),
      // readyState < 3 means it is still buffering, whatever `paused` says.
      playing: !!v && !v.paused && !v.ended && v.readyState >= 3,
      ad: adShowing(),
      volume: silent ? 0 : s?.player?.volume ?? wantedVolume ?? 100,
      rate: v?.playbackRate ?? 1,
      shuffle: !!s?.queue?.shuffleEnabled,
      repeat: s?.queue?.repeatMode ?? 'NONE',
      like: likes.get(current?.videoId)
        ?? s?.likeStatus?.videos?.[current?.videoId] ?? 'INDIFFERENT',
    };
  }

  let started = false;
  const sendState = (cause) => { if (started) send('state', { cause, state: state() }); };

  let lastQueue = '';
  let lastFlags = '';

  function onStoreChange() {
    const { entries, current } = queueEntries();
    const signature = current + '|' + entries.map((e) => renderer(e)?.videoId).join();
    if (signature !== lastQueue) {
      lastQueue = signature;
      send('queue', { queue: queue() });
      tidySoon();
    }
    const s = pageState();
    const id = track()?.videoId;
    const flags = [s?.player?.volume, silent, s?.queue?.shuffleEnabled, s?.queue?.repeatMode,
      s?.likeStatus?.videos?.[id], id].join();
    if (flags !== lastFlags) {
      lastFlags = flags;
      sendState('settings');
    }
  }

  // ---- playback -----------------------------------------------------------

  let resumeAt = null;

  // Navigating through the app keeps the page's own queue, radio and history.
  async function play({ watch, position = 0 }) {
    resumeAt = position > 0 ? { videoId: watch.videoId, position } : null;
    document.querySelector('ytmusic-app').dispatchEvent(new CustomEvent('yt-navigate', {
      bubbles: true,
      composed: true,
      detail: { endpoint: { watchEndpoint: watch } },
    }));
    // Opening the track that is already loaded does not start it.
    await sleep(1500);
    if (video()?.paused) player()?.playVideo();
  }

  const FADE_SKIP = 250;
  async function skip(action) {
    if (style.fade && chain && !video()?.paused) {
      fadingOut = true;
      fadeTo(0, FADE_SKIP);
      await sleep(FADE_SKIP);
    }
    action();
  }

  function jump({ index }) {
    const wanted = renderer(queueEntries().entries[index])?.videoId;
    const rows = [...document.querySelectorAll('ytmusic-player-queue-item')]
      .filter((row) => !row.closest('#counterpart-renderer'));
    const row = rows[index]?.data?.videoId === wanted
      ? rows[index] : rows.find((r) => r.data?.videoId === wanted);
    const button = wanted && row?.querySelector('ytmusic-play-button-renderer');
    if (!button) fail('not-in-queue');
    return skip(() => button.click());
  }

  async function enqueue({ videoId, next }) {
    const q = pageState()?.queue;
    if (!q?.items.length) return play({ watch: { videoId } });
    const response = await api({
      endpoint: 'music/get_queue',
      body: {
        queueContextParams: q.queueContextParams,
        queueInsertPosition: next ? 'INSERT_AFTER_CURRENT_VIDEO' : 'INSERT_AT_END',
        videoIds: [videoId],
      },
    });
    const items = (response.queueDatas ?? []).map((d) => d.content).filter(Boolean);
    if (!items.length) fail('cannot-play');
    const now = pageState().queue;
    store().dispatch({
      type: 'ADD_ITEMS',
      payload: {
        nextQueueItemId: now.nextQueueItemId,
        index: next ? now.selectedItemIndex + 1 : now.items.length,
        items,
        shuffleEnabled: false,
        shouldAssignIds: true,
      },
    });
  }

  function remove({ index }) {
    needStore();
    const { manual, current } = queueEntries();
    if (index === current) fail('cannot-remove-current');
    store().dispatch(index < manual
      ? { type: 'REMOVE_ITEM', payload: index }
      : { type: 'REMOVE_AUTOMIX_ITEM', payload: index - manual });
  }

  let wantedVolume = null;

  function volume({ value }) {
    silent = value <= 0;
    localStorage.setItem(SILENT, silent ? '1' : '0');
    applySound();
    wantedVolume = Math.max(1, value);
    if (store()) bar().updateVolume(wantedVolume);
    onStoreChange();
  }

  async function repeat({ mode }) {
    needStore();
    for (let i = 0; i < 3 && pageState().queue.repeatMode !== mode; i++) {
      bar().onRepeatButtonClick();
      await sleep(50);
    }
  }

  function resume() {
    // The page asks "still listening?" after a long time without input.
    document.querySelector('ytmusic-you-there-renderer button')?.click();
    needPlayer().playVideo();
  }

  function needStore() {
    if (!store()) fail('nothing-to-play');
  }

  function needPlayer() {
    const p = player();
    if (!p?.playVideo) fail('nothing-to-play');
    return p;
  }

  // Nobody could answer "leave this page?" while it is hidden. Runs before the
  // page's own listeners.
  addEventListener('beforeunload', (e) => e.stopImmediatePropagation(), true);

  // Pictures are not loaded while nobody sees the page. Now somebody does.
  function show() {
    for (const image of document.images) {
      if (image.src && image.complete && !image.naturalWidth) image.src = image.src;
    }
  }

  const commands = {
    show,
    play,
    resume,
    pause: () => player()?.pauseVideo?.(),
    toggle: () => (video()?.paused ?? true ? resume() : needPlayer().pauseVideo()),
    next: () => skip(() => needPlayer().nextVideo()),
    previous: () => skip(() => needPlayer().previousVideo()),
    seek: ({ position }) => needPlayer().seekTo(position, true),
    volume,
    shuffle: () => { needStore(); return bar().queue.shuffle(); },
    repeat,
    jump,
    enqueue,
    remove,
    like,
    lyrics,
    api,
    language: ({ code }) => { language = code; },
    style: ({ style: wanted }) => {
      style = { ...style, ...wanted };
      applySound();
      applyRadio();
    },
  };

  host.addEventListener('message', async ({ data }) => {
    const { cmd, id = null, user = false } = data;
    // The person is using our window instead of the page; that is activity too.
    if (user) window._lact = Date.now();
    try {
      if (!Object.hasOwn(commands, cmd)) throw new Error(`Unsupported command: ${cmd}`);
      send('reply', { id, result: (await commands[cmd](data)) ?? null });
    } catch (error) {
      send('reply', { id, error: String(error?.message ?? error) });
    }
  });

  let suspendTimer = 0;
  let lastTick = 0;
  let tidyTimer = 0;

  // The page rebuilds its list of the queue for every track and drops the old one when it
  // next draws. A hidden page never draws and would grow by megabytes per track,
  // so have the host make it count as visible for a moment.
  function tidySoon() {
    clearTimeout(tidyTimer);
    tidyTimer = setTimeout(async () => {
      if (!document.hidden) return;
      send('tidy');
      const frame = () => new Promise(requestAnimationFrame);
      await Promise.race([frame().then(frame).then(() => sleep(300)), sleep(3000)]);
      const v = video();
      // Media that is still loading needs a visible page; `playing` hides it then.
      if (!v || v.paused || v.readyState >= 3) send('tidied');
    }, 8000); // After the page's own timers, which hold on to the old list for 5 s.
  }

  const onMedia = {
    loadedmetadata: () => {
      // Nobody sees the picture. This leaves the audio format as it is.
      player()?.setPlaybackQualityRange?.('tiny', 'tiny');
      applySound();
      applyRadio();
    },
    ratechange: applySpeed,
    play: () => { clearTimeout(suspendTimer); chain?.context.resume(); },
    playing: () => {
      applySpeed();
      fadeIn();
      const current = player()?.getVideoData?.().video_id;
      if (resumeAt && !adShowing() && (!resumeAt.videoId || resumeAt.videoId === current)) {
        player().seekTo(resumeAt.position, true);
        resumeAt = null;
      }
    },
    pause: () => {
      clearTimeout(suspendTimer);
      suspendTimer = setTimeout(() => { if (video()?.paused) chain?.context.suspend(); }, 2000);
    },
    timeupdate: (v) => fadeNearEnd(v),
  };

  // Media events do not bubble, but they can be captured at the document.
  for (const type of ['loadedmetadata', 'play', 'playing', 'pause', 'ended', 'waiting', 'seeked',
    'ratechange', 'timeupdate', 'error']) {
    document.addEventListener(type, (e) => {
      const v = video();
      if (e.target !== v) return;
      onMedia[type]?.(v);
      if (type === 'timeupdate') {
        if (Date.now() - lastTick < 5000) return;
        lastTick = Date.now();
      }
      sendState(type);
    }, true);
  }

  addEventListener('pagehide', () => send('gone'));

  const until = async (condition, ms) => { while (!condition()) await sleep(ms); };

  (async () => {
    // The media of a page that was never visible is not loaded; tell the host early.
    send('loading');
    await until(() => document.querySelector('ytmusic-app')
      && window.ytcfg?.get?.('INNERTUBE_CONTEXT'), 100);
    started = true;
    send('ready');
    sendState('ready');
    // The player bar and its store only appear once there is something to play.
    await until(store, 250);
    store().subscribe(onStoreChange);
    if (wantedVolume !== null) bar().updateVolume(wantedVolume);
    else if (pageState().player?.muted) volume({ value: 0 });
    applyRadio();
    onStoreChange();
  })();
})();
