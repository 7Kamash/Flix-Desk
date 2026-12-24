// The sounds of Notchi, played by itself and tried on its settings page: each
// is a few notes, as [pitch, when], in one color.
const RINGS = {
  bells: ['sine', .7, [[659, 0], [880, .16], [1175, .32]]],
  drop: ['sine', .35, [[1318, 0], [988, .12]]],
  wood: ['triangle', .22, [[523, 0], [659, .11], [784, .22], [1046, .33]]],
  soft: ['sine', 1.4, [[440, 0], [554, .05], [659, .1]]],
  alarm: ['triangle', .18, [[880, 0], [880, .22], [1175, .44], [880, .9], [880, 1.12], [1175, 1.34]]],
};
/// The ones for a prayer that are a recording, from sound.localhost.
const RECORDED = ['falah'];
function ring(name, volume = 70) {
  const [type, long, notes] = RINGS[name] ?? [];
  if (!notes || !volume) return;
  try {
    const c = ring.on ??= new AudioContext(), at = c.currentTime + .05;
    c.resume();
    for (const [pitch, when] of notes) {
      const o = c.createOscillator(), g = c.createGain(), s = at + when;
      o.type = type; o.frequency.value = pitch;
      g.gain.setValueAtTime(0, s); g.gain.linearRampToValueAtTime(volume / 100 * .24, s + .02); g.gain.exponentialRampToValueAtTime(.001, s + long);
      o.connect(g).connect(c.destination); o.start(s); o.stop(s + long + .05);
    }
  } catch {}
}
